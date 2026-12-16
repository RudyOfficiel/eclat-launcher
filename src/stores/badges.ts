import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";
import { isTauri } from "../lib/ipc";
import { sounds } from "../lib/sound";
import type { BadgeState, BadgeUnlockedEvent } from "../types";
import { useAppStore } from "./app";

interface BadgesStore {
  queue: BadgeState[];
  current: BadgeState | null;
  revision: number;
  listening: boolean;
  ensureListeners: () => Promise<void>;
  enqueue: (badges: BadgeState[]) => void;
  dismiss: () => void;
  clear: () => void;
}

let listenersPromise: Promise<void> | null = null;

function playUnlock(badge: BadgeState): void {
  sounds.badge(badge.tier);
}

export const useBadgesStore = create<BadgesStore>((set, get) => ({
  queue: [],
  current: null,
  revision: 0,
  listening: false,

  ensureListeners: async () => {
    if (!isTauri || get().listening) return;
    if (listenersPromise) return listenersPromise;
    listenersPromise = (async () => {
      set({ listening: true });
      try {
        await listen<BadgeUnlockedEvent>("badge://unlocked", (event) => {
          if (!useAppStore.getState().settings.badgesEnabled) return;
          get().enqueue(event.payload.badges);
        });
      } catch {
        set({ listening: false });
      } finally {
        listenersPromise = null;
      }
    })();
    return listenersPromise;
  },

  enqueue: (badges) => {
    if (badges.length === 0) return;
    if (!useAppStore.getState().settings.badgesEnabled) return;
    set((state) => {
      const known = new Set<string>();
      if (state.current) known.add(state.current.id);
      for (const badge of state.queue) known.add(badge.id);
      const fresh = badges.filter((badge) => !known.has(badge.id));
      if (fresh.length === 0) return state;
      if (state.current) {
        return {
          queue: [...state.queue, ...fresh],
          revision: state.revision + 1,
        };
      }
      const [first, ...rest] = fresh;
      playUnlock(first);
      return {
        current: first,
        queue: rest,
        revision: state.revision + 1,
      };
    });
  },

  dismiss: () => {
    set((state) => {
      const [next, ...rest] = state.queue;
      if (next) playUnlock(next);
      return { current: next ?? null, queue: rest };
    });
  },

  clear: () => set({ current: null, queue: [] }),
}));
