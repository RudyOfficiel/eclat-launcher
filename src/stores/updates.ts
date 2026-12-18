import { create } from "zustand";
import { t } from "../lib/i18n";
import { errorMessage, isTauri } from "../lib/ipc";
import {
  checkLauncherUpdate,
  installLauncherUpdate,
  openReleasesPage,
  subscribeUpdateEvents,
} from "../lib/updates";
import type { UpdateInfo, UpdateProgress } from "../types";
import { useAppStore } from "./app";
import { useJobsStore } from "./jobs";
import { useToastStore } from "./toasts";

const LAST_CHECK_KEY = "eclat.update.lastCheck.v1";
const CHECK_INTERVAL_MS = 6 * 60 * 60 * 1000;
// Un échec réseau est retenté au bout d'une heure au lieu d'attendre le cycle.
const CHECK_RETRY_MS = 60 * 60 * 1000;
const MOCK_DELAY_MS = 900;
const REAL_DELAY_MS = 3500;

export type UpdateInstallPhase =
  | "idle"
  | "downloading"
  | "verifying"
  | "installing"
  | "ready"
  | "error";

let autoTimer: number | null = null;
let listenersPromise: Promise<void> | null = null;

function isBusyPhase(phase: UpdateInstallPhase): boolean {
  return (
    phase === "downloading" || phase === "verifying" || phase === "installing"
  );
}

function readLastCheck(): string | null {
  if (!isTauri || typeof window === "undefined") return null;
  try {
    return window.localStorage.getItem(LAST_CHECK_KEY);
  } catch {
    return null;
  }
}

function rememberLastCheck(iso: string): void {
  if (!isTauri || typeof window === "undefined") return;
  try {
    window.localStorage.setItem(LAST_CHECK_KEY, iso);
  } catch {
    // Le stockage local indisponible ne bloque pas la vérification.
  }
}

const EMPTY_PROGRESS: UpdateProgress = {
  downloaded: 0,
  total: 0,
  percent: 0,
};

interface UpdatesStore {
  checking: boolean;
  info: UpdateInfo | null;
  lastCheckedAt: string | null;
  lastError: string | null;
  dismissed: boolean;
  dialogOpen: boolean;
  installPhase: UpdateInstallPhase;
  progress: UpdateProgress;
  installError: string | null;
  listening: boolean;
  ensureListeners: () => Promise<void>;
  autoCheck: () => Promise<void>;
  check: (manual?: boolean) => Promise<void>;
  openDialog: () => void;
  setDialogOpen: (open: boolean) => void;
  dismiss: () => void;
  install: () => Promise<void>;
  openReleases: () => Promise<void>;
  finishPreviewRestart: () => void;
}

export const useUpdatesStore = create<UpdatesStore>((set, get) => {
  function clearAutoTimer(): void {
    if (autoTimer !== null) {
      window.clearTimeout(autoTimer);
      autoTimer = null;
    }
  }

  // Une seule vérification silencieuse est programmée à la fois. Une mise à
  // jour trouvée ou l'option désactivée arrête la boucle.
  function scheduleAutoCheck(delayMs: number): void {
    clearAutoTimer();
    const state = get();
    if (!useAppStore.getState().settings.checkUpdates) return;
    if (state.checking || state.info || isBusyPhase(state.installPhase)) return;
    autoTimer = window.setTimeout(() => {
      autoTimer = null;
      void get().check(false);
    }, delayMs);
  }

  function scheduleNextAutoCheck(): void {
    clearAutoTimer();
    const state = get();
    if (!useAppStore.getState().settings.checkUpdates) return;
    if (state.checking || state.info || isBusyPhase(state.installPhase)) return;
    scheduleAutoCheck(state.lastError ? CHECK_RETRY_MS : CHECK_INTERVAL_MS);
  }

  return {
  checking: false,
  info: null,
  lastCheckedAt: readLastCheck(),
  lastError: null,
  dismissed: false,
  dialogOpen: false,
  installPhase: "idle",
  progress: EMPTY_PROGRESS,
  installError: null,
  listening: false,

  ensureListeners: async () => {
    if (get().listening) return;
    if (listenersPromise) return listenersPromise;
    listenersPromise = (async () => {
      set({ listening: true, lastError: null });
      try {
        await subscribeUpdateEvents((event) => {
          if (event.type === "progress") {
            set((state) =>
              isBusyPhase(state.installPhase)
                ? { progress: event.progress }
                : state,
            );
            return;
          }
          if (event.type === "verifying") {
            set((state) => ({
              installPhase: "verifying",
              progress: {
                downloaded: state.progress.total || state.progress.downloaded,
                total: state.progress.total,
                percent: 100,
              },
            }));
            return;
          }
          set((state) => ({
            installPhase: "installing",
            progress: {
              downloaded: state.progress.total || state.progress.downloaded,
              total: state.progress.total,
              percent: 100,
            },
          }));
        });
      } catch (error) {
        // subscribeUpdateEvents retire déjà les écouteurs partiels en cas
        // d'échec : une nouvelle tentative repart proprement.
        set({ listening: false, lastError: errorMessage(error) });
      } finally {
        listenersPromise = null;
      }
    })();
    return listenersPromise;
  },

  autoCheck: async () => {
    clearAutoTimer();
    if (!useAppStore.getState().settings.checkUpdates) return;
    const state = get();
    if (state.checking || state.info || isBusyPhase(state.installPhase)) {
      return;
    }
    let delay = isTauri ? REAL_DELAY_MS : MOCK_DELAY_MS;
    if (isTauri && state.lastCheckedAt) {
      const last = new Date(state.lastCheckedAt).getTime();
      if (Number.isFinite(last)) {
        const elapsed = Date.now() - last;
        if (elapsed >= 0 && elapsed < CHECK_INTERVAL_MS) {
          // Vérification récente : on attend le temps restant avant 6 h.
          delay = Math.max(REAL_DELAY_MS, CHECK_INTERVAL_MS - elapsed);
        }
      }
    }
    scheduleAutoCheck(delay);
  },

  check: async (manual = false) => {
    const state = get();
    if (state.checking || isBusyPhase(state.installPhase)) {
      return;
    }
    set({ checking: true, lastError: null });
    try {
      const info = await checkLauncherUpdate();
      const now = new Date().toISOString();
      rememberLastCheck(now);
      set((previous) => ({
        checking: false,
        info,
        lastCheckedAt: now,
        lastError: null,
        dismissed: info
          ? previous.info?.version === info.version
            ? previous.dismissed
            : false
          : false,
        installPhase:
          info && previous.installPhase === "ready" ? "idle" : previous.installPhase,
      }));
      if (manual) {
        if (info) {
          useToastStore.getState().push({
            tone: "info",
            title: t("Mise à jour disponible"),
            message: t("Éclat Launcher {version} est prêt à être installé.", {
              version: info.version,
            }),
          });
        } else {
          useToastStore.getState().push({
            tone: "success",
            title: t("Éclat Launcher est à jour"),
            message: t("Tu utilises déjà la dernière version publiée."),
          });
        }
      }
    } catch (error) {
      const message = errorMessage(error);
      set({ checking: false, lastError: message });
      if (manual) {
        useToastStore.getState().push({
          tone: "error",
          title: t("Vérification impossible"),
          message,
        });
      }
    }
    // Programme le prochain contrôle : 6 h après une vérification réussie,
    // 1 h après un échec, et rien tant qu'une mise à jour est proposée.
    scheduleNextAutoCheck();
  },

  openDialog: () => {
    set((state) => ({
      dialogOpen: true,
      installError: state.installPhase === "error" ? null : state.installError,
      installPhase: state.installPhase === "error" ? "idle" : state.installPhase,
    }));
  },

  setDialogOpen: (open) => {
    const state = get();
    if (!open && isBusyPhase(state.installPhase)) {
      return;
    }
    set({ dialogOpen: open });
  },

  dismiss: () => set({ dismissed: true }),

  install: async () => {
    const state = get();
    if (!state.info || isBusyPhase(state.installPhase)) {
      return;
    }
    if (Object.keys(useJobsStore.getState().jobs).length > 0) {
      set({
        installPhase: "error",
        installError: t(
          "Attends la fin de l'installation ou de la partie en cours avant d'installer la mise à jour.",
        ),
      });
      return;
    }
    await get().ensureListeners();
    if (!get().listening) {
      set({
        installPhase: "error",
        installError:
          get().lastError ??
          t("Le suivi de la mise à jour n'a pas pu être préparé. Réessaie."),
        dialogOpen: true,
      });
      return;
    }
    set({
      installPhase: "downloading",
      installError: null,
      dialogOpen: true,
      progress: EMPTY_PROGRESS,
    });
    try {
      await installLauncherUpdate();
      if (!isTauri) {
        set((previous) => ({
          installPhase: "ready",
          progress: {
            ...previous.progress,
            downloaded: previous.progress.total || previous.progress.downloaded,
            percent: 100,
          },
        }));
      }
    } catch (error) {
      set({ installPhase: "error", installError: errorMessage(error) });
    }
  },

  openReleases: async () => {
    try {
      await openReleasesPage();
    } catch (error) {
      // Un échec d'ouverture du navigateur ne doit pas effacer l'erreur de
      // mise à jour en cours ni faire croire que l'installation a échoué.
      useToastStore.getState().push({
        tone: "error",
        title: t("Ouverture du navigateur impossible"),
        message: errorMessage(error),
      });
    }
  },

  finishPreviewRestart: () => {
    const now = new Date().toISOString();
    set({
      info: null,
      lastCheckedAt: now,
      lastError: null,
      dismissed: false,
      dialogOpen: false,
      installPhase: "idle",
      progress: EMPTY_PROGRESS,
      installError: null,
    });
    useToastStore.getState().push({
      tone: "info",
      title: t("Aperçu navigateur"),
      message: t(
        "Redémarrage simulé : dans l'application Windows, le launcher redémarre tout seul.",
      ),
    });
  },
  };
});
