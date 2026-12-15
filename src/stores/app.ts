import { create } from "zustand";
import { applyTheme } from "../hooks/useTheme";
import { errorMessage, ipc } from "../lib/ipc";
import { DEFAULT_SETTINGS } from "../lib/defaults";
import type {
  DeleteProfileReport,
  InstalledVersion,
  NewProfile,
  Profile,
  Settings,
} from "../types";

interface AppStore {
  ready: boolean;
  bootError: string | null;
  saveError: string | null;
  saving: boolean;
  settings: Settings;
  profiles: Profile[];
  activeProfile: Profile | null;
  installedVersions: InstalledVersion[];
  bootstrap: () => Promise<void>;
  refreshProfiles: () => Promise<void>;
  refreshInstalledVersions: () => Promise<void>;
  updateSettings: (patch: Partial<Settings>) => Promise<void>;
  setActiveProfile: (id: string) => Promise<void>;
  createProfile: (input: NewProfile) => Promise<Profile>;
  updateProfile: (id: string, input: NewProfile) => Promise<Profile>;
  deleteProfile: (id: string) => Promise<DeleteProfileReport>;
  duplicateProfile: (id: string) => Promise<Profile>;
  reloadAfterImport: () => Promise<void>;
  clearSaveError: () => void;
}

export const useAppStore = create<AppStore>((set, get) => ({
  ready: false,
  bootError: null,
  saveError: null,
  saving: false,
  settings: DEFAULT_SETTINGS,
  profiles: [],
  activeProfile: null,
  installedVersions: [],

  bootstrap: async () => {
    set({ bootError: null });
    try {
      const [settings, profiles, installedVersions] = await Promise.all([
        ipc.getSettings(),
        ipc.listProfiles(),
        ipc.listInstalledVersions(),
      ]);
      const active =
        profiles.find((profile) => profile.id === settings.activeProfileId) ??
        profiles[0] ??
        null;
      let nextSettings = settings;
      if (active && settings.activeProfileId !== active.id) {
        nextSettings = { ...settings, activeProfileId: active.id };
        await ipc.saveSettings(nextSettings);
      }
      set({
        ready: true,
        settings: nextSettings,
        profiles,
        activeProfile: active,
        installedVersions,
        bootError: null,
      });
    } catch (error) {
      set({
        ready: true,
        bootError: errorMessage(error),
        profiles: [],
        activeProfile: null,
        installedVersions: [],
      });
    }
  },

  refreshProfiles: async () => {
    const profiles = await ipc.listProfiles();
    const settings = get().settings;
    const active =
      profiles.find((profile) => profile.id === settings.activeProfileId) ??
      profiles[0] ??
      null;
    set({ profiles, activeProfile: active });
  },

  refreshInstalledVersions: async () => {
    const installedVersions = await ipc.listInstalledVersions();
    set({ installedVersions });
  },

  updateSettings: async (patch) => {
    const previous = get().settings;
    const next = { ...previous, ...patch };
    // Le thème et les autres réglages visuels s'appliquent tout de suite,
    // sans attendre l'écriture en base.
    applyTheme(next.theme, next.animations, next.accent);
    set({ settings: next, saveError: null, saving: true });
    try {
      const saved = await ipc.saveSettings(next);
      applyTheme(saved.theme, saved.animations, saved.accent);
      set({ settings: saved, saving: false });
    } catch (error) {
      const themeOnly =
        Object.keys(patch).length === 1 && Object.prototype.hasOwnProperty.call(patch, "theme");
      if (themeOnly) {
        // Le thème choisi reste visible ; seule l'écriture a échoué.
        set({ settings: next, saveError: errorMessage(error), saving: false });
      } else {
        applyTheme(previous.theme, previous.animations, previous.accent);
        set({
          settings: previous,
          saveError: errorMessage(error),
          saving: false,
        });
      }
    }
  },

  setActiveProfile: async (id) => {
    const profile = get().profiles.find((item) => item.id === id) ?? null;
    if (!profile) return;
    const previous = get().settings;
    const next = { ...previous, activeProfileId: id };
    set({ activeProfile: profile, settings: next, saveError: null, saving: true });
    try {
      const saved = await ipc.setActiveProfile(id);
      set({ settings: saved, saving: false });
    } catch (error) {
      set({
        settings: previous,
        activeProfile:
          get().profiles.find(
            (item) => item.id === previous.activeProfileId,
          ) ?? null,
        saveError: errorMessage(error),
        saving: false,
      });
    }
  },

  createProfile: async (input) => {
    const profile = await ipc.createProfile(input);
    await get().refreshProfiles();
    return profile;
  },

  updateProfile: async (id, input) => {
    const profile = await ipc.updateProfile(id, input);
    await get().refreshProfiles();
    return profile;
  },

  deleteProfile: async (id) => {
    const report = await ipc.deleteProfile(id);
    const settings = await ipc.getSettings();
    applyTheme(settings.theme, settings.animations, settings.accent);
    set({ settings });
    await get().refreshProfiles();
    await get().refreshInstalledVersions();
    return report;
  },

  duplicateProfile: async (id) => {
    const profile = await ipc.duplicateProfile(id);
    await get().refreshProfiles();
    return profile;
  },

  reloadAfterImport: async () => {
    const [settings, profiles, installedVersions] = await Promise.all([
      ipc.getSettings(),
      ipc.listProfiles(),
      ipc.listInstalledVersions(),
    ]);
    const active =
      profiles.find((profile) => profile.id === settings.activeProfileId) ??
      profiles[0] ??
      null;
    applyTheme(settings.theme, settings.animations, settings.accent);
    set({ settings, profiles, activeProfile: active, installedVersions });
  },

  clearSaveError: () => set({ saveError: null }),
}));
