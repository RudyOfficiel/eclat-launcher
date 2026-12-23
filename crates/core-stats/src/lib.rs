use std::collections::{HashMap, HashSet};

use chrono::{
    DateTime, Datelike, Duration as ChronoDuration, Local, NaiveDate, Timelike, Utc, Weekday,
};
use core_mods::list_installed_mods;
use core_profiles::repo::ProfileRepo;
use eclat_core::{db::Database, error::EclatError, paths::AppPaths};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

pub mod process;
pub mod server_status;
pub mod servers;
pub mod servers_dat;
pub mod worlds;

pub use process::is_process_alive;
pub use server_status::{query_server_status, ServerStatus};
pub use servers::{
    add_server_favorite, list_servers, normalize_server_address, remove_server_favorite, ServerInfo,
};
pub use servers_dat::{
    ensure_default_server_in_instance, DEFAULT_SERVER_ADDRESS, DEFAULT_SERVER_NAME,
};
pub use worlds::{list_worlds, WorldInfo};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaySession {
    pub id: i64,
    pub profile_id: String,
    pub version_id: String,
    pub loader: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub duration_seconds: u64,
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyPlaytime {
    pub date: String,
    pub seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStats {
    pub profile_id: String,
    pub total_seconds: u64,
    pub total_sessions: u64,
    pub longest_session_seconds: u64,
    pub average_session_seconds: u64,
    pub days_played: u64,
    pub current_streak_days: u64,
    pub best_streak_days: u64,
    pub first_played_at: Option<String>,
    pub last_played_at: Option<String>,
    pub favorite_version: Option<String>,
    pub favorite_loader: Option<String>,
    pub mods_installed: u64,
    pub worlds_count: u64,
    pub best_day_seconds: u64,
    pub best_day_date: Option<String>,
    pub daily: Vec<DailyPlaytime>,
    pub recent_sessions: Vec<PlaySession>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeState {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub series: String,
    pub tier: String,
    pub icon: String,
    pub unit: String,
    pub unlocked: bool,
    pub unlocked_at: Option<String>,
    pub progress: u64,
    pub target: u64,
    pub progress_percent: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeSummary {
    pub badges: Vec<BadgeState>,
    pub unlocked_count: u64,
    pub total_count: u64,
    pub newly_unlocked: Vec<BadgeState>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeUnlockedEvent {
    pub profile_id: String,
    pub badges: Vec<BadgeState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BadgeMetric {
    Launches,
    Playtime,
    BestDay,
    Streak,
    DaysPlayed,
    LongestSession,
    AverageSession,
    Mods,
    Versions,
    Worlds,
    Loaders,
    NightOwl,
    EarlyBird,
    WeekendDays,
}

#[derive(Debug, Clone, Copy)]
struct BadgeDefinition {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    tier: &'static str,
    icon: &'static str,
    metric: BadgeMetric,
    unit: &'static str,
    target: u64,
    category: &'static str,
    series: &'static str,
}

impl BadgeDefinition {
    #[allow(clippy::too_many_arguments)]
    const fn new(
        id: &'static str,
        title: &'static str,
        description: &'static str,
        tier: &'static str,
        icon: &'static str,
        metric: BadgeMetric,
        unit: &'static str,
        target: u64,
        category: &'static str,
        series: &'static str,
    ) -> Self {
        Self {
            id,
            title,
            description,
            tier,
            icon,
            metric,
            unit,
            target,
            category,
            series,
        }
    }
}

const CAT_PLAYTIME: &str = "playtime";
const CAT_REGULARITY: &str = "regularity";
const CAT_ENDURANCE: &str = "endurance";
const CAT_COLLECTION: &str = "collection";
const CAT_SPECIAL: &str = "special";

const SERIES_HOURS: &str = "Heures jouées";
const SERIES_BEST_DAY: &str = "Meilleure journée";
const SERIES_STREAK: &str = "Série de jours";
const SERIES_DAYS: &str = "Jours joués";
const SERIES_SESSION: &str = "Durée d'une partie";
const SERIES_AVERAGE: &str = "Durée moyenne";
const SERIES_MODS: &str = "Mods";
const SERIES_VERSIONS: &str = "Versions";
const SERIES_WORLDS: &str = "Mondes";
const SERIES_LOADERS: &str = "Moteurs";
const SERIES_SPECIAL: &str = "Spéciaux";

const BADGES: [BadgeDefinition; 70] = [
    // Temps de jeu — heures jouées
    BadgeDefinition::new("quarter-hour", "Échauffement", "Jouer 15 minutes au total.", "bronze", "footprints", BadgeMetric::Playtime, "seconds", 900, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("half-hour", "Demi-heure", "Jouer 30 minutes au total.", "bronze", "alarm-clock", BadgeMetric::Playtime, "seconds", 1_800, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("first-hour", "Première heure", "Jouer 1 heure au total.", "silver", "clock", BadgeMetric::Playtime, "seconds", 3_600, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("two-hours", "Deux heures", "Jouer 2 heures au total.", "silver", "timer", BadgeMetric::Playtime, "seconds", 7_200, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("five-hours", "Cinq heures", "Jouer 5 heures au total.", "gold", "flame", BadgeMetric::Playtime, "seconds", 18_000, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("ten-hours", "Dix heures", "Jouer 10 heures au total.", "gold", "calendar", BadgeMetric::Playtime, "seconds", 36_000, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("twenty-five-hours", "Vingt-cinq heures", "Jouer 25 heures au total.", "platinum", "medal", BadgeMetric::Playtime, "seconds", 90_000, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("fifty-hours", "Cinquante heures", "Jouer 50 heures au total.", "platinum", "trophy", BadgeMetric::Playtime, "seconds", 180_000, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("hundred-hours", "Cent heures", "Jouer 100 heures au total.", "diamond", "crown", BadgeMetric::Playtime, "seconds", 360_000, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("two-fifty-hours", "Deux cent cinquante heures", "Jouer 250 heures au total.", "diamond", "gem", BadgeMetric::Playtime, "seconds", 900_000, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("five-hundred-hours", "Cinq cents heures", "Jouer 500 heures au total.", "legend", "star", BadgeMetric::Playtime, "seconds", 1_800_000, CAT_PLAYTIME, SERIES_HOURS),
    BadgeDefinition::new("thousand-hours", "Mille heures", "Jouer 1 000 heures au total.", "legend", "sparkles", BadgeMetric::Playtime, "seconds", 3_600_000, CAT_PLAYTIME, SERIES_HOURS),
    // Temps de jeu — meilleure journée
    BadgeDefinition::new("day-1h", "Journée active", "Jouer 1 heure sur une même journée.", "bronze", "sun", BadgeMetric::BestDay, "seconds", 3_600, CAT_PLAYTIME, SERIES_BEST_DAY),
    BadgeDefinition::new("day-2h", "Journée chargée", "Jouer 2 heures sur une même journée.", "bronze", "zap", BadgeMetric::BestDay, "seconds", 7_200, CAT_PLAYTIME, SERIES_BEST_DAY),
    BadgeDefinition::new("day-3h", "Journée intense", "Jouer 3 heures sur une même journée.", "silver", "activity", BadgeMetric::BestDay, "seconds", 10_800, CAT_PLAYTIME, SERIES_BEST_DAY),
    BadgeDefinition::new("day-4h", "Journée de folie", "Jouer 4 heures sur une même journée.", "gold", "rocket", BadgeMetric::BestDay, "seconds", 14_400, CAT_PLAYTIME, SERIES_BEST_DAY),
    BadgeDefinition::new("day-6h", "Journée légendaire", "Jouer 6 heures sur une même journée.", "platinum", "award", BadgeMetric::BestDay, "seconds", 21_600, CAT_PLAYTIME, SERIES_BEST_DAY),
    BadgeDefinition::new("day-8h", "Journée mythique", "Jouer 8 heures sur une même journée.", "diamond", "sunrise", BadgeMetric::BestDay, "seconds", 28_800, CAT_PLAYTIME, SERIES_BEST_DAY),
    // Régularité — série de jours
    BadgeDefinition::new("streak-2", "Deux jours de suite", "Jouer 2 jours d'affilée.", "bronze", "calendar-check", BadgeMetric::Streak, "days", 2, CAT_REGULARITY, SERIES_STREAK),
    BadgeDefinition::new("streak-3", "Trois jours de suite", "Jouer 3 jours d'affilée.", "bronze", "calendar-check", BadgeMetric::Streak, "days", 3, CAT_REGULARITY, SERIES_STREAK),
    BadgeDefinition::new("streak-7", "Une semaine de jeu", "Jouer 7 jours d'affilée.", "silver", "calendar-days", BadgeMetric::Streak, "days", 7, CAT_REGULARITY, SERIES_STREAK),
    BadgeDefinition::new("streak-14", "Deux semaines de suite", "Jouer 14 jours d'affilée.", "silver", "calendar-range", BadgeMetric::Streak, "days", 14, CAT_REGULARITY, SERIES_STREAK),
    BadgeDefinition::new("streak-30", "Un mois de suite", "Jouer 30 jours d'affilée.", "gold", "gem", BadgeMetric::Streak, "days", 30, CAT_REGULARITY, SERIES_STREAK),
    BadgeDefinition::new("streak-60", "Deux mois de suite", "Jouer 60 jours d'affilée.", "platinum", "calendar-clock", BadgeMetric::Streak, "days", 60, CAT_REGULARITY, SERIES_STREAK),
    BadgeDefinition::new("streak-100", "Cent jours de suite", "Jouer 100 jours d'affilée.", "diamond", "calendar", BadgeMetric::Streak, "days", 100, CAT_REGULARITY, SERIES_STREAK),
    BadgeDefinition::new("streak-365", "Un an de suite", "Jouer 365 jours d'affilée.", "legend", "crown", BadgeMetric::Streak, "days", 365, CAT_REGULARITY, SERIES_STREAK),
    // Régularité — jours joués
    BadgeDefinition::new("days-1", "Premier jour", "Jouer un premier jour.", "bronze", "calendar-plus", BadgeMetric::DaysPlayed, "days", 1, CAT_REGULARITY, SERIES_DAYS),
    BadgeDefinition::new("days-5", "Cinq jours de jeu", "Jouer sur 5 jours différents.", "bronze", "calendar", BadgeMetric::DaysPlayed, "days", 5, CAT_REGULARITY, SERIES_DAYS),
    BadgeDefinition::new("days-10", "Dix jours de jeu", "Jouer sur 10 jours différents.", "silver", "calendar-check", BadgeMetric::DaysPlayed, "days", 10, CAT_REGULARITY, SERIES_DAYS),
    BadgeDefinition::new("days-25", "Vingt-cinq jours de jeu", "Jouer sur 25 jours différents.", "silver", "calendar-range", BadgeMetric::DaysPlayed, "days", 25, CAT_REGULARITY, SERIES_DAYS),
    BadgeDefinition::new("days-50", "Cinquante jours de jeu", "Jouer sur 50 jours différents.", "gold", "calendar-clock", BadgeMetric::DaysPlayed, "days", 50, CAT_REGULARITY, SERIES_DAYS),
    BadgeDefinition::new("days-100", "Cent jours de jeu", "Jouer sur 100 jours différents.", "platinum", "layers", BadgeMetric::DaysPlayed, "days", 100, CAT_REGULARITY, SERIES_DAYS),
    BadgeDefinition::new("days-200", "Deux cents jours de jeu", "Jouer sur 200 jours différents.", "diamond", "mountain", BadgeMetric::DaysPlayed, "days", 200, CAT_REGULARITY, SERIES_DAYS),
    BadgeDefinition::new("days-365", "Un an de jeu", "Jouer sur 365 jours différents.", "legend", "trophy", BadgeMetric::DaysPlayed, "days", 365, CAT_REGULARITY, SERIES_DAYS),
    // Endurance — durée d'une partie
    BadgeDefinition::new("session-30min", "Demi-heure d'affilée", "Rester 30 minutes dans une même partie.", "bronze", "hourglass", BadgeMetric::LongestSession, "seconds", 1_800, CAT_ENDURANCE, SERIES_SESSION),
    BadgeDefinition::new("session-1h", "Une heure d'affilée", "Rester 1 heure dans une même partie.", "silver", "clock", BadgeMetric::LongestSession, "seconds", 3_600, CAT_ENDURANCE, SERIES_SESSION),
    BadgeDefinition::new("marathon", "Marathon", "Rester 2 heures dans une même partie.", "silver", "hourglass", BadgeMetric::LongestSession, "seconds", 7_200, CAT_ENDURANCE, SERIES_SESSION),
    BadgeDefinition::new("session-3h", "Semi-marathon", "Rester 3 heures dans une même partie.", "gold", "timer", BadgeMetric::LongestSession, "seconds", 10_800, CAT_ENDURANCE, SERIES_SESSION),
    BadgeDefinition::new("session-4h", "Ultra-marathon", "Rester 4 heures dans une même partie.", "gold", "zap", BadgeMetric::LongestSession, "seconds", 14_400, CAT_ENDURANCE, SERIES_SESSION),
    BadgeDefinition::new("session-6h", "Épreuve d'endurance", "Rester 6 heures dans une même partie.", "platinum", "shield", BadgeMetric::LongestSession, "seconds", 21_600, CAT_ENDURANCE, SERIES_SESSION),
    BadgeDefinition::new("session-8h", "Légende de l'endurance", "Rester 8 heures dans une même partie.", "diamond", "award", BadgeMetric::LongestSession, "seconds", 28_800, CAT_ENDURANCE, SERIES_SESSION),
    // Endurance — durée moyenne
    BadgeDefinition::new("average-15min", "Bon rythme", "Garder une moyenne de 15 minutes par partie.", "bronze", "activity", BadgeMetric::AverageSession, "seconds", 900, CAT_ENDURANCE, SERIES_AVERAGE),
    BadgeDefinition::new("average-30min", "Rythme régulier", "Garder une moyenne de 30 minutes par partie.", "silver", "trending-up", BadgeMetric::AverageSession, "seconds", 1_800, CAT_ENDURANCE, SERIES_AVERAGE),
    BadgeDefinition::new("average-45min", "Belle moyenne", "Garder une moyenne de 45 minutes par partie.", "gold", "target", BadgeMetric::AverageSession, "seconds", 2_700, CAT_ENDURANCE, SERIES_AVERAGE),
    BadgeDefinition::new("average-1h", "Moyenne d'élite", "Garder une moyenne de 1 heure par partie.", "platinum", "medal", BadgeMetric::AverageSession, "seconds", 3_600, CAT_ENDURANCE, SERIES_AVERAGE),
    // Collection — mods
    BadgeDefinition::new("first-mod", "Bricoleur", "Installer un premier mod.", "bronze", "puzzle", BadgeMetric::Mods, "mods", 1, CAT_COLLECTION, SERIES_MODS),
    BadgeDefinition::new("mods-3", "Amateur de mods", "Installer 3 mods.", "bronze", "hammer", BadgeMetric::Mods, "mods", 3, CAT_COLLECTION, SERIES_MODS),
    BadgeDefinition::new("mods-5", "Moddeur en herbe", "Installer 5 mods.", "silver", "blocks", BadgeMetric::Mods, "mods", 5, CAT_COLLECTION, SERIES_MODS),
    BadgeDefinition::new("mod-collector", "Collectionneur", "Installer 10 mods.", "gold", "package", BadgeMetric::Mods, "mods", 10, CAT_COLLECTION, SERIES_MODS),
    BadgeDefinition::new("mods-25", "Archiviste", "Installer 25 mods.", "platinum", "library", BadgeMetric::Mods, "mods", 25, CAT_COLLECTION, SERIES_MODS),
    BadgeDefinition::new("mods-50", "Grand collectionneur", "Installer 50 mods.", "diamond", "boxes", BadgeMetric::Mods, "mods", 50, CAT_COLLECTION, SERIES_MODS),
    BadgeDefinition::new("mods-100", "Légende des mods", "Installer 100 mods.", "legend", "trophy", BadgeMetric::Mods, "mods", 100, CAT_COLLECTION, SERIES_MODS),
    // Collection — versions
    BadgeDefinition::new("versions-2", "Curieux", "Jouer sur 2 versions différentes.", "bronze", "layers", BadgeMetric::Versions, "versions", 2, CAT_COLLECTION, SERIES_VERSIONS),
    BadgeDefinition::new("explorer", "Explorateur", "Jouer sur 3 versions différentes.", "silver", "compass", BadgeMetric::Versions, "versions", 3, CAT_COLLECTION, SERIES_VERSIONS),
    BadgeDefinition::new("versions-5", "Voyageur", "Jouer sur 5 versions différentes.", "gold", "map", BadgeMetric::Versions, "versions", 5, CAT_COLLECTION, SERIES_VERSIONS),
    BadgeDefinition::new("versions-10", "Globe-trotteur", "Jouer sur 10 versions différentes.", "platinum", "globe", BadgeMetric::Versions, "versions", 10, CAT_COLLECTION, SERIES_VERSIONS),
    BadgeDefinition::new("versions-15", "Connaisseur", "Jouer sur 15 versions différentes.", "diamond", "book-open", BadgeMetric::Versions, "versions", 15, CAT_COLLECTION, SERIES_VERSIONS),
    BadgeDefinition::new("versions-20", "Encyclopédie vivante", "Jouer sur 20 versions différentes.", "legend", "graduation-cap", BadgeMetric::Versions, "versions", 20, CAT_COLLECTION, SERIES_VERSIONS),
    // Collection — mondes
    BadgeDefinition::new("worlds-1", "Premier monde", "Avoir au moins 1 monde.", "bronze", "box", BadgeMetric::Worlds, "worlds", 1, CAT_COLLECTION, SERIES_WORLDS),
    BadgeDefinition::new("worlds-3", "Bâtisseur de mondes", "Avoir au moins 3 mondes.", "silver", "hammer", BadgeMetric::Worlds, "worlds", 3, CAT_COLLECTION, SERIES_WORLDS),
    BadgeDefinition::new("worlds-5", "Géographe", "Avoir au moins 5 mondes.", "gold", "map", BadgeMetric::Worlds, "worlds", 5, CAT_COLLECTION, SERIES_WORLDS),
    BadgeDefinition::new("worlds-10", "Cartographe", "Avoir au moins 10 mondes.", "platinum", "compass", BadgeMetric::Worlds, "worlds", 10, CAT_COLLECTION, SERIES_WORLDS),
    BadgeDefinition::new("worlds-20", "Maître des mondes", "Avoir au moins 20 mondes.", "diamond", "mountain", BadgeMetric::Worlds, "worlds", 20, CAT_COLLECTION, SERIES_WORLDS),
    // Collection — moteurs
    BadgeDefinition::new("loaders-2", "Deux moteurs", "Jouer avec 2 moteurs différents.", "bronze", "cpu", BadgeMetric::Loaders, "loaders", 2, CAT_COLLECTION, SERIES_LOADERS),
    BadgeDefinition::new("loaders-3", "Touche-à-tout", "Jouer avec 3 moteurs différents.", "silver", "settings", BadgeMetric::Loaders, "loaders", 3, CAT_COLLECTION, SERIES_LOADERS),
    BadgeDefinition::new("loaders-5", "Maître des moteurs", "Jouer avec les 5 moteurs.", "gold", "crown", BadgeMetric::Loaders, "loaders", 5, CAT_COLLECTION, SERIES_LOADERS),
    // Spéciaux
    BadgeDefinition::new("first-step", "Premier pas", "Lancer une première partie.", "special", "rocket", BadgeMetric::Launches, "count", 1, CAT_SPECIAL, SERIES_SPECIAL),
    BadgeDefinition::new("night-owl", "Oiseau de nuit", "Lancer une partie entre minuit et 5 h.", "special", "moon", BadgeMetric::NightOwl, "count", 1, CAT_SPECIAL, SERIES_SPECIAL),
    BadgeDefinition::new("early-bird", "Lève-tôt", "Lancer une partie entre 5 h et 7 h.", "special", "sunrise", BadgeMetric::EarlyBird, "count", 1, CAT_SPECIAL, SERIES_SPECIAL),
    BadgeDefinition::new("weekend-1", "Week-end de jeu", "Jouer un samedi ou un dimanche.", "special", "sun", BadgeMetric::WeekendDays, "days", 1, CAT_SPECIAL, SERIES_SPECIAL),
];

fn row_to_session(row: &rusqlite::Row<'_>) -> rusqlite::Result<PlaySession> {
    let duration: i64 = row.get(6)?;
    let ok: i64 = row.get(7)?;
    Ok(PlaySession {
        id: row.get(0)?,
        profile_id: row.get(1)?,
        version_id: row.get(2)?,
        loader: row.get(3)?,
        started_at: row.get(4)?,
        ended_at: row.get(5)?,
        duration_seconds: duration.max(0) as u64,
        ok: ok != 0,
    })
}

/// Ouvre une session de jeu pour un profil. La session est clôturée par
/// `finish_session` quand Minecraft se ferme.
pub fn start_session(
    db: &Database,
    profile_id: &str,
    version_id: &str,
    loader: &str,
) -> Result<i64, EclatError> {
    ProfileRepo::new(db).get(profile_id)?;
    let version_id = version_id.trim();
    if version_id.is_empty()
        || version_id.chars().count() > 128
        || version_id.chars().any(char::is_control)
    {
        return Err(EclatError::Validation(
            "L'identifiant de version de la session est invalide.".to_string(),
        ));
    }
    let loader = loader.trim();
    if loader.is_empty()
        || loader.chars().count() > 32
        || loader.chars().any(char::is_control)
    {
        return Err(EclatError::Validation(
            "Le chargeur de la session est invalide.".to_string(),
        ));
    }
    let started_at = Utc::now().to_rfc3339();
    let connection = db.connect()?;
    connection.execute(
        "INSERT INTO play_sessions (profile_id, version_id, loader, started_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![profile_id, version_id, loader, &started_at],
    )?;
    Ok(connection.last_insert_rowid())
}

/// Clôture une session et enregistre sa durée réelle.
pub fn finish_session(
    db: &Database,
    session_id: i64,
    ok: bool,
) -> Result<PlaySession, EclatError> {
    let connection = db.connect()?;
    let started_at: Option<String> = connection
        .query_row(
            "SELECT started_at FROM play_sessions WHERE id = ?1 AND ended_at IS NULL",
            [session_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(started_at) = started_at else {
        return Err(EclatError::NotFound(
            "Cette session de jeu n'existe pas ou est déjà terminée.".to_string(),
        ));
    };
    let started = DateTime::parse_from_rfc3339(&started_at)
        .map_err(|_| EclatError::Validation("La date de début de session est invalide.".to_string()))?;
    let now = Utc::now();
    let duration_seconds = (now.signed_duration_since(started.with_timezone(&Utc)))
        .num_seconds()
        .max(0) as u64;
    let ended_at = now.to_rfc3339();
    connection.execute(
        "UPDATE play_sessions
         SET ended_at = ?2, duration_seconds = ?3, ok = ?4
         WHERE id = ?1 AND ended_at IS NULL",
        params![session_id, &ended_at, duration_seconds as i64, i64::from(ok)],
    )?;
    connection
        .query_row(
            "SELECT id, profile_id, version_id, loader, started_at, ended_at,
                    duration_seconds, ok
             FROM play_sessions WHERE id = ?1",
            [session_id],
            row_to_session,
        )
        .map_err(EclatError::from)
}

/// Session encore ouverte dont le processus Minecraft est toujours vivant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenSession {
    pub session_id: i64,
    pub profile_id: String,
    pub pid: u32,
}

fn parse_rfc3339_utc(value: &str) -> Result<DateTime<Utc>, EclatError> {
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.with_timezone(&Utc))
        .map_err(|_| {
            EclatError::Validation("La date de début de session est invalide.".to_string())
        })
}

/// Enregistre l'identifiant du processus Java de la session, pour pouvoir
/// vérifier sa présence après une fermeture du launcher.
pub fn set_session_pid(db: &Database, session_id: i64, pid: u32) -> Result<(), EclatError> {
    let connection = db.connect()?;
    let changed = connection.execute(
        "UPDATE play_sessions SET pid = ?2 WHERE id = ?1 AND ended_at IS NULL",
        params![session_id, pid as i64],
    )?;
    if changed == 0 {
        return Err(EclatError::NotFound(
            "Cette session de jeu n'existe pas ou est déjà terminée.".to_string(),
        ));
    }
    Ok(())
}

/// Met à jour la dernière activité connue de la session (appelée pendant la
/// lecture des journaux, au plus quelques fois par minute).
pub fn heartbeat_session(db: &Database, session_id: i64) -> Result<(), EclatError> {
    let now = Utc::now().to_rfc3339();
    let connection = db.connect()?;
    connection.execute(
        "UPDATE play_sessions SET last_seen_at = ?2 WHERE id = ?1 AND ended_at IS NULL",
        params![session_id, &now],
    )?;
    Ok(())
}

/// Clôture une session à l'instant présent et enregistre le temps passé sur
/// chaque serveur d'après le journal Minecraft de l'instance.
pub fn finalize_session(
    db: &Database,
    paths: &AppPaths,
    session_id: i64,
    ok: bool,
) -> Result<PlaySession, EclatError> {
    let connection = db.connect()?;
    let row: Option<(String, String)> = connection
        .query_row(
            "SELECT profile_id, started_at FROM play_sessions
             WHERE id = ?1 AND ended_at IS NULL",
            [session_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    drop(connection);
    let Some((profile_id, started_at)) = row else {
        return Err(EclatError::NotFound(
            "Cette session de jeu n'existe pas ou est déjà terminée.".to_string(),
        ));
    };
    let started = parse_rfc3339_utc(&started_at)?;
    let now = Utc::now();
    let ended_now = now.max(started);
    let duration_seconds = (ended_now - started).num_seconds().max(0) as u64;
    let ended_at = ended_now.to_rfc3339();

    let connection = db.connect()?;
    connection.execute(
        "UPDATE play_sessions
         SET ended_at = ?2, duration_seconds = ?3, ok = ?4
         WHERE id = ?1 AND ended_at IS NULL",
        params![
            session_id,
            &ended_at,
            duration_seconds as i64,
            i64::from(ok)
        ],
    )?;
    let session = connection
        .query_row(
            "SELECT id, profile_id, version_id, loader, started_at, ended_at,
                    duration_seconds, ok
             FROM play_sessions WHERE id = ?1",
            [session_id],
            row_to_session,
        )
        .map_err(EclatError::from)?;
    drop(connection);

    if let Ok(instance) = paths.instance_dir(&profile_id) {
        let _ = servers::attribute_server_playtime_from_log(
            db,
            &instance,
            &profile_id,
            started,
            ended_now,
        );
    }
    Ok(session)
}

/// Réconcilie les sessions laissées ouvertes par un launcher fermé pendant une
/// partie. Une session dont le processus Java vit encore reste ouverte et est
/// renvoyée ; les autres sont clôturées avec la dernière activité réelle
/// (date du journal Minecraft de l'instance, sinon dernier battement de cœur,
/// sinon le début) pour ne jamais inventer de temps de jeu.
pub fn reconcile_open_sessions(
    db: &Database,
    paths: &AppPaths,
) -> Result<Vec<OpenSession>, EclatError> {
    let connection = db.connect()?;
    let mut statement = connection.prepare(
        "SELECT id, profile_id, pid, started_at, last_seen_at
         FROM play_sessions
         WHERE ended_at IS NULL
         ORDER BY started_at ASC, id ASC",
    )?;
    let rows: Vec<(i64, String, Option<i64>, String, Option<String>)> = statement
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(statement);
    drop(connection);

    let now = Utc::now();
    let mut alive = Vec::new();
    for (session_id, profile_id, pid, started_at, last_seen_at) in rows {
        if let Some(pid) = pid.and_then(|value| u32::try_from(value).ok()) {
            if pid > 0 && process::is_process_alive(pid) {
                alive.push(OpenSession {
                    session_id,
                    profile_id,
                    pid,
                });
                continue;
            }
        }

        let started = parse_rfc3339_utc(&started_at).unwrap_or(now).min(now);
        let instance = paths.instance_dir(&profile_id).ok();
        let mut end: Option<DateTime<Utc>> = None;
        if let Some(instance) = &instance {
            if let Ok(metadata) = std::fs::metadata(instance.join("logs").join("latest.log")) {
                if let Ok(modified) = metadata.modified() {
                    let modified: DateTime<Utc> = modified.into();
                    if modified >= started {
                        end = Some(modified.min(now));
                    }
                }
            }
        }
        if end.is_none() {
            if let Some(seen) = last_seen_at
                .as_deref()
                .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
                .map(|date| date.with_timezone(&Utc))
            {
                if seen >= started {
                    end = Some(seen.min(now));
                }
            }
        }
        let end = end.unwrap_or(started).max(started);
        let duration_seconds = (end - started).num_seconds().max(0) as u64;
        let ended_at = end.to_rfc3339();

        let connection = db.connect()?;
        connection.execute(
            "UPDATE play_sessions
             SET ended_at = ?2, duration_seconds = ?3, ok = 0
             WHERE id = ?1 AND ended_at IS NULL",
            params![session_id, &ended_at, duration_seconds as i64],
        )?;
        drop(connection);

        if let Some(instance) = instance {
            let _ = servers::attribute_server_playtime_from_log(
                db,
                &instance,
                &profile_id,
                started,
                end,
            );
        }
    }
    Ok(alive)
}

fn alive_pids(db: &Database, profile_filter: Option<&str>) -> Result<Vec<u32>, EclatError> {
    let connection = db.connect()?;
    let mut pids = Vec::new();
    match profile_filter {
        Some(profile_id) => {
            let mut statement = connection.prepare(
                "SELECT pid FROM play_sessions
                 WHERE ended_at IS NULL AND pid IS NOT NULL AND profile_id = ?1",
            )?;
            let rows = statement.query_map([profile_id], |row| row.get::<_, i64>(0))?;
            for row in rows {
                if let Ok(pid) = u32::try_from(row?) {
                    pids.push(pid);
                }
            }
        }
        None => {
            let mut statement = connection.prepare(
                "SELECT pid FROM play_sessions
                 WHERE ended_at IS NULL AND pid IS NOT NULL",
            )?;
            let rows = statement.query_map([], |row| row.get::<_, i64>(0))?;
            for row in rows {
                if let Ok(pid) = u32::try_from(row?) {
                    pids.push(pid);
                }
            }
        }
    }
    Ok(pids.into_iter().filter(|pid| *pid > 0).collect())
}

/// Vrai si une session ouverte avec un processus Java encore vivant existe
/// pour ce profil (jeu lancé, éventuellement par un ancien launcher fermé).
pub fn profile_has_running_session(db: &Database, profile_id: &str) -> Result<bool, EclatError> {
    Ok(alive_pids(db, Some(profile_id))?
        .into_iter()
        .any(process::is_process_alive))
}

/// Vrai si au moins une session de jeu est encore en cours pour un profil.
pub fn has_running_session(db: &Database) -> Result<bool, EclatError> {
    Ok(alive_pids(db, None)?
        .into_iter()
        .any(process::is_process_alive))
}

/// Ferme les sessions restées ouvertes après un arrêt brutal du launcher.
/// Elles sont conservées avec une durée nulle pour ne pas inventer de temps.
pub fn close_open_sessions(db: &Database) -> Result<usize, EclatError> {
    let connection = db.connect()?;
    let updated = connection.execute(
        "UPDATE play_sessions
         SET ended_at = started_at, duration_seconds = 0, ok = 0
         WHERE ended_at IS NULL",
        [],
    )?;
    Ok(updated)
}

struct ComputedStats {
    stats: PlayerStats,
    distinct_versions: u64,
    distinct_loaders: u64,
    total_launches: u64,
    night_sessions: u64,
    early_bird: bool,
    weekend_days: u64,
}

fn parse_local(value: &str) -> Option<DateTime<Local>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|date| date.with_timezone(&Local))
}

fn favorite(map: &HashMap<String, (u64, u64)>) -> Option<String> {
    map.iter()
        .max_by(|left, right| {
            left.1
                .cmp(&right.1)
                .then_with(|| right.0.cmp(left.0))
        })
        .map(|(key, _)| key.clone())
}

fn compute_stats(
    db: &Database,
    paths: &AppPaths,
    profile_id: &str,
) -> Result<ComputedStats, EclatError> {
    ProfileRepo::new(db).get(profile_id)?;
    let connection = db.connect()?;
    let mut statement = connection.prepare(
        "SELECT id, profile_id, version_id, loader, started_at, ended_at,
                duration_seconds, ok
         FROM play_sessions
         WHERE profile_id = ?1 AND ended_at IS NOT NULL AND duration_seconds > 0
         ORDER BY started_at ASC, id ASC",
    )?;
    let sessions: Vec<PlaySession> = statement
        .query_map([profile_id], row_to_session)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(statement);
    let total_launches: u64 = connection.query_row(
        "SELECT COUNT(*) FROM play_sessions WHERE profile_id = ?1",
        [profile_id],
        |row| row.get::<_, i64>(0),
    )? as u64;

    let mut total_seconds = 0u64;
    let mut longest_session_seconds = 0u64;
    let mut first_played_at: Option<String> = None;
    let mut last_played_at: Option<String> = None;
    let mut day_seconds: HashMap<NaiveDate, u64> = HashMap::new();
    let mut version_totals: HashMap<String, (u64, u64)> = HashMap::new();
    let mut loader_totals: HashMap<String, (u64, u64)> = HashMap::new();
    let mut versions: HashSet<String> = HashSet::new();
    let mut night_sessions = 0u64;
    let mut early_bird = false;
    let mut weekend_dates: HashSet<NaiveDate> = HashSet::new();

    for session in &sessions {
        total_seconds = total_seconds.saturating_add(session.duration_seconds);
        longest_session_seconds = longest_session_seconds.max(session.duration_seconds);
        if first_played_at.is_none() {
            first_played_at = Some(session.started_at.clone());
        }
        last_played_at = Some(
            session
                .ended_at
                .clone()
                .unwrap_or_else(|| session.started_at.clone()),
        );
        versions.insert(session.version_id.clone());
        let version_entry = version_totals
            .entry(session.version_id.clone())
            .or_insert((0, 0));
        version_entry.0 = version_entry.0.saturating_add(session.duration_seconds);
        version_entry.1 += 1;
        let loader_entry = loader_totals.entry(session.loader.clone()).or_insert((0, 0));
        loader_entry.0 = loader_entry.0.saturating_add(session.duration_seconds);
        loader_entry.1 += 1;
        if let Some(local) = parse_local(&session.started_at) {
            let date = local.date_naive();
            let entry = day_seconds.entry(date).or_insert(0);
            *entry = entry.saturating_add(session.duration_seconds);
            let hour = local.hour();
            if hour < 5 {
                night_sessions += 1;
            } else if hour < 7 {
                early_bird = true;
            }
            if matches!(local.weekday(), Weekday::Sat | Weekday::Sun) {
                weekend_dates.insert(date);
            }
        }
    }

    let total_sessions = sessions.len() as u64;
    let average_session_seconds = if total_sessions > 0 {
        total_seconds / total_sessions
    } else {
        0
    };
    let today = Local::now().date_naive();

    let mut sorted_days: Vec<NaiveDate> = day_seconds.keys().copied().collect();
    sorted_days.sort_unstable();
    let mut best_streak_days = 0u64;
    let mut running = 0u64;
    let mut previous: Option<NaiveDate> = None;
    for day in &sorted_days {
        if previous.is_some_and(|value| *day == value + ChronoDuration::days(1)) {
            running += 1;
        } else {
            running = 1;
        }
        best_streak_days = best_streak_days.max(running);
        previous = Some(*day);
    }

    let mut current_streak_days = 0u64;
    let mut cursor = if day_seconds.contains_key(&today) {
        Some(today)
    } else if day_seconds.contains_key(&(today - ChronoDuration::days(1))) {
        Some(today - ChronoDuration::days(1))
    } else {
        None
    };
    while let Some(day) = cursor {
        if !day_seconds.contains_key(&day) {
            break;
        }
        current_streak_days += 1;
        cursor = Some(day - ChronoDuration::days(1));
    }

    let best_day = day_seconds
        .iter()
        .max_by(|left, right| left.1.cmp(right.1).then_with(|| right.0.cmp(left.0)));
    let best_day_seconds = best_day.map(|(_, seconds)| *seconds).unwrap_or(0);
    let best_day_date = best_day.map(|(date, _)| date.format("%Y-%m-%d").to_string());

    let daily = (0..14)
        .rev()
        .map(|offset| {
            let date = today - ChronoDuration::days(offset);
            DailyPlaytime {
                date: date.format("%Y-%m-%d").to_string(),
                seconds: day_seconds.get(&date).copied().unwrap_or(0),
            }
        })
        .collect();

    let mods_installed = list_installed_mods(paths, profile_id)
        .map(|mods| mods.iter().filter(|entry| entry.present).count() as u64)
        .unwrap_or(0);
    let worlds_count = paths
        .instance_dir(profile_id)
        .ok()
        .and_then(|instance| std::fs::read_dir(instance.join("saves")).ok())
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                .count() as u64
        })
        .unwrap_or(0);

    let recent_sessions = sessions.iter().rev().take(10).cloned().collect();
    let stats = PlayerStats {
        profile_id: profile_id.to_string(),
        total_seconds,
        total_sessions,
        longest_session_seconds,
        average_session_seconds,
        days_played: day_seconds.len() as u64,
        current_streak_days,
        best_streak_days,
        first_played_at,
        last_played_at,
        favorite_version: favorite(&version_totals),
        favorite_loader: favorite(&loader_totals),
        mods_installed,
        worlds_count,
        best_day_seconds,
        best_day_date,
        daily,
        recent_sessions,
    };
    Ok(ComputedStats {
        stats,
        distinct_versions: versions.len() as u64,
        distinct_loaders: loader_totals.len() as u64,
        total_launches,
        night_sessions,
        early_bird,
        weekend_days: weekend_dates.len() as u64,
    })
}

/// Calcule les statistiques locales d'un profil. Rien n'est envoyé sur le réseau.
pub fn player_stats(
    db: &Database,
    paths: &AppPaths,
    profile_id: &str,
) -> Result<PlayerStats, EclatError> {
    Ok(compute_stats(db, paths, profile_id)?.stats)
}

fn progress_for(metric: BadgeMetric, computed: &ComputedStats) -> u64 {
    match metric {
        BadgeMetric::Launches => computed.total_launches,
        BadgeMetric::Playtime => computed.stats.total_seconds,
        BadgeMetric::BestDay => computed.stats.best_day_seconds,
        BadgeMetric::Streak => computed.stats.best_streak_days,
        BadgeMetric::DaysPlayed => computed.stats.days_played,
        BadgeMetric::LongestSession => computed.stats.longest_session_seconds,
        BadgeMetric::AverageSession => computed.stats.average_session_seconds,
        BadgeMetric::Mods => computed.stats.mods_installed,
        BadgeMetric::Versions => computed.distinct_versions,
        BadgeMetric::Worlds => computed.stats.worlds_count,
        BadgeMetric::Loaders => computed.distinct_loaders,
        BadgeMetric::NightOwl => computed.night_sessions,
        BadgeMetric::EarlyBird => u64::from(computed.early_bird),
        BadgeMetric::WeekendDays => computed.weekend_days,
    }
}

/// Évalue les 70 badges, enregistre les nouveaux déblocages et renvoie l'état
/// complet. `newly_unlocked` ne contient que les badges débloqués pendant cet
/// appel, pour déclencher une seule animation et un seul son.
pub fn evaluate_badges(
    db: &Database,
    paths: &AppPaths,
    profile_id: &str,
) -> Result<BadgeSummary, EclatError> {
    let computed = compute_stats(db, paths, profile_id)?;
    let connection = db.connect()?;
    let mut unlocked: HashMap<String, String> = HashMap::new();
    {
        let mut statement = connection.prepare(
            "SELECT badge_id, unlocked_at FROM unlocked_badges WHERE profile_id = ?1",
        )?;
        let rows = statement.query_map([profile_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (id, unlocked_at) = row?;
            unlocked.insert(id, unlocked_at);
        }
    }

    let now = Utc::now().to_rfc3339();
    let mut badges = Vec::with_capacity(BADGES.len());
    let mut newly_unlocked = Vec::new();
    for definition in BADGES.iter() {
        let raw_progress = progress_for(definition.metric, &computed);
        let progress = raw_progress.min(definition.target);
        let mut unlocked_at = unlocked.get(definition.id).cloned();
        let mut unlocked_now = false;
        if unlocked_at.is_none() && raw_progress >= definition.target {
            let inserted = connection.execute(
                "INSERT OR IGNORE INTO unlocked_badges (profile_id, badge_id, unlocked_at)
                 VALUES (?1, ?2, ?3)",
                params![profile_id, definition.id, &now],
            )?;
            if inserted > 0 {
                unlocked_at = Some(now.clone());
                unlocked_now = true;
            } else {
                unlocked_at = connection
                    .query_row(
                        "SELECT unlocked_at FROM unlocked_badges
                         WHERE profile_id = ?1 AND badge_id = ?2",
                        params![profile_id, definition.id],
                        |row| row.get(0),
                    )
                    .optional()?;
            }
        }
        let is_unlocked = unlocked_at.is_some();
        let progress_percent = if definition.target == 0 {
            100.0
        } else {
            ((progress as f64 / definition.target as f64) * 1000.0).round() / 10.0
        };
        let state = BadgeState {
            id: definition.id.to_string(),
            title: definition.title.to_string(),
            description: definition.description.to_string(),
            category: definition.category.to_string(),
            series: definition.series.to_string(),
            tier: definition.tier.to_string(),
            icon: definition.icon.to_string(),
            unit: definition.unit.to_string(),
            unlocked: is_unlocked,
            unlocked_at: unlocked_at.clone(),
            progress,
            target: definition.target,
            progress_percent: progress_percent.clamp(0.0, 100.0),
        };
        if unlocked_now {
            newly_unlocked.push(state.clone());
        }
        badges.push(state);
    }
    let unlocked_count = badges.iter().filter(|badge| badge.unlocked).count() as u64;
    Ok(BadgeSummary {
        badges,
        unlocked_count,
        total_count: BADGES.len() as u64,
        newly_unlocked,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Datelike, TimeZone};
    use core_profiles::model::{LoaderKind, NewProfile};
    use eclat_core::paths::AppPaths;

    fn setup() -> (tempfile::TempDir, Database, AppPaths, String) {
        let directory = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths::with_root(directory.path());
        paths.ensure().expect("paths");
        let db = Database::open(paths.db_file()).expect("db");
        let profile = ProfileRepo::new(&db)
            .create(NewProfile {
                name: "Test".to_string(),
                player_name: Some("Joueur".to_string()),
                description: None,
                mc_version: "1.21.1".to_string(),
                loader: LoaderKind::Fabric,
                loader_version: Some("0.16.0".to_string()),
                ram_mb: 2048,
            })
            .expect("profile");
        (directory, db, paths, profile.id)
    }

    fn insert_session(
        db: &Database,
        profile_id: &str,
        version_id: &str,
        loader: &str,
        started: DateTime<Local>,
        duration_seconds: u64,
        ok: bool,
    ) {
        let ended = started + ChronoDuration::seconds(duration_seconds as i64);
        let connection = db.connect().expect("connect");
        connection
            .execute(
                "INSERT INTO play_sessions
                 (profile_id, version_id, loader, started_at, ended_at, duration_seconds, ok)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    profile_id,
                    version_id,
                    loader,
                    started.to_rfc3339(),
                    ended.to_rfc3339(),
                    duration_seconds as i64,
                    i64::from(ok)
                ],
            )
            .expect("insert session");
    }

    fn local_noon(days_ago: i64) -> DateTime<Local> {
        let date = Local::now().date_naive() - ChronoDuration::days(days_ago);
        Local
            .with_ymd_and_hms(date.year(), date.month(), date.day(), 12, 0, 0)
            .single()
            .expect("local noon")
    }

    #[test]
    fn badge_catalog_has_seventy_unique_badges() {
        assert_eq!(BADGES.len(), 70);
        let mut ids = HashSet::new();
        for badge in BADGES.iter() {
            assert!(ids.insert(badge.id), "id en double : {}", badge.id);
            assert!(badge.target > 0);
            assert!(!badge.title.is_empty());
            assert!(!badge.description.is_empty());
            assert!(!badge.category.is_empty());
            assert!(!badge.series.is_empty());
            assert!(
                [
                    "bronze", "silver", "gold", "platinum", "diamond", "legend", "special",
                ]
                .contains(&badge.tier),
                "palier inconnu : {}",
                badge.tier
            );
        }
        for removed in ["ten-sessions", "fifty-sessions", "hundred-sessions"] {
            assert!(
                !ids.contains(removed),
                "badge supprimé encore présent : {removed}"
            );
        }
    }

    #[test]
    fn records_and_finishes_a_session() {
        let (_dir, db, paths, profile_id) = setup();
        let session_id = start_session(&db, &profile_id, "1.21.1", "fabric").expect("start");
        let connection = db.connect().expect("connect");
        let past = (Utc::now() - ChronoDuration::seconds(5)).to_rfc3339();
        connection
            .execute(
                "UPDATE play_sessions SET started_at = ?2 WHERE id = ?1",
                params![session_id, past],
            )
            .expect("backdate");
        let session = finish_session(&db, session_id, true).expect("finish");
        assert!(session.duration_seconds >= 5);
        assert!(session.ended_at.is_some());
        assert!(session.ok);
        let stats = player_stats(&db, &paths, &profile_id).expect("stats");
        assert_eq!(stats.total_sessions, 1);
        assert!(stats.total_seconds >= 5);
        assert!(finish_session(&db, session_id, true).is_err());
    }

    #[test]
    fn computes_totals_streaks_and_favorites() {
        let (_dir, db, paths, profile_id) = setup();
        insert_session(&db, &profile_id, "1.20.1", "fabric", local_noon(0), 3_600, true);
        insert_session(&db, &profile_id, "1.20.1", "fabric", local_noon(1), 1_800, true);
        insert_session(&db, &profile_id, "1.21.1", "vanilla", local_noon(2), 900, true);
        insert_session(&db, &profile_id, "1.21.1", "vanilla", local_noon(4), 600, true);
        // Une session annulée avant tout temps de jeu ne compte pas.
        insert_session(&db, &profile_id, "1.21.1", "vanilla", local_noon(0), 0, false);

        let stats = player_stats(&db, &paths, &profile_id).expect("stats");
        assert_eq!(stats.total_seconds, 6_900);
        assert_eq!(stats.total_sessions, 4);
        assert_eq!(stats.longest_session_seconds, 3_600);
        assert_eq!(stats.average_session_seconds, 1_725);
        assert_eq!(stats.days_played, 4);
        assert_eq!(stats.current_streak_days, 3);
        assert_eq!(stats.best_streak_days, 3);
        assert_eq!(stats.favorite_version.as_deref(), Some("1.20.1"));
        assert_eq!(stats.favorite_loader.as_deref(), Some("fabric"));
        assert_eq!(stats.best_day_seconds, 3_600);
        assert_eq!(stats.best_day_date.as_deref(), Some(Local::now().date_naive().format("%Y-%m-%d").to_string().as_str()));
        assert_eq!(stats.daily.len(), 14);
        assert_eq!(stats.daily.last().map(|day| day.seconds), Some(3_600));
        assert_eq!(stats.recent_sessions.len(), 4);
        assert_eq!(stats.recent_sessions[0].duration_seconds, 3_600);
        assert!(stats.first_played_at.is_some());
        assert!(stats.last_played_at.is_some());
    }

    #[test]
    fn unlocks_badges_once_and_persists_progress() {
        let (_dir, db, paths, profile_id) = setup();
        insert_session(&db, &profile_id, "1.21.1", "fabric", local_noon(0), 3_600, true);
        let first = evaluate_badges(&db, &paths, &profile_id).expect("evaluate");
        assert_eq!(first.total_count, 70);
        let first_ids: Vec<&str> = first
            .newly_unlocked
            .iter()
            .map(|badge| badge.id.as_str())
            .collect();
        assert!(first_ids.contains(&"first-step"));
        assert!(first_ids.contains(&"quarter-hour"));
        assert!(first_ids.contains(&"first-hour"));
        assert!(first_ids.contains(&"day-1h"));
        assert!(first_ids.contains(&"days-1"));
        assert!(!first_ids.contains(&"five-hours"));
        assert!(first.unlocked_count >= 10);

        let second = evaluate_badges(&db, &paths, &profile_id).expect("evaluate again");
        assert!(second.newly_unlocked.is_empty());
        assert_eq!(second.unlocked_count, first.unlocked_count);
        let five_hours = second
            .badges
            .iter()
            .find(|badge| badge.id == "five-hours")
            .expect("five-hours badge");
        assert!(!five_hours.unlocked);
        assert_eq!(five_hours.progress, 3_600);
        assert_eq!(five_hours.target, 18_000);
        assert_eq!(five_hours.progress_percent, 20.0);
        assert_eq!(five_hours.category, "playtime");
        assert_eq!(five_hours.series, "Heures jouées");

        insert_session(&db, &profile_id, "1.21.1", "fabric", local_noon(1), 14_400, true);
        let third = evaluate_badges(&db, &paths, &profile_id).expect("evaluate 5h");
        let third_ids: Vec<&str> = third
            .newly_unlocked
            .iter()
            .map(|badge| badge.id.as_str())
            .collect();
        assert!(third_ids.contains(&"five-hours"));
        assert!(third_ids.contains(&"two-hours"));
        assert!(third_ids.contains(&"marathon"));
        assert!(third_ids.contains(&"streak-2"));
        assert!(third_ids.contains(&"day-4h"));
        assert!(!third_ids.contains(&"ten-hours"));
        assert!(third.unlocked_count > first.unlocked_count);
    }

    #[test]
    fn unlocks_night_owl_explorer_and_mod_badges() {
        let (_dir, db, paths, profile_id) = setup();
        let today = Local::now().date_naive();
        let night = Local
            .with_ymd_and_hms(today.year(), today.month(), today.day(), 2, 30, 0)
            .single()
            .expect("night");
        insert_session(&db, &profile_id, "1.20.1", "fabric", night, 600, true);
        insert_session(&db, &profile_id, "1.20.4", "fabric", local_noon(1), 600, true);
        insert_session(&db, &profile_id, "1.21.1", "fabric", local_noon(2), 600, true);

        let mods = paths.instance_dir(&profile_id).expect("instance").join("mods");
        std::fs::create_dir_all(&mods).expect("mods dir");
        std::fs::write(mods.join("sodium.jar"), b"jar").expect("mod file");
        let manifest = serde_json::json!({
            "version": 1,
            "mods": [{
                "projectId": "sodium",
                "versionId": "v1",
                "name": "Sodium",
                "filename": "sodium.jar",
                "sha1": "a".repeat(40),
                "installedAt": "2026-01-01T00:00:00Z",
                "gameVersion": "1.21.1",
                "loader": "fabric",
                "dependencies": [],
                "sizeBytes": 3,
                "present": true
            }]
        });
        std::fs::write(
            mods.join(core_mods::MANIFEST_FILE),
            serde_json::to_vec(&manifest).expect("manifest"),
        )
        .expect("write manifest");

        let summary = evaluate_badges(&db, &paths, &profile_id).expect("evaluate");
        let ids: Vec<&str> = summary
            .newly_unlocked
            .iter()
            .map(|badge| badge.id.as_str())
            .collect();
        assert!(ids.contains(&"night-owl"));
        assert!(ids.contains(&"explorer"));
        assert!(ids.contains(&"first-mod"));
        assert!(!ids.contains(&"mod-collector"));
        let stats = player_stats(&db, &paths, &profile_id).expect("stats");
        assert_eq!(stats.mods_installed, 1);
    }

    #[test]
    fn unlocks_early_bird_weekend_and_loader_badges() {
        let (_dir, db, paths, profile_id) = setup();
        let today = Local::now().date_naive();
        let mut saturday = today;
        while saturday.weekday() != Weekday::Sat {
            saturday = saturday - ChronoDuration::days(1);
        }
        let morning = Local
            .with_ymd_and_hms(saturday.year(), saturday.month(), saturday.day(), 6, 30, 0)
            .single()
            .expect("morning");
        insert_session(&db, &profile_id, "1.20.1", "fabric", morning, 900, true);
        insert_session(&db, &profile_id, "1.20.4", "quilt", local_noon(0), 900, true);
        insert_session(&db, &profile_id, "1.21.1", "vanilla", local_noon(1), 900, true);

        let summary = evaluate_badges(&db, &paths, &profile_id).expect("evaluate");
        let ids: Vec<&str> = summary
            .newly_unlocked
            .iter()
            .map(|badge| badge.id.as_str())
            .collect();
        assert!(ids.contains(&"early-bird"));
        assert!(ids.contains(&"weekend-1"));
        assert!(ids.contains(&"loaders-2"));
        assert!(ids.contains(&"loaders-3"));
        assert!(ids.contains(&"versions-2"));
        assert!(!ids.contains(&"loaders-5"));
        assert!(!ids.contains(&"versions-5"));
    }

    #[test]
    fn closes_open_sessions_and_cascades_on_profile_delete() {
        let (_dir, db, paths, profile_id) = setup();
        let session_id = start_session(&db, &profile_id, "1.21.1", "fabric").expect("start");
        assert_eq!(close_open_sessions(&db).expect("close"), 1);
        let connection = db.connect().expect("connect");
        let (ended_at, duration): (Option<String>, i64) = connection
            .query_row(
                "SELECT ended_at, duration_seconds FROM play_sessions WHERE id = ?1",
                [session_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("row");
        assert!(ended_at.is_some());
        assert_eq!(duration, 0);

        insert_session(&db, &profile_id, "1.21.1", "fabric", local_noon(0), 3_600, true);
        let _ = evaluate_badges(&db, &paths, &profile_id).expect("evaluate");
        ProfileRepo::new(&db).delete(&profile_id).expect("delete profile");
        let sessions: i64 = connection
            .query_row(
                "SELECT count(*) FROM play_sessions WHERE profile_id = ?1",
                [&profile_id],
                |row| row.get(0),
            )
            .expect("count sessions");
        let badges: i64 = connection
            .query_row(
                "SELECT count(*) FROM unlocked_badges WHERE profile_id = ?1",
                [&profile_id],
                |row| row.get(0),
            )
            .expect("count badges");
        assert_eq!(sessions, 0);
        assert_eq!(badges, 0);
    }

    #[test]
    fn tracks_pid_heartbeat_and_finalize_with_server_playtime() {
        let (_dir, db, paths, profile_id) = setup();
        let session_id = start_session(&db, &profile_id, "1.21.1", "fabric").expect("start");
        set_session_pid(&db, session_id, 999_999).expect("pid");
        heartbeat_session(&db, session_id).expect("heartbeat");
        let seen: Option<String> = db
            .connect()
            .expect("connect")
            .query_row(
                "SELECT last_seen_at FROM play_sessions WHERE id = ?1",
                [session_id],
                |row| row.get(0),
            )
            .expect("row");
        assert!(seen.is_some());

        let started = Utc::now() - ChronoDuration::seconds(120);
        db.connect()
            .expect("connect")
            .execute(
                "UPDATE play_sessions SET started_at = ?2 WHERE id = ?1",
                params![session_id, started.to_rfc3339()],
            )
            .expect("backdate started");
        let instance = paths.instance_dir(&profile_id).expect("instance");
        std::fs::create_dir_all(instance.join("logs")).expect("logs dir");
        let local_start = started.with_timezone(&Local);
        let fmt = |offset: i64| -> String {
            (local_start + ChronoDuration::seconds(offset))
                .format("%H:%M:%S")
                .to_string()
        };
        std::fs::write(
            instance.join("logs").join("latest.log"),
            format!(
                "[{}] [Render thread/INFO]: Connecting to play.example.com, 25565\n[{}] [Render thread/INFO]: Disconnected from server\n",
                fmt(10),
                fmt(70)
            ),
        )
        .expect("write log");

        let session = finalize_session(&db, &paths, session_id, true).expect("finalize");
        assert!(session.duration_seconds >= 120);
        assert!(session.ended_at.is_some());
        let servers = list_servers(&db, &profile_id).expect("servers");
        let server = servers
            .iter()
            .find(|server| server.address == "play.example.com")
            .expect("server row");
        assert_eq!(server.playtime_seconds, 60);
        assert!(!profile_has_running_session(&db, &profile_id).expect("running"));
    }

    #[test]
    fn reconcile_closes_dead_sessions_and_keeps_running_ones() {
        let (_dir, db, paths, profile_id) = setup();
        let past = Utc::now() - ChronoDuration::hours(1);
        let dead = start_session(&db, &profile_id, "1.21.1", "fabric").expect("start dead");
        {
            let connection = db.connect().expect("connect");
            connection
                .execute(
                    "UPDATE play_sessions SET started_at = ?2, pid = ?3, last_seen_at = ?2 WHERE id = ?1",
                    params![dead, past.to_rfc3339(), 999_998i64],
                )
                .expect("prepare dead");
        }
        // Le journal de l'instance vient d'être écrit : la session morte est
        // clôturée à la date du journal, pas avec une durée nulle.
        let instance = paths.instance_dir(&profile_id).expect("instance");
        std::fs::create_dir_all(instance.join("logs")).expect("logs dir");
        std::fs::write(instance.join("logs").join("latest.log"), b"log\n").expect("log");

        let alive = start_session(&db, &profile_id, "26.4", "vanilla").expect("start alive");
        set_session_pid(&db, alive, std::process::id()).expect("alive pid");
        assert!(profile_has_running_session(&db, &profile_id).expect("running"));
        assert!(has_running_session(&db).expect("any running"));

        let running = reconcile_open_sessions(&db, &paths).expect("reconcile");
        assert_eq!(running.len(), 1);
        assert_eq!(running[0].session_id, alive);
        assert_eq!(running[0].profile_id, profile_id);
        assert_eq!(running[0].pid, std::process::id());

        let connection = db.connect().expect("connect");
        let (ended_at, duration): (Option<String>, i64) = connection
            .query_row(
                "SELECT ended_at, duration_seconds FROM play_sessions WHERE id = ?1",
                [dead],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("dead row");
        assert!(ended_at.is_some());
        assert!(duration >= 3_500, "duration {duration}");
        let alive_ended: Option<String> = connection
            .query_row(
                "SELECT ended_at FROM play_sessions WHERE id = ?1",
                [alive],
                |row| row.get(0),
            )
            .expect("alive row");
        assert!(alive_ended.is_none());
        let stats = player_stats(&db, &paths, &profile_id).expect("stats");
        assert_eq!(stats.total_sessions, 1);
        assert!(stats.total_seconds >= 3_500);

        // Une fois le processus vivant clôturé, plus rien ne bloque.
        finalize_session(&db, &paths, alive, true).expect("finalize alive");
        assert!(!profile_has_running_session(&db, &profile_id).expect("running after"));
        assert!(reconcile_open_sessions(&db, &paths).expect("reconcile after").is_empty());
    }

    #[test]
    fn reconcile_without_pid_activity_keeps_zero_duration() {
        let (_dir, db, paths, profile_id) = setup();
        let session = start_session(&db, &profile_id, "26.4", "vanilla").expect("start");
        let running = reconcile_open_sessions(&db, &paths).expect("reconcile");
        assert!(running.is_empty());
        let connection = db.connect().expect("connect");
        let (ended_at, duration): (Option<String>, i64) = connection
            .query_row(
                "SELECT ended_at, duration_seconds FROM play_sessions WHERE id = ?1",
                [session],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("row");
        assert!(ended_at.is_some());
        assert_eq!(duration, 0);
    }
}
