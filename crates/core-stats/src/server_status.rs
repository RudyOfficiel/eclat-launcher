//! Nombre de joueurs connectés à un serveur Minecraft.
//!
//! Le launcher interroge le serveur avec la requête de statut du protocole
//! Minecraft (Server List Ping) : poignée de main, demande de statut, puis
//! lecture de la réponse JSON. Les échanges sont bornés en taille et en durée,
//! et aucune donnée n'est conservée en base.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use eclat_core::error::EclatError;
use serde::{Deserialize, Serialize};

use crate::servers::normalize_server_address;

/// Version de protocole envoyée dans la poignée de main (1.8, acceptée par
/// les serveurs récents pour une simple demande de statut).
const HANDSHAKE_PROTOCOL: i32 = 47;
const DEFAULT_MINECRAFT_PORT: u16 = 25565;
const MAX_STATUS_PACKET_BYTES: usize = 1024 * 1024;

/// Nombre de joueurs connectés et de places d'un serveur Minecraft.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub online: u32,
    pub max: u32,
}

fn invalid_response() -> EclatError {
    EclatError::Internal(
        "Le serveur n'a pas renvoyé une réponse de statut valide.".to_string(),
    )
}

/// Sépare une adresse normalisée en nom d'hôte et port (25565 par défaut).
fn split_address(address: &str) -> Result<(String, u16), EclatError> {
    let normalized = normalize_server_address(address)?;
    match normalized.rsplit_once(':') {
        Some((host, port)) => {
            let port: u16 = port.parse().map_err(|_| invalid_response())?;
            Ok((host.to_string(), port))
        }
        None => Ok((normalized, DEFAULT_MINECRAFT_PORT)),
    }
}

fn write_varint(out: &mut Vec<u8>, value: i32) {
    let mut remaining = value as u32;
    loop {
        if remaining & !0x7F == 0 {
            out.push(remaining as u8);
            return;
        }
        out.push(((remaining & 0x7F) as u8) | 0x80);
        remaining >>= 7;
    }
}

fn write_string(out: &mut Vec<u8>, value: &str) {
    write_varint(out, value.len() as i32);
    out.extend_from_slice(value.as_bytes());
}

fn read_varint(reader: &mut impl Read) -> io::Result<i32> {
    let mut result: u32 = 0;
    for index in 0..5 {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte)?;
        result |= u32::from(byte[0] & 0x7F) << (7 * index);
        if byte[0] & 0x80 == 0 {
            return Ok(result as i32);
        }
    }
    Err(io::Error::new(ErrorKind::InvalidData, "VarInt trop long"))
}

/// Construit la poignée de main (état « statut ») suivie de la demande de statut.
fn build_status_request(host: &str, port: u16) -> Vec<u8> {
    let mut handshake = Vec::new();
    write_varint(&mut handshake, 0x00);
    write_varint(&mut handshake, HANDSHAKE_PROTOCOL);
    write_string(&mut handshake, host);
    handshake.extend_from_slice(&port.to_be_bytes());
    write_varint(&mut handshake, 1);

    let mut request = Vec::with_capacity(handshake.len() + 6);
    write_varint(&mut request, handshake.len() as i32);
    request.extend_from_slice(&handshake);
    write_varint(&mut request, 1);
    write_varint(&mut request, 0x00);
    request
}

#[derive(Deserialize)]
struct StatusPayload {
    players: Option<StatusPlayers>,
}

#[derive(Deserialize)]
struct StatusPlayers {
    online: Option<i64>,
    max: Option<i64>,
}

fn parse_status_json(json: &str) -> Result<ServerStatus, EclatError> {
    let payload: StatusPayload = serde_json::from_str(json).map_err(|_| invalid_response())?;
    let players = payload.players.ok_or_else(invalid_response)?;
    let online = players.online.ok_or_else(invalid_response)?;
    let max = players.max.ok_or_else(invalid_response)?;
    if online < 0 || max < 0 {
        return Err(invalid_response());
    }
    Ok(ServerStatus {
        online: online.min(i64::from(u32::MAX)) as u32,
        max: max.min(i64::from(u32::MAX)) as u32,
    })
}

/// Lit un paquet de statut (`longueur`, `identifiant`, `chaîne JSON`) borné.
fn read_status_json(reader: &mut impl Read) -> Result<String, EclatError> {
    let length = read_varint(reader)?;
    if length <= 0 || length as usize > MAX_STATUS_PACKET_BYTES {
        return Err(invalid_response());
    }
    let mut payload = vec![0u8; length as usize];
    reader.read_exact(&mut payload)?;

    let mut cursor = io::Cursor::new(payload.as_slice());
    let packet_id = read_varint(&mut cursor)?;
    if packet_id != 0x00 {
        return Err(invalid_response());
    }
    let json_length = read_varint(&mut cursor)?;
    let start = cursor.position() as usize;
    if json_length < 0 {
        return Err(invalid_response());
    }
    let Some(end) = start.checked_add(json_length as usize) else {
        return Err(invalid_response());
    };
    if end > payload.len() {
        return Err(invalid_response());
    }
    String::from_utf8(payload[start..end].to_vec()).map_err(|_| invalid_response())
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        Err(io::Error::new(ErrorKind::TimedOut, "délai dépassé"))
    } else {
        Ok(left)
    }
}

fn connect_with_deadline(host: &str, port: u16, deadline: Instant) -> io::Result<TcpStream> {
    let addresses = (host, port).to_socket_addrs()?;
    let mut last_error = None;
    for address in addresses {
        match TcpStream::connect_timeout(&address, remaining(deadline)?) {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| {
        io::Error::new(
            ErrorKind::AddrNotAvailable,
            "adresse du serveur introuvable",
        )
    }))
}

/// Applique le délai restant avant chaque lecture sur la connexion.
struct DeadlineReader<'a> {
    stream: &'a mut TcpStream,
    deadline: Instant,
}

impl Read for DeadlineReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.stream
            .set_read_timeout(Some(remaining(self.deadline)?))?;
        self.stream.read(buf)
    }
}

/// Interroge un serveur Minecraft et renvoie le nombre de joueurs connectés.
/// `timeout` borne la connexion et chaque lecture ; la réponse est limitée à
/// 1 Mio.
pub fn query_server_status(address: &str, timeout: Duration) -> Result<ServerStatus, EclatError> {
    let (host, port) = split_address(address)?;
    let deadline = Instant::now() + timeout;
    let mut stream = connect_with_deadline(&host, port, deadline)?;
    stream.set_write_timeout(Some(remaining(deadline)?))?;
    stream.write_all(&build_status_request(&host, port))?;
    stream.flush()?;
    let json = {
        let mut reader = DeadlineReader {
            stream: &mut stream,
            deadline,
        };
        read_status_json(&mut reader)?
    };
    parse_status_json(&json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    fn frame(packet_id: i32, body: &[u8]) -> Vec<u8> {
        let mut payload = Vec::new();
        write_varint(&mut payload, packet_id);
        payload.extend_from_slice(body);
        let mut framed = Vec::new();
        write_varint(&mut framed, payload.len() as i32);
        framed.extend_from_slice(&payload);
        framed
    }

    fn read_packet(reader: &mut impl Read) -> io::Result<Vec<u8>> {
        let length = read_varint(reader)?;
        if length <= 0 {
            return Err(io::Error::new(ErrorKind::InvalidData, "paquet vide"));
        }
        let mut payload = vec![0u8; length as usize];
        reader.read_exact(&mut payload)?;
        Ok(payload)
    }

    #[test]
    fn writes_varints_and_the_status_handshake() {
        let mut encoded = Vec::new();
        write_varint(&mut encoded, 0);
        write_varint(&mut encoded, 127);
        write_varint(&mut encoded, 128);
        write_varint(&mut encoded, 255);
        write_varint(&mut encoded, 25565);
        assert_eq!(
            encoded,
            vec![0x00, 0x7F, 0x80, 0x01, 0xFF, 0x01, 0xDD, 0xC7, 0x01]
        );
        let mut cursor = io::Cursor::new(encoded);
        for expected in [0, 127, 128, 255, 25565] {
            assert_eq!(read_varint(&mut cursor).expect("varint"), expected);
        }

        let request = build_status_request("play.example.com", 25565);
        let mut cursor = io::Cursor::new(request.as_slice());
        let handshake = read_packet(&mut cursor).expect("poignée de main");
        let mut expected = vec![0x00, 47, 16];
        expected.extend_from_slice(b"play.example.com");
        expected.extend_from_slice(&[0x63, 0xDD, 0x01]);
        assert_eq!(handshake, expected);
        assert_eq!(read_packet(&mut cursor).expect("demande"), vec![0x00]);
    }

    #[test]
    fn parses_player_counts_from_the_status_json() {
        let status = parse_status_json(r#"{"players":{"max":200,"online":37}}"#).expect("statut");
        assert_eq!(
            status,
            ServerStatus {
                online: 37,
                max: 200
            }
        );
        assert_eq!(
            parse_status_json(r#"{"players":{"online":0,"max":0}}"#).expect("vide"),
            ServerStatus { online: 0, max: 0 }
        );
        for invalid in [
            "{}",
            r#"{"players":{"online":5}}"#,
            r#"{"players":{"max":10}}"#,
            r#"{"players":{"online":-1,"max":10}}"#,
            r#"{"players":{"online":1.5,"max":10}}"#,
            "pas du json",
        ] {
            assert!(parse_status_json(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn rejects_oversized_or_malformed_status_packets() {
        let mut oversized = Vec::new();
        write_varint(&mut oversized, (MAX_STATUS_PACKET_BYTES + 1) as i32);
        assert!(read_status_json(&mut oversized.as_slice()).is_err());

        // Longueur de chaîne supérieure au paquet.
        let mut malformed = Vec::new();
        write_varint(&mut malformed, 400);
        assert!(read_status_json(&mut frame(0x00, &malformed).as_slice()).is_err());

        // Identifiant de paquet inattendu.
        let mut body = Vec::new();
        write_varint(&mut body, 2);
        body.extend_from_slice(b"{}");
        assert!(read_status_json(&mut frame(0x01, &body).as_slice()).is_err());
    }

    #[test]
    fn reads_player_count_from_a_local_minecraft_server() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("écoute");
        let port = listener.local_addr().expect("adresse").port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("connexion");
            let handshake = read_packet(&mut stream).expect("poignée de main");
            let request = read_packet(&mut stream).expect("demande de statut");
            assert_eq!(request, vec![0x00]);
            let mut cursor = io::Cursor::new(handshake.as_slice());
            assert_eq!(read_varint(&mut cursor).expect("id"), 0x00);
            assert_eq!(read_varint(&mut cursor).expect("protocole"), 47);
            let host_length = read_varint(&mut cursor).expect("hôte") as usize;
            let host_start = cursor.position() as usize;
            assert_eq!(&handshake[host_start..host_start + host_length], b"127.0.0.1");
            let rest = &handshake[host_start + host_length..];
            assert_eq!(rest, [port.to_be_bytes()[0], port.to_be_bytes()[1], 0x01]);

            let json = r#"{"version":{"name":"Paper 1.21.4","protocol":769},"players":{"max":100,"online":12},"description":{"text":"Astralith"}}"#;
            let mut body = Vec::new();
            write_varint(&mut body, json.len() as i32);
            body.extend_from_slice(json.as_bytes());
            stream.write_all(&frame(0x00, &body)).expect("réponse");
            stream.flush().expect("envoi");
        });

        let status = query_server_status(&format!("127.0.0.1:{port}"), Duration::from_secs(3))
            .expect("statut");
        assert_eq!(
            status,
            ServerStatus {
                online: 12,
                max: 100
            }
        );
        server.join().expect("serveur simulé");
    }

    #[test]
    fn reports_an_error_when_the_server_is_unreachable() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("écoute");
        let port = listener.local_addr().expect("adresse").port();
        drop(listener);
        let result = query_server_status(&format!("127.0.0.1:{port}"), Duration::from_millis(600));
        assert!(result.is_err());
        assert!(query_server_status("http://pas-un-serveur", Duration::from_secs(1)).is_err());
        assert!(query_server_status("   ", Duration::from_secs(1)).is_err());
    }

    #[test]
    fn gives_up_when_the_server_does_not_answer() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("écoute");
        let port = listener.local_addr().expect("adresse").port();
        let server = thread::spawn(move || {
            let (_stream, _) = listener.accept().expect("connexion");
            thread::sleep(Duration::from_millis(600));
        });
        let started = Instant::now();
        let result = query_server_status(&format!("127.0.0.1:{port}"), Duration::from_millis(250));
        assert!(result.is_err());
        assert!(started.elapsed() < Duration::from_millis(550));
        server.join().expect("serveur simulé");
    }
}
