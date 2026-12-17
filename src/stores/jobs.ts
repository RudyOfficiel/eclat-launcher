import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";
import { t } from "../lib/i18n";
import { errorMessage, ipc, isTauri } from "../lib/ipc";
import type {
  FinishedJob,
  JobFinished,
  JobProgress,
  LaunchLog,
} from "../types";
import { useAppStore } from "./app";
import { useToastStore } from "./toasts";

const MAX_LOG_LINES = 5000;
const MAX_LOG_LINE_LENGTH = 4000;

/**
 * Identifiants des tâches déjà terminées pendant cette session. Un job peut
 * finir avant que l'appel IPC ne rende son identifiant : dans ce cas on refuse
 * d'ajouter la tâche à l'écran pour ne pas la laisser bloquée pour toujours.
 */
const completedJobIds = new Set<string>();
const MAX_COMPLETED_JOB_IDS = 500;
let listenersPromise: Promise<void> | null = null;

interface JobsStore {
  jobs: Record<string, JobProgress>;
  finished: FinishedJob[];
  logs: string[];
  listening: boolean;
  error: string | null;
  ensureListeners: () => Promise<void>;
  startInstall: (
    profileId: string,
    versionId: string,
    installerVersion?: boolean,
  ) => Promise<string>;
  startLaunch: (profileId: string) => Promise<string>;
  cancel: (jobId: string) => Promise<void>;
  clearFinished: () => void;
  clearLogs: () => void;
  clearError: () => void;
}

export const useJobsStore = create<JobsStore>((set, get) => ({
  jobs: {},
  finished: [],
  logs: [],
  listening: false,
  error: null,

  ensureListeners: async () => {
    if (!isTauri || get().listening) return;
    if (listenersPromise) return listenersPromise;
    listenersPromise = (async () => {
      set({ listening: true, error: null });
      const unlisteners: Array<() => void> = [];
      try {
        const unlistenProgress = await listen<JobProgress>(
          "job://progress",
          (event) => {
            const progress = event.payload;
            set((state) => {
              if (completedJobIds.has(progress.jobId)) return state;
              return {
                jobs: { ...state.jobs, [progress.jobId]: progress },
              };
            });
          },
        );
        unlisteners.push(unlistenProgress);

        const unlistenFinished = await listen<JobFinished>(
          "job://finished",
          (event) => {
            const finished = event.payload;
            completedJobIds.add(finished.jobId);
            if (completedJobIds.size > MAX_COMPLETED_JOB_IDS) {
              const oldest = completedJobIds.values().next().value;
              if (oldest !== undefined) completedJobIds.delete(oldest);
            }
            set((state) => {
              const jobs = { ...state.jobs };
              delete jobs[finished.jobId];
              return {
                jobs,
                // Le tampon « en direct » ne doit pas rester affiché après la
                // fin du jeu : Journaux retombe alors sur latest.log.
                logs: finished.kind === "launch" ? [] : state.logs,
                finished: [
                  { ...finished, at: new Date().toISOString() },
                  ...state.finished,
                ].slice(0, 20),
              };
            });
            useToastStore.getState().push({
              tone: finished.ok ? "success" : "error",
              title: t(finished.kind === "install" ? "Installation" : "Lancement"),
              message: t(finished.message),
            });
            void useAppStore
              .getState()
              .refreshInstalledVersions()
              .catch(() => undefined);
            void useAppStore
              .getState()
              .refreshProfiles()
              .catch(() => undefined);
          },
        );
        unlisteners.push(unlistenFinished);

        const unlistenLog = await listen<LaunchLog>("launch://log", (event) => {
          const payload = event.payload;
          if (completedJobIds.has(payload.jobId)) return;
          const line = payload.line.slice(0, MAX_LOG_LINE_LENGTH);
          set((state) => ({
            logs: [...state.logs, line].slice(-MAX_LOG_LINES),
          }));
        });
        unlisteners.push(unlistenLog);
      } catch (error) {
        // Si un des écouteurs a échoué, on retire ceux déjà posés pour qu'une
        // nouvelle tentative n'ajoute pas de doublons.
        for (const unlisten of unlisteners) {
          try {
            unlisten();
          } catch {
            // Rien à faire : l'écouteur n'est déjà plus actif.
          }
        }
        set({ listening: false, error: errorMessage(error) });
      } finally {
        listenersPromise = null;
      }
    })();
    return listenersPromise;
  },

  startInstall: async (profileId, versionId, installerVersion = false) => {
    set({ error: null });
    try {
      await get().ensureListeners();
      const jobId = await ipc.startInstall(
        profileId,
        versionId,
        installerVersion,
      );
      set((state) => {
        if (state.jobs[jobId] || completedJobIds.has(jobId)) return state;
        return {
          jobs: {
            ...state.jobs,
            [jobId]: {
              jobId,
              kind: "install",
              stage: "preparing",
              message: t("Démarrage de l'installation"),
              current: 0,
              total: 0,
              bytesDownloaded: 0,
              bytesTotal: 0,
              percent: 0,
            },
          },
        };
      });
      return jobId;
    } catch (error) {
      const message = errorMessage(error);
      set({ error: message });
      useToastStore.getState().push({
        tone: "error",
        title: t("Installation impossible"),
        message,
      });
      throw error;
    }
  },

  startLaunch: async (profileId) => {
    set({ error: null, logs: [] });
    try {
      await get().ensureListeners();
      const jobId = await ipc.startLaunch(profileId);
      set((state) => {
        if (state.jobs[jobId] || completedJobIds.has(jobId)) return state;
        return {
          jobs: {
            ...state.jobs,
            [jobId]: {
              jobId,
              kind: "launch",
              stage: "preparing",
              message: t("Préparation du lancement"),
              current: 0,
              total: 0,
              bytesDownloaded: 0,
              bytesTotal: 0,
              percent: 0,
            },
          },
        };
      });
      return jobId;
    } catch (error) {
      const message = errorMessage(error);
      set({ error: message });
      useToastStore.getState().push({
        tone: "error",
        title: t("Lancement impossible"),
        message,
      });
      throw error;
    }
  },

  cancel: async (jobId) => {
    try {
      const cancelled = await ipc.cancelJob(jobId);
      if (!cancelled) return;
      set((state) => {
        const job = state.jobs[jobId];
        if (!job) return state;
        return {
          jobs: {
            ...state.jobs,
            [jobId]: { ...job, message: t("Annulation en cours…") },
          },
        };
      });
    } catch (error) {
      const message = errorMessage(error);
      set({ error: message });
      useToastStore.getState().push({
        tone: "error",
        title: t("Annulation impossible"),
        message,
      });
    }
  },

  clearFinished: () => set({ finished: [] }),
  clearLogs: () => set({ logs: [] }),
  clearError: () => set({ error: null }),
}));
