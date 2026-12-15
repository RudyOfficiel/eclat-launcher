import { invoke } from "@tauri-apps/api/core";
import { isTauri } from "./ipc";

export type PresetId = "performance" | "balanced" | "quality";

export interface HardwareInfo {
  cpuBrand: string;
  cpuPhysicalCores: number | null;
  cpuLogicalCores: number;
  totalRamMb: number;
  diskTotalMb: number;
  diskFreeMb: number;
  diskMount: string | null;
  osName: string;
  osVersion: string;
  architecture: string;
  gpu: string | null;
  gpuNote: string;
}

export interface Preset {
  id: PresetId;
  label: string;
  ramMb: number;
  jvmArgs: string;
  description: string;
}

export interface Recommendation {
  recommendedRamMb: number;
  jvmArgs: string;
  preset: PresetId;
  ramReason: string;
  jvmReason: string;
  presetReason: string;
  warnings: string[];
  presets: Preset[];
}

export interface HardwareReport {
  hardware: HardwareInfo;
  /** `null` quand l'aperçu navigateur ne peut pas obtenir la RAM totale. */
  recommendation: Recommendation | null;
}

export interface UsageSnapshot {
  cpuPercent: number | null;
  usedRamMb: number | null;
  totalRamMb: number | null;
  uptimeSecs: number | null;
  gpu: string | null;
  gpuNote: string;
}

const MIN_RAM_MB = 2048;
const MAX_RAM_MB = 8192;
const OS_RESERVE_MB = 4096;
const LOW_DISK_MB = 5120;
const SAFE_JVM_ARGS =
  "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200";

function recommendedRamMb(totalRamMb: number): number {
  if (totalRamMb <= 0) return MIN_RAM_MB;
  const target = Math.min(
    Math.floor(totalRamMb / 2),
    Math.max(0, totalRamMb - OS_RESERVE_MB),
    MAX_RAM_MB,
  );
  const rounded = Math.floor(target / 512) * 512;
  return Math.min(
    Math.max(rounded, Math.min(MIN_RAM_MB, totalRamMb)),
    MAX_RAM_MB,
  );
}

/** Même règle que le moteur Rust : RAM, argument Java, justification. */
function buildRecommendation(hardware: HardwareInfo): Recommendation {
  const recommended = recommendedRamMb(hardware.totalRamMb);
  const reduced = Math.max(Math.floor((recommended * 3) / 4 / 512) * 512, MIN_RAM_MB);
  const preset: PresetId =
    hardware.totalRamMb >= 16384 && hardware.cpuLogicalCores >= 8
      ? "performance"
      : hardware.totalRamMb >= 8192
        ? "balanced"
        : "quality";
  const presetReason =
    preset === "performance"
      ? "16 Go de RAM et 8 cœurs ou plus : le preset Performance peut allouer 8 Go sans gêner Windows."
      : preset === "balanced"
        ? "Entre 8 et 16 Go de RAM : le preset Équilibré laisse de la marge au système."
        : "Moins de 8 Go de RAM : le preset Qualité garde plus de mémoire pour Windows.";
  const warnings: string[] = [];
  if (hardware.totalRamMb > 0 && hardware.totalRamMb < 8192) {
    warnings.push(
      `RAM totale faible (${hardware.totalRamMb} Mo). Ferme les applications lourdes avant de jouer.`,
    );
  }
  if (hardware.diskFreeMb > 0 && hardware.diskFreeMb < LOW_DISK_MB) {
    warnings.push(
      `Espace disque faible (${hardware.diskFreeMb} Mo libres). Une installation Minecraft peut demander plus de 1 Go.`,
    );
  }
  return {
    recommendedRamMb: recommended,
    jvmArgs: SAFE_JVM_ARGS,
    preset,
    ramReason: `${hardware.totalRamMb} Mo détectés : ${recommended} Mo pour Minecraft, le reste pour Windows et les autres applications.`,
    jvmReason:
      "G1 est le ramasse-miettes recommandé par Mojang pour les versions modernes. Ces arguments ne changent pas les réglages graphiques.",
    presetReason,
    warnings,
    presets: [
      {
        id: "performance",
        label: "Performance",
        ramMb: recommended,
        jvmArgs: SAFE_JVM_ARGS,
        description:
          "Alloue toute la RAM recommandée et règle G1 pour limiter les pauses du ramasse-miettes.",
      },
      {
        id: "balanced",
        label: "Équilibré",
        ramMb: recommended,
        jvmArgs: "-XX:+UseG1GC",
        description:
          "Alloue la RAM recommandée avec le ramasse-miettes G1 sans réglage de pause.",
      },
      {
        id: "quality",
        label: "Qualité",
        ramMb: reduced,
        jvmArgs: "",
        description:
          "Garde plus de mémoire pour Windows et les autres applications. Aucun argument Java n'est ajouté.",
      },
    ],
  };
}

function browserHardware(): HardwareInfo {
  const memory = (navigator as Navigator & { deviceMemory?: number }).deviceMemory;
  const cores = navigator.hardwareConcurrency ?? 0;
  const platform = /Windows/i.test(navigator.userAgent)
    ? "Windows (aperçu navigateur)"
    : "Aperçu navigateur";
  return {
    cpuBrand: "Processeur non exposé par le navigateur",
    cpuPhysicalCores: null,
    cpuLogicalCores: cores,
    totalRamMb: memory ? memory * 1024 : 0,
    diskTotalMb: 0,
    diskFreeMb: 0,
    diskMount: null,
    osName: platform,
    osVersion: navigator.userAgent,
    architecture: "inconnue",
    gpu: null,
    gpuNote:
      "La détection du GPU n'est pas disponible dans l'aperçu navigateur. Aucune valeur n'est affichée.",
  };
}

export const systemIpc = {
  async getHardware(): Promise<HardwareReport> {
    if (!isTauri) {
      const hardware = browserHardware();
      return {
        hardware,
        recommendation:
          hardware.totalRamMb > 0 && hardware.cpuLogicalCores > 0
            ? buildRecommendation(hardware)
            : null,
      };
    }
    return invoke<HardwareReport>("get_hardware");
  },

  async getUsage(): Promise<UsageSnapshot> {
    if (!isTauri) {
      const memory = (navigator as Navigator & { deviceMemory?: number }).deviceMemory;
      return {
        cpuPercent: null,
        usedRamMb: null,
        totalRamMb: memory ? memory * 1024 : null,
        uptimeSecs: null,
        gpu: null,
        gpuNote: "La charge du GPU et l'utilisation réelle ne sont pas disponibles dans l'aperçu navigateur.",
      };
    }
    return invoke<UsageSnapshot>("get_usage");
  },
};
