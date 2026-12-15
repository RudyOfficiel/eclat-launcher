import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";
import { errorMessage, ipc, isTauri } from "../lib/ipc";
import type {
  FinishedJob,
  JobFinished,
  JobProgress,
  LaunchLog,
} from "../types";
import { useAppStore } from "./app";
import { useToastStore } from "./toasts";

interface JobsStore {
  jobs: Record<string, JobProgress>;
  finished: FinishedJob[];
  logs: string[];
  listening: boolean;
  error: string | null;
  ensureListeners: () => Promise<void>;
  startInstall: (profileId: string, versionId: string) => Promise<void>;
  startLaunch: (profileId: string) => Promise<void>;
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
    set({ listening: true });
    try {
      await listen<JobProgress>("job://progress", (event) => {
        const progress = event.payload;
        set((state) => ({
          jobs: { ...state.jobs, [progress.jobId]: progress },
        }));
      });
      await listen<JobFinished>("job://finished", (event) => {
        const finished = event.payload;
        set((state) => {
          const jobs = { ...state.jobs };
          delete jobs[finished.jobId];
          return {
            jobs,
            finished: [
              { ...finished, at: new Date().toISOString() },
              ...state.finished,
            ].slice(0, 20),
          };
        });
        useToastStore.getState().push({
          tone: finished.ok ? "success" : "error",
          title: finished.kind === "install" ? "Installation" : "Lancement",
          message: finished.message,
        });
        void useAppStore.getState().refreshInstalledVersions();
        void useAppStore.getState().refreshProfiles();
      });
      await listen<LaunchLog>("launch://log", (event) => {
        set((state) => ({
          logs: [...state.logs, event.payload.line].slice(-2000),
        }));
      });
    } catch (error) {
      set({ listening: false, error: errorMessage(error) });
    }
  },

  startInstall: async (profileId, versionId) => {
    set({ error: null });
    try {
      const jobId = await ipc.startInstall(profileId, versionId);
      set((state) => {
        if (state.jobs[jobId]) return state;
        return {
          jobs: {
            ...state.jobs,
            [jobId]: {
              jobId,
              kind: "install",
              stage: "preparing",
              message: "Démarrage de l'installation",
              current: 0,
              total: 0,
              bytesDownloaded: 0,
              bytesTotal: 0,
              percent: 0,
            },
          },
        };
      });
    } catch (error) {
      const message = errorMessage(error);
      set({ error: message });
      useToastStore.getState().push({
        tone: "error",
        title: "Installation impossible",
        message,
      });
      throw error;
    }
  },

  startLaunch: async (profileId) => {
    set({ error: null, logs: [] });
    try {
      const jobId = await ipc.startLaunch(profileId);
      set((state) => {
        if (state.jobs[jobId]) return state;
        return {
          jobs: {
            ...state.jobs,
            [jobId]: {
              jobId,
              kind: "launch",
              stage: "preparing",
              message: "Préparation du lancement",
              current: 0,
              total: 0,
              bytesDownloaded: 0,
              bytesTotal: 0,
              percent: 0,
            },
          },
        };
      });
    } catch (error) {
      const message = errorMessage(error);
      set({ error: message });
      useToastStore.getState().push({
        tone: "error",
        title: "Lancement impossible",
        message,
      });
      throw error;
    }
  },

  cancel: async (jobId) => {
    const cancelled = await ipc.cancelJob(jobId);
    if (!cancelled) return;
    set((state) => {
      const job = state.jobs[jobId];
      if (!job) return state;
      return {
        jobs: {
          ...state.jobs,
          [jobId]: { ...job, message: "Annulation en cours…" },
        },
      };
    });
  },

  clearFinished: () => set({ finished: [] }),
  clearLogs: () => set({ logs: [] }),
  clearError: () => set({ error: null }),
}));
