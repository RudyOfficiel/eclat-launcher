import { create } from "zustand";
import { applyTheme } from "../hooks/useTheme";
import { setLanguage, t } from "../lib/i18n";
import { errorMessage, ipc } from "../lib/ipc";
import { DEFAULT_SETTINGS } from "../lib/defaults";
import type {
  DeleteProfileReport,
  InstalledVersion,
  NewProfile,
  Profile,
  Settings,
} from "../types";

const DEFAULT_PLAYER_NAME = "Joueur";
const PLAYER_NAME_PATTERN = /^[A-Za-z0-9_]{3,16}$/;

interface AppStore {
  ready: boolean;
  bootError: string | null;
  saveError: string | null;
  saving: boolean;
  appVersion: string | null;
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
  syncActiveProfile: (patch: { playerName?: string; ramMb?: number }) => Promise<void>;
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
  appVersion: null,
  settings: DEFAULT_SETTINGS,
  profiles: [],
  activeProfile: null,
  installedVersions: [],

  bootstrap: async () => {
    // Un nouvel essai repasse par l'écran de démarrage : l'interface vide ne
    // doit pas apparaître pendant le chargement.
    set({ bootError: null, ready: false });
    try {
      const [settings, profiles, installedVersions, info] = await Promise.all([
        ipc.getSettings(),
        ipc.listProfiles(),
        ipc.listInstalledVersions(),
        ipc.appInfo().catch(() => null),
      ]);
      setLanguage(settings.language);
      const active =
        profiles.find((profile) => profile.id === settings.activeProfileId) ??
        profiles[0] ??
        null;
      let nextSettings = settings;
      let nextProfiles = profiles;
      let settingsChanged = false;

      // Un seul pseudo pour tout le launcher : on réconcilie les réglages et
      // la version active (les anciennes versions pouvaient les désynchroniser).
      const settingsName = settings.localUsername.trim();
      const profileName = active?.playerName?.trim() ?? "";
      const chosenName =
        settingsName !== DEFAULT_PLAYER_NAME &&
        PLAYER_NAME_PATTERN.test(settingsName)
          ? settingsName
          : profileName !== DEFAULT_PLAYER_NAME &&
              PLAYER_NAME_PATTERN.test(profileName)
            ? profileName
            : PLAYER_NAME_PATTERN.test(settingsName)
              ? settingsName
              : DEFAULT_PLAYER_NAME;
      if (nextSettings.localUsername !== chosenName) {
        nextSettings = { ...nextSettings, localUsername: chosenName };
        settingsChanged = true;
      }
      if (active && settings.activeProfileId !== active.id) {
        nextSettings = { ...nextSettings, activeProfileId: active.id };
        settingsChanged = true;
      }
      if (active && active.playerName !== chosenName) {
        try {
          const updated = await ipc.updateProfile(active.id, {
            name: active.name,
            playerName: chosenName,
            description: active.description,
            mcVersion: active.mcVersion,
            loader: active.loader,
            ramMb: active.ramMb,
          });
          nextProfiles = profiles.map((profile) =>
            profile.id === updated.id ? updated : profile,
          );
        } catch (error) {
          set({ saveError: errorMessage(error) });
        }
      }
      if (settingsChanged) {
        try {
          nextSettings = await ipc.saveSettings(nextSettings);
        } catch (error) {
          // Le pseudo choisi reste utilisable même si l'écriture a échoué.
          set({ saveError: errorMessage(error) });
        }
      }
      const nextActive =
        nextProfiles.find(
          (profile) => profile.id === nextSettings.activeProfileId,
        ) ??
        nextProfiles[0] ??
        null;
      setLanguage(nextSettings.language);
      set({
        ready: true,
        appVersion: info?.version ?? null,
        settings: nextSettings,
        profiles: nextProfiles,
        activeProfile: nextActive,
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
    setLanguage(next.language);
    set({ settings: next, saveError: null, saving: true });
    try {
      const saved = await ipc.saveSettings(next);
      applyTheme(saved.theme, saved.animations, saved.accent);
      setLanguage(saved.language);
      set({ settings: saved, saving: false });
    } catch (error) {
      const themeOnly =
        Object.keys(patch).length === 1 && Object.prototype.hasOwnProperty.call(patch, "theme");
      if (themeOnly) {
        // Le thème choisi reste visible ; seule l'écriture a échoué.
        set({ settings: next, saveError: errorMessage(error), saving: false });
      } else {
        applyTheme(previous.theme, previous.animations, previous.accent);
        setLanguage(previous.language);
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
      throw new Error(t("Ce profil n'existe plus. Rafraîchis la liste des profils."));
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

  syncActiveProfile: async (patch) => {
    const profile = get().activeProfile;
    if (!profile) return;
    const nextPlayerName =
      patch.playerName !== undefined
        ? patch.playerName.trim()
        : profile.playerName;
    const nextRamMb = patch.ramMb ?? profile.ramMb;
    if (nextPlayerName === profile.playerName && nextRamMb === profile.ramMb) {
      return;
    }
    await ipc.updateProfile(profile.id, {
      name: profile.name,
      playerName: nextPlayerName,
      description: profile.description,
      mcVersion: profile.mcVersion,
      loader: profile.loader,
      // Omis volontairement : le backend conserve la version du loader
      // existante tant que le loader et la version Minecraft ne changent pas.
      ramMb: nextRamMb,
    });
    await get().refreshProfiles();
  },

  deleteProfile: async (id) => {
    const report = await ipc.deleteProfile(id);
    // Une fois la suppression réussie, les étapes de rafraîchissement ne
    // doivent pas transformer le résultat en « Suppression impossible ».
    try {
      const settings = await ipc.getSettings();
      applyTheme(settings.theme, settings.animations, settings.accent);
      setLanguage(settings.language);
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
    setLanguage(settings.language);
    set({ settings, profiles, activeProfile: active, installedVersions });
  },

  clearSaveError: () => set({ saveError: null }),
}));
