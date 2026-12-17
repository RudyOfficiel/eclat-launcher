import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { UpdateInfo, UpdateProgress } from "../types";
import { locale, t } from "./i18n";
import { isTauri } from "./ipc";

export const RELEASES_URL =
  "https://github.com/RudyOfficiel/eclat-launcher/releases/latest";

/** Version fictive de l'aperçu navigateur : montre l'interface sans mentir. */
function mockUpdateInfo(): UpdateInfo {
  return {
    currentVersion: "0.9.2",
    version: "0.9.2",
    notes: [
      t("Aperçu navigateur : simulation d'une mise à jour disponible"),
      t("Téléchargement animé et installation en un clic depuis le launcher"),
      t("Vérification automatique au démarrage, au plus une fois par 24 h"),
      t("Message clair et lien de secours vers GitHub si la mise à jour échoue"),
    ].join("\n"),
  };
}

const MOCK_SIZE_BYTES = 6_140_672;
const MOCK_DURATION_MS = 4600;

export type UpdateEvent =
  | { type: "progress"; progress: UpdateProgress }
  | { type: "verifying" }
  | { type: "installing" };

const mockListeners = new Set<(event: UpdateEvent) => void>();

function emitMock(event: UpdateEvent): void {
  mockListeners.forEach((listener) => listener(event));
}

/** Écoute la progression réelle (application Windows) ou simulée (aperçu). */
export async function subscribeUpdateEvents(
  listener: (event: UpdateEvent) => void,
): Promise<() => void> {
  if (!isTauri) {
    mockListeners.add(listener);
    return () => {
      mockListeners.delete(listener);
    };
  }
  const unlisteners: Array<() => void> = [];
  try {
    const unlistenProgress = await listen<UpdateProgress>(
      "update://progress",
      (event) => listener({ type: "progress", progress: event.payload }),
    );
    unlisteners.push(unlistenProgress);
    // Le backend émet « verifying » dès la fin du téléchargement, avant de
    // contrôler la signature, puis « installing » pour l'installation.
    const unlistenVerifying = await listen("update://verifying", () =>
      listener({ type: "verifying" }),
    );
    unlisteners.push(unlistenVerifying);
    const unlistenInstalling = await listen("update://installing", () =>
      listener({ type: "installing" }),
    );
    unlisteners.push(unlistenInstalling);
  } catch (error) {
    for (const unlisten of unlisteners) {
      try {
        unlisten();
      } catch {
        // Écouteur déjà retiré.
      }
    }
    throw error;
  }
  return () => {
    for (const unlisten of unlisteners) {
      try {
        unlisten();
      } catch {
        // Écouteur déjà retiré.
      }
    }
  };
}

/** Demande à GitHub si une version plus récente est publiée. */
export async function checkLauncherUpdate(): Promise<UpdateInfo | null> {
  if (!isTauri) {
    await new Promise((resolve) => window.setTimeout(resolve, 650));
    return mockUpdateInfo();
  }
  return invoke<UpdateInfo | null>("check_update");
}

/**
 * Télécharge, vérifie et installe la mise à jour.
 * Sous Windows, le processus se ferme à la fin et l'installateur redémarre
 * Éclat Launcher ; le résultat n'arrive donc pas toujours jusqu'ici.
 */
export async function installLauncherUpdate(): Promise<void> {
  if (!isTauri) {
    await new Promise<void>((resolve) => {
      const startedAt = performance.now();
      const timer = window.setInterval(() => {
        const ratio = Math.min(
          1,
          (performance.now() - startedAt) / MOCK_DURATION_MS,
        );
        const eased = 1 - Math.pow(1 - ratio, 2.2);
        const downloaded = Math.min(
          MOCK_SIZE_BYTES,
          Math.round(MOCK_SIZE_BYTES * eased),
        );
        emitMock({
          type: "progress",
          progress: {
            downloaded,
            total: MOCK_SIZE_BYTES,
            percent: Math.min(100, Math.round(ratio * 1000) / 10),
          },
        });
        if (ratio >= 1) {
          window.clearInterval(timer);
          emitMock({ type: "verifying" });
          window.setTimeout(() => {
            emitMock({ type: "installing" });
            window.setTimeout(resolve, 1400);
          }, 600);
        }
      }, 55);
    });
    return;
  }
  await invoke("install_update");
}

/** Ouvre la page GitHub des versions, utilisée comme solution de secours. */
export async function openReleasesPage(): Promise<void> {
  if (!isTauri) {
    window.open(RELEASES_URL, "_blank", "noopener,noreferrer");
    return;
  }
  await invoke("open_releases_page");
}

export function updateNotesLines(notes: string): string[] {
  return notes
    .split(/\r?\n/)
    .map((line) => line.trim())
    .map((line) => line.replace(/^[-*•]\s+/, "").replace(/^#+\s*/, ""))
    .filter(Boolean);
}

export function formatDownloadSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return `0 ${t("Mo")}`;
  const mo = bytes / (1024 * 1024);
  const formatted = new Intl.NumberFormat(locale(), {
    maximumFractionDigits: mo >= 10 ? 0 : 1,
  }).format(mo);
  return `${formatted} ${t("Mo")}`;
}

export function formatCheckDate(iso: string | null): string | null {
  if (!iso) return null;
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return null;
  return new Intl.DateTimeFormat(locale(), {
    day: "numeric",
    month: "long",
    hour: "2-digit",
    minute: "2-digit",
  }).format(date);
}
