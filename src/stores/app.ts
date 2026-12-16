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
    // Un nouvel essai repasse par l'écran de démarrage : l'interface vide ne
    // doit pas apparaître pendant le chargement.
    set({ bootError: null, ready: false });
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
        try {
          nextSettings = await ipc.saveSettings(nextSettings);
        } catch (error) {
          // Le profil choisi reste utilisable même si l'écriture a échoué.
          set({ saveError: errorMessage(error) });
        }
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
    const activeId = active?.id ?? null;
    if ((settings.activeProfileId ?? null) === activeId) {
      set({ profiles, activeProfile: active });
      return;
    }
    const nextSettings = { ...settings, activeProfileId: activeId };
    // On met l'état local à jour tout de suite, puis on tente d'enregistrer le
    // choix ; un échec d'écriture ne doit pas bloquer le rafraîchissement.
    set({ profiles, activeProfile: active, settings: nextSettings });
    try {
      const saved = await ipc.saveSettings(nextSettings);
      set({ settings: saved });
    } catch {
      // Le prochain démarrage corrigera le réglage si nécessaire.
    }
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
    if (!profile) {
      throw new Error("Ce profil n'existe plus. Rafraîchis la liste des profils.");
    }
    const previous = get().settings;
    const next = { ...previous, activeProfileId: id };
    set({ activeProfile: profile, settings: next, saveError: null, saving: true });
    try {
      const saved = await ipc.setActiveProfile(id);
      set({ settings: saved, saving: false });
    } catch (error) {
      const message = errorMessage(error);
      set({
        settings: previous,
        activeProfile:
          get().profiles.find(
            (item) => item.id === previous.activeProfileId,
          ) ?? null,
        saveError: message,
        saving: false,
      });
      // L'erreur doit remonter : l'appelant ne doit pas annoncer un faux succès.
      throw error;
    }
  },

  createProfile: async (input) => {
    const profile = await ipc.createProfile(input);
    await get().refreshProfiles();
    // Le nouveau profil devient le profil actif. Si l'activation échoue, le
    // profil reste créé et l'erreur est affichée par le bandeau saveError.
    try {
      await get().setActiveProfile(profile.id);
    } catch {
      // setActiveProfile a déjà remis l'ancien profil actif et signalé l'erreur.
    }
    return profile;
  },

  updateProfile: async (id, input) => {
    const profile = await ipc.updateProfile(id, input);
    await get().refreshProfiles();
    return profile;
  },

  deleteProfile: async (id) => {
    const report = await ipc.deleteProfile(id);
    // Une fois la suppression réussie, les étapes de rafraîchissement ne
    // doivent pas transformer le résultat en « Suppression impossible ».
    try {
      const settings = await ipc.getSettings();
      applyTheme(settings.theme, settings.animations, settings.accent);
      set({ settings });
    } catch {
      // L'état local sera resynchronisé au prochain démarrage.
    }
    try {
      await get().refreshProfiles();
    } catch {
      // La liste sera rechargée plus tard.
    }
    try {
      await get().refreshInstalledVersions();
    } catch {
      // Les versions seront rechargées plus tard.
    }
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
