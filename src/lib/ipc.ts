import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  AppPathsInfo,
  DeleteProfileReport,
  InstalledVersion,
  JavaInstallation,
  NewProfile,
  Profile,
  Settings,
  VersionSummary,
} from "../types";
import { DEFAULT_PROFILE, DEFAULT_SETTINGS } from "./defaults";

/**
 * The browser preview has no Tauri runtime. It uses the same typed contract
 * with localStorage so the interface can be reviewed and built. The desktop
 * build always talks to the Rust backend; it never falls back silently.
 */
export const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const SETTINGS_KEY = "eclat.settings.v1";
const PROFILES_KEY = "eclat.profiles.v1";
const INSTALLED_KEY = "eclat.installed.v1";

function clone<T>(value: T): T {
  return structuredClone(value);
}

function readStorage<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return clone(fallback);
    return JSON.parse(raw) as T;
  } catch {
    return clone(fallback);
  }
}

function writeStorage(key: string, value: unknown): void {
  localStorage.setItem(key, JSON.stringify(value));
}

function newId(): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
    return crypto.randomUUID();
  }
  return `id-${Date.now()}-${Math.random().toString(16).slice(2)}`;
}

function mockGetSettings(): Settings {
  const stored = readStorage<Partial<Settings>>(SETTINGS_KEY, {});
  return { ...DEFAULT_SETTINGS, ...stored };
}

function mockSaveSettings(settings: Settings): Settings {
  writeStorage(SETTINGS_KEY, settings);
  return settings;
}

function mockListProfiles(): Profile[] {
  const stored = readStorage<Profile[]>(PROFILES_KEY, []);
  if (stored.length > 0) return stored;
  const profiles = [clone(DEFAULT_PROFILE)];
  writeStorage(PROFILES_KEY, profiles);
  return profiles;
}

function mockCreateProfile(input: NewProfile): Profile {
  const profiles = mockListProfiles();
  const id = newId();
  const now = new Date().toISOString();
  const profile: Profile = {
    id,
    name: input.name.trim(),
    description: input.description?.trim() ?? "",
    mcVersion: input.mcVersion.trim(),
    loader: input.loader,
    loaderVersion: input.loaderVersion ?? null,
    ramMb: input.ramMb,
    gameDir: `instances/${id}`,
    icon: null,
    cover: null,
    createdAt: now,
    updatedAt: now,
    lastPlayedAt: null,
  };
  writeStorage(PROFILES_KEY, [...profiles, profile]);
  return profile;
}

function mockUpdateProfile(id: string, input: NewProfile): Profile {
  const profiles = mockListProfiles();
  const index = profiles.findIndex((profile) => profile.id === id);
  if (index < 0) throw new Error("Ce profil n'existe pas.");
  const updated: Profile = {
    ...profiles[index],
    name: input.name.trim(),
    description: input.description?.trim() ?? "",
    mcVersion: input.mcVersion.trim(),
    loader: input.loader,
    loaderVersion: input.loaderVersion ?? null,
    ramMb: input.ramMb,
    updatedAt: new Date().toISOString(),
  };
  const next = [...profiles];
  next[index] = updated;
  writeStorage(PROFILES_KEY, next);
  return updated;
}

function mockDeleteProfile(id: string): DeleteProfileReport {
  const profiles = mockListProfiles();
  if (profiles.length <= 1) {
    throw new Error("Tu dois garder au moins un profil.");
  }
  const next = profiles.filter((profile) => profile.id !== id);
  if (next.length === profiles.length) throw new Error("Ce profil n'existe pas.");
  writeStorage(PROFILES_KEY, next);
  const settings = mockGetSettings();
  if (settings.activeProfileId === id) {
    mockSaveSettings({ ...settings, activeProfileId: next[0]?.id ?? null });
  }
  return { removedInstance: false, removedVersions: [], removedBackups: false };
}

function mockDuplicateProfile(id: string): Profile {
  const source = mockListProfiles().find((profile) => profile.id === id);
  if (!source) throw new Error("Ce profil n'existe pas.");
  return mockCreateProfile({
    name: `${source.name} (copie)`.slice(0, 64),
    description: source.description,
    mcVersion: source.mcVersion,
    loader: source.loader,
    loaderVersion: source.loaderVersion,
    ramMb: source.ramMb,
  });
}

function mockSetActiveProfile(id: string): Settings {
  const profile = mockListProfiles().find((item) => item.id === id);
  if (!profile) throw new Error("Ce profil n'existe pas.");
  return mockSaveSettings({ ...mockGetSettings(), activeProfileId: id });
}

async function mockListMinecraftVersions(
  includeSnapshots: boolean,
): Promise<VersionSummary[]> {
  const response = await fetch(
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json",
    { headers: { Accept: "application/json" } },
  );
  if (!response.ok) {
    throw new Error(`Le manifeste Mojang a répondu ${response.status}.`);
  }
  const manifest = (await response.json()) as { versions: VersionSummary[] };
  return manifest.versions.filter(
    (version) => includeSnapshots || version.type === "release",
  );
}

function mockListInstalledVersions(): InstalledVersion[] {
  return readStorage<InstalledVersion[]>(INSTALLED_KEY, []);
}

function mockGetAppPaths(): AppPathsInfo {
  return {
    root: "%APPDATA%\\EclatLauncher",
    instances: "%APPDATA%\\EclatLauncher\\instances",
    shared: "%APPDATA%\\EclatLauncher\\shared",
    logs: "%APPDATA%\\EclatLauncher\\logs",
    backups: "%APPDATA%\\EclatLauncher\\backups",
  };
}

const browserOnlyError =
  "L'installation et le lancement réels nécessitent l'application Windows. L'aperçu navigateur ne simule rien.";

export const ipc = {
  async getSettings(): Promise<Settings> {
    if (!isTauri) return mockGetSettings();
    return invoke<Settings>("get_settings");
  },

  async saveSettings(settings: Settings): Promise<Settings> {
    if (!isTauri) return mockSaveSettings(settings);
    return invoke<Settings>("save_settings", { settings });
  },

  async listProfiles(): Promise<Profile[]> {
    if (!isTauri) return mockListProfiles();
    return invoke<Profile[]>("list_profiles");
  },

  async createProfile(profile: NewProfile): Promise<Profile> {
    if (!isTauri) return mockCreateProfile(profile);
    return invoke<Profile>("create_profile", { profile });
  },

  async updateProfile(id: string, profile: NewProfile): Promise<Profile> {
    if (!isTauri) return mockUpdateProfile(id, profile);
    return invoke<Profile>("update_profile", { id, profile });
  },

  async deleteProfile(id: string): Promise<DeleteProfileReport> {
    if (!isTauri) return mockDeleteProfile(id);
    return invoke<DeleteProfileReport>("delete_profile", { id });
  },

  async duplicateProfile(id: string): Promise<Profile> {
    if (!isTauri) return mockDuplicateProfile(id);
    return invoke<Profile>("duplicate_profile", { id });
  },

  async setActiveProfile(id: string): Promise<Settings> {
    if (!isTauri) return mockSetActiveProfile(id);
    return invoke<Settings>("set_active_profile", { id });
  },

  async listMinecraftVersions(
    includeSnapshots: boolean,
  ): Promise<VersionSummary[]> {
    if (!isTauri) return mockListMinecraftVersions(includeSnapshots);
    return invoke<VersionSummary[]>("list_minecraft_versions", {
      includeSnapshots,
    });
  },

  async listInstalledVersions(): Promise<InstalledVersion[]> {
    if (!isTauri) return mockListInstalledVersions();
    return invoke<InstalledVersion[]>("list_installed_versions");
  },

  async getJavaInstallations(): Promise<JavaInstallation[]> {
    if (!isTauri) return [];
    return invoke<JavaInstallation[]>("get_java_installations");
  },

  async getAppPaths(): Promise<AppPathsInfo> {
    if (!isTauri) return mockGetAppPaths();
    return invoke<AppPathsInfo>("get_app_paths");
  },

  async readLatestLog(): Promise<string[]> {
    if (!isTauri) return [];
    return invoke<string[]>("read_latest_log");
  },

  async startInstall(profileId: string, versionId: string): Promise<string> {
    if (!isTauri) throw new Error(browserOnlyError);
    return invoke<string>("start_install", { profileId, versionId });
  },

  async startLaunch(profileId: string): Promise<string> {
    if (!isTauri) throw new Error(browserOnlyError);
    return invoke<string>("start_launch", { profileId });
  },

  async cancelJob(jobId: string): Promise<boolean> {
    if (!isTauri) return false;
    return invoke<boolean>("cancel_job", { jobId });
  },

  async appInfo(): Promise<AppInfo> {
    if (!isTauri) {
      return { version: "0.2.0", platform: "web-preview" };
    }
    return invoke<AppInfo>("app_info");
  },
};

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object" && "message" in error) {
    return String((error as { message: unknown }).message);
  }
  return "Une erreur inattendue est survenue.";
}
