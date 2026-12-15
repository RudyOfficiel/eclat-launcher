//! Diagnostic matériel et recommandations de performance.
//!
//! Aucune valeur n'est inventée : chaque champ vient d'une mesure du système
//! ou reste explicitement indisponible (`None`).

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use sysinfo::{Disks, System};

/// RAM minimale allouable à Minecraft, en Mo.
const MIN_RAM_MB: u64 = 2048;
/// RAM maximale recommandée, en Mo. Au-delà, le ramasse-miettes perd en efficacité.
const MAX_RAM_MB: u64 = 8192;
/// Mémoire laissée au système d'exploitation et aux autres applications, en Mo.
const OS_RESERVE_MB: u64 = 4096;
/// Seuil sous lequel l'espace disque est signalé comme faible, en Mo.
const LOW_DISK_MB: u64 = 5120;

const SAFE_JVM_ARGS: &str = "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInfo {
    pub cpu_brand: String,
    pub cpu_physical_cores: Option<usize>,
    pub cpu_logical_cores: usize,
    pub total_ram_mb: u64,
    pub disk_total_mb: u64,
    pub disk_free_mb: u64,
    pub disk_mount: Option<String>,
    pub os_name: String,
    pub os_version: String,
    pub architecture: String,
    /// Renseigné seulement si une mesure fiable existe.
    pub gpu: Option<String>,
    pub gpu_note: String,
}

impl HardwareInfo {
    pub fn total_ram_gb(&self) -> f64 {
        self.total_ram_mb as f64 / 1024.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetId {
    Performance,
    Balanced,
    Quality,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: PresetId,
    pub label: String,
    pub ram_mb: u64,
    pub jvm_args: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    pub recommended_ram_mb: u64,
    pub jvm_args: String,
    pub preset: PresetId,
    /// Pourquoi cette valeur de RAM, en une phrase.
    pub ram_reason: String,
    pub jvm_reason: String,
    pub preset_reason: String,
    /// Points à surveiller. Tableau vide quand tout va bien.
    pub warnings: Vec<String>,
    pub presets: Vec<Preset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSnapshot {
    /// `None` quand la mesure n'est pas fiable (premier appel, plateforme non prise en charge).
    pub cpu_percent: Option<f32>,
    pub used_ram_mb: Option<u64>,
    pub total_ram_mb: Option<u64>,
    pub uptime_secs: Option<u64>,
    pub gpu: Option<String>,
    pub gpu_note: String,
}

/// Détecte le matériel réel de la machine.
///
/// `root` sert à choisir le disque qui contient les données du lanceur.
pub fn detect_hardware(root: &Path) -> HardwareInfo {
    let mut system = System::new_all();
    system.refresh_all();

    let cpu_brand = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .filter(|brand| !brand.is_empty())
        .unwrap_or_else(|| "Processeur inconnu".to_string());

    let disks = Disks::new_with_refreshed_list();
    let canonical_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let entries: Vec<(PathBuf, u64, u64)> = disks
        .list()
        .iter()
        .map(|disk| {
            (
                disk.mount_point().to_path_buf(),
                disk.total_space(),
                disk.available_space(),
            )
        })
        .collect();
    let disk = best_disk_index(&canonical_root, &entries).map(|index| &entries[index]);

    HardwareInfo {
        cpu_brand,
        cpu_physical_cores: System::physical_core_count(),
        cpu_logical_cores: system.cpus().len().max(1),
        total_ram_mb: system.total_memory() / 1024 / 1024,
        disk_total_mb: disk.map(|(_, total, _)| total / 1024 / 1024).unwrap_or(0),
        disk_free_mb: disk
            .map(|(_, _, free)| free / 1024 / 1024)
            .unwrap_or(0),
        disk_mount: disk.map(|(mount, _, _)| mount.to_string_lossy().to_string()),
        os_name: System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        os_version: System::os_version().unwrap_or_else(|| "Version inconnue".to_string()),
        architecture: std::env::consts::ARCH.to_string(),
        gpu: None,
        gpu_note: "La détection du GPU n'est pas disponible dans cette version : aucun pilote n'est interrogé. La valeur affichée n'est donc pas mesurée.".to_string(),
    }
}

/// Choisit le point de montage qui contient `root`, le plus spécifique d'abord.
fn best_disk_index(root: &Path, disks: &[(PathBuf, u64, u64)]) -> Option<usize> {
    let mut best: Option<(usize, usize)> = None;
    for (index, (mount, _, _)) in disks.iter().enumerate() {
        if mount.as_os_str().is_empty() || !root.starts_with(mount) {
            continue;
        }
        let length = mount.as_os_str().len();
        if best.map(|(_, best_len)| length > best_len).unwrap_or(true) {
            best = Some((index, length));
        }
    }
    best.map(|(index, _)| index)
}

/// Calcule la RAM de jeu recommandée, en Mo.
///
/// Règle : moitié de la RAM totale, sans dépasser 8 Go, et en laissant 4 Go au
/// système. Le résultat est arrondi à 512 Mo vers le bas, sans passer sous 2 Go.
pub fn recommended_ram_mb(total_ram_mb: u64) -> u64 {
    if total_ram_mb == 0 {
        return MIN_RAM_MB;
    }
    let half = total_ram_mb / 2;
    let after_reserve = total_ram_mb.saturating_sub(OS_RESERVE_MB);
    let target = half.min(after_reserve).min(MAX_RAM_MB);
    let rounded = (target / 512) * 512;
    rounded.max(MIN_RAM_MB.min(total_ram_mb)).min(MAX_RAM_MB)
}

fn preset_values(recommended: u64) -> Vec<Preset> {
    let reduced = ((recommended * 3 / 4) / 512 * 512).max(MIN_RAM_MB);
    vec![
        Preset {
            id: PresetId::Performance,
            label: "Performance".to_string(),
            ram_mb: recommended,
            jvm_args: SAFE_JVM_ARGS.to_string(),
            description:
                "Alloue toute la RAM recommandée et règle G1 pour limiter les pauses du ramasse-miettes."
                    .to_string(),
        },
        Preset {
            id: PresetId::Balanced,
            label: "Équilibré".to_string(),
            ram_mb: recommended,
            jvm_args: "-XX:+UseG1GC".to_string(),
            description:
                "Alloue la RAM recommandée avec le ramasse-miettes G1 sans réglage de pause."
                    .to_string(),
        },
        Preset {
            id: PresetId::Quality,
            label: "Qualité".to_string(),
            ram_mb: reduced,
            jvm_args: String::new(),
            description:
                "Garde plus de mémoire pour Windows et les autres applications. Aucun argument Java n'est ajouté."
                    .to_string(),
        },
    ]
}

/// Construit une recommandation complète à partir des mesures.
pub fn recommend(hardware: &HardwareInfo) -> Recommendation {
    recommend_for(
        hardware.total_ram_mb,
        hardware.cpu_logical_cores,
        hardware.disk_free_mb,
    )
}

pub fn recommend_for(
    total_ram_mb: u64,
    cpu_logical_cores: usize,
    disk_free_mb: u64,
) -> Recommendation {
    let recommended_ram_mb = recommended_ram_mb(total_ram_mb);
    let (preset, preset_reason) = if total_ram_mb >= 16384 && cpu_logical_cores >= 8 {
        (
            PresetId::Performance,
            "16 Go de RAM et 8 cœurs ou plus : le preset Performance peut allouer 8 Go sans gêner Windows."
                .to_string(),
        )
    } else if total_ram_mb >= 8192 {
        (
            PresetId::Balanced,
            "Entre 8 et 16 Go de RAM : le preset Équilibré laisse de la marge au système."
                .to_string(),
        )
    } else {
        (
            PresetId::Quality,
            "Moins de 8 Go de RAM : le preset Qualité garde plus de mémoire pour Windows."
                .to_string(),
        )
    };

    let mut warnings = Vec::new();
    if total_ram_mb > 0 && total_ram_mb < 8192 {
        warnings.push(format!(
            "RAM totale faible ({} Mo). Ferme les applications lourdes avant de jouer.",
            total_ram_mb
        ));
    }
    if total_ram_mb >= 8192 && recommended_ram_mb == MIN_RAM_MB {
        warnings.push(
            "La RAM recommandée est limitée à 2 Go pour laisser de la place au système."
                .to_string(),
        );
    }
    if disk_free_mb > 0 && disk_free_mb < LOW_DISK_MB {
        warnings.push(format!(
            "Espace disque faible ({} Mo libres). Une installation Minecraft peut demander plus de 1 Go.",
            disk_free_mb
        ));
    }
    if disk_free_mb == 0 {
        warnings.push(
            "Espace disque indisponible : la mesure n'a pas pu être faite pour ce disque."
                .to_string(),
        );
    }

    Recommendation {
        recommended_ram_mb,
        jvm_args: SAFE_JVM_ARGS.to_string(),
        preset,
        ram_reason: format!(
            "{} Mo détectés : {} Mo pour Minecraft, le reste pour Windows et les autres applications.",
            total_ram_mb, recommended_ram_mb
        ),
        jvm_reason:
            "G1 est le ramasse-miettes recommandé par Mojang pour les versions modernes. Ces arguments ne changent pas les réglages graphiques."
                .to_string(),
        preset_reason,
        warnings,
        presets: preset_values(recommended_ram_mb),
    }
}

/// Garde un état du système entre deux appels : le pourcentage CPU est calculé
/// sur l'intervalle écoulé depuis la mesure précédente.
static SYSTEM: OnceLock<Mutex<System>> = OnceLock::new();

/// Mesure l'utilisation réelle. Le premier appel peut renvoyer `None` pour le
/// CPU, car il n'existe pas encore d'intervalle de référence.
pub fn usage_snapshot() -> UsageSnapshot {
    let mutex = SYSTEM.get_or_init(|| Mutex::new(System::new()));
    let mut system = mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    system.refresh_cpu_usage();
    system.refresh_memory();

    let total_ram_mb = system.total_memory() / 1024 / 1024;
    let used_ram_mb = system.used_memory() / 1024 / 1024;
    let cpu = system.global_cpu_usage();
    let cpu_percent = if cpu.is_finite() && cpu >= 0.0 {
        Some(cpu.clamp(0.0, 100.0))
    } else {
        None
    };

    UsageSnapshot {
        cpu_percent,
        used_ram_mb: if total_ram_mb > 0 {
            Some(used_ram_mb)
        } else {
            None
        },
        total_ram_mb: if total_ram_mb > 0 {
            Some(total_ram_mb)
        } else {
            None
        },
        uptime_secs: Some(System::uptime()),
        gpu: None,
        gpu_note: "La charge du GPU n'est pas mesurée dans cette version.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ram_rule_follows_bounds() {
        assert_eq!(recommended_ram_mb(0), MIN_RAM_MB);
        assert_eq!(recommended_ram_mb(4096), 2048);
        assert_eq!(recommended_ram_mb(6144), 2048);
        assert_eq!(recommended_ram_mb(8192), 4096);
        assert_eq!(recommended_ram_mb(12288), 6144);
        assert_eq!(recommended_ram_mb(16384), 8192);
        assert_eq!(recommended_ram_mb(65536), 8192);
    }

    #[test]
    fn ram_rule_never_eats_the_system() {
        for total in [2048_u64, 3000, 4096, 6000, 8192, 12000, 16384, 32768] {
            let ram = recommended_ram_mb(total);
            assert!(ram >= MIN_RAM_MB.min(total), "total {total} ram {ram}");
            assert!(ram <= MAX_RAM_MB);
            if total > OS_RESERVE_MB {
                assert!(
                    ram <= (total - OS_RESERVE_MB).max(MIN_RAM_MB),
                    "total {total} laisse {ram} au jeu"
                );
            }
        }
    }

    #[test]
    fn presets_are_ordered_and_consistent() {
        let presets = preset_values(8192);
        assert_eq!(presets.len(), 3);
        assert_eq!(presets[0].id, PresetId::Performance);
        assert_eq!(presets[1].id, PresetId::Balanced);
        assert_eq!(presets[2].id, PresetId::Quality);
        assert!(presets[2].ram_mb <= presets[1].ram_mb);
        assert!(presets[2].ram_mb >= MIN_RAM_MB);
        assert!(presets[0].jvm_args.contains("UseG1GC"));
        assert!(presets[2].jvm_args.is_empty());
    }

    #[test]
    fn small_machine_gets_warnings() {
        let recommendation = recommend_for(4096, 2, 2000);
        assert_eq!(recommendation.recommended_ram_mb, 2048);
        assert_eq!(recommendation.preset, PresetId::Quality);
        assert!(recommendation.warnings.iter().any(|w| w.contains("RAM")));
        assert!(recommendation.warnings.iter().any(|w| w.contains("disque")));
    }

    #[test]
    fn large_machine_gets_performance_preset() {
        let recommendation = recommend_for(32768, 16, 500_000);
        assert_eq!(recommendation.recommended_ram_mb, 8192);
        assert_eq!(recommendation.preset, PresetId::Performance);
        assert!(recommendation.warnings.is_empty());
    }

    #[test]
    fn eight_gigabytes_is_balanced() {
        let recommendation = recommend_for(8192, 6, 100_000);
        assert_eq!(recommendation.preset, PresetId::Balanced);
        assert_eq!(recommendation.recommended_ram_mb, 4096);
    }

    #[test]
    fn disk_choice_prefers_the_most_specific_mount() {
        let disks = vec![
            (PathBuf::from("/"), 100, 10),
            (PathBuf::from("/home"), 50, 5),
            (PathBuf::from("/mnt"), 20, 2),
        ];
        assert_eq!(
            best_disk_index(Path::new("/home/user/data"), &disks),
            Some(1)
        );
        assert_eq!(best_disk_index(Path::new("/srv/data"), &disks), Some(0));
        assert_eq!(best_disk_index(Path::new("/mnt/usb"), &disks), Some(2));
        assert_eq!(best_disk_index(Path::new("/elsewhere"), &disks), Some(0));
        assert_eq!(best_disk_index(Path::new("/x"), &[]), None);
    }

    #[test]
    fn hardware_detection_returns_real_values() {
        let info = detect_hardware(&std::env::temp_dir());
        assert!(info.total_ram_mb > 0, "RAM totale non mesurée");
        assert!(info.cpu_logical_cores >= 1);
        assert!(!info.os_name.is_empty());
        assert!(info.gpu.is_none(), "le GPU ne doit pas être inventé");
    }

    #[test]
    fn usage_snapshot_stays_in_range() {
        let snapshot = usage_snapshot();
        if let Some(cpu) = snapshot.cpu_percent {
            assert!((0.0..=100.0).contains(&cpu));
        }
        if let (Some(used), Some(total)) = (snapshot.used_ram_mb, snapshot.total_ram_mb) {
            assert!(used <= total);
        }
        assert!(snapshot.uptime_secs.is_some());
    }
}
