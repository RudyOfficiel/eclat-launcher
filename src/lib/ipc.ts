import { invoke } from "@tauri-apps/api/core";
import astralithIcon from "../assets/astralith.png";
import type {
  AppInfo,
  AppPathsInfo,
  BadgeSummary,
  DeleteProfileReport,
  ExportAllReport,
  ImportAllReport,
  InstalledVersion,
  JavaInstallation,
  NewProfile,
  PlayerStats,
  Profile,
  ServerInfo,
  ServerStatus,
  Settings,
  VersionSummary,
  WorldInfo,
} from "../types";
import { MOCK_BADGE_CATALOG } from "./badgeCatalog";
import { DEFAULT_PROFILE, DEFAULT_SETTINGS } from "./defaults";
import { translate } from "./i18n";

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
const SERVERS_KEY = "eclat.servers.v1";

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

const PLAYER_NAME_PATTERN = /^[A-Za-z0-9_]{3,16}$/;

function mockGetSettings(): Settings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (!raw) return clone(DEFAULT_SETTINGS);
    const stored = JSON.parse(raw) as Partial<Settings>;
    const merged = { ...DEFAULT_SETTINGS, ...stored };
    // Comme le backend Rust : des réglages déjà enregistrés par une ancienne
    // version n'ont pas le champ d'accueil et ne redemandent pas le pseudo.
    if (!Object.prototype.hasOwnProperty.call(stored, "onboardingCompleted")) {
      merged.onboardingCompleted = true;
      writeStorage(SETTINGS_KEY, merged);
    }
    return merged;
  } catch {
    return clone(DEFAULT_SETTINGS);
  }
}

function fallbackPlayerName(): string {
  const name = mockGetSettings().localUsername.trim();
  return PLAYER_NAME_PATTERN.test(name) ? name : "Joueur";
}

/** Complète les profils enregistrés par une ancienne version du mock. */
function normalizeStoredProfiles(list: Profile[]): Profile[] {
  const fallback = fallbackPlayerName();
  let changed = false;
  const normalized = list.map((profile) => {
    const hasPlayerName =
      typeof profile.playerName === "string" && profile.playerName.trim() !== "";
    const missingLoaderVersion = profile.loaderVersion === undefined;
    if (hasPlayerName && !missingLoaderVersion) return profile;
    changed = true;
    return {
      ...profile,
      playerName: hasPlayerName ? profile.playerName : fallback,
      loaderVersion: profile.loaderVersion ?? null,
      description: profile.description ?? "",
      lastPlayedAt: profile.lastPlayedAt ?? null,
    };
  });
  if (changed) {
    try {
      writeStorage(PROFILES_KEY, normalized);
    } catch {
      // Le stockage indisponible ne bloque pas l'affichage.
    }
  }
  return normalized;
}

interface ValidatedProfileInput {
  name: string;
  playerName: string | null;
  description: string;
  mcVersion: string;
  loader: NewProfile["loader"];
  loaderVersion: string | null | undefined;
  ramMb: number;
}

function validateProfileInput(input: NewProfile): ValidatedProfileInput {
  const name = input.name.trim();
  if (!name) throw new Error("Le nom du profil est obligatoire.");
  if (name.length > 64) {
    throw new Error("Le nom du profil ne doit pas dépasser 64 caractères.");
  }
  let playerName: string | null = null;
  if (typeof input.playerName === "string" && input.playerName.trim() !== "") {
    const trimmed = input.playerName.trim();
    if (!PLAYER_NAME_PATTERN.test(trimmed)) {
      throw new Error(
        "Le pseudo en jeu doit contenir 3 à 16 lettres, chiffres ou tirets bas.",
      );
    }
    playerName = trimmed;
  }
  const mcVersion = input.mcVersion.trim();
  if (!mcVersion) {
    throw new Error("La version Minecraft est obligatoire.");
  }
  if (!Number.isInteger(input.ramMb) || input.ramMb < 1024 || input.ramMb > 65536) {
    throw new Error("La RAM du profil doit rester entre 1 Go et 64 Go.");
  }
  let loaderVersion: string | null | undefined;
  if (input.loaderVersion === undefined) {
    loaderVersion = undefined;
  } else if (input.loaderVersion === null) {
    loaderVersion = null;
  } else {
    const trimmed = input.loaderVersion.trim();
    if (trimmed && !/^[A-Za-z0-9._-]{1,64}$/.test(trimmed)) {
      throw new Error("La version du chargeur est invalide.");
    }
    loaderVersion = trimmed || null;
  }
  if (input.loader === "vanilla") loaderVersion = null;
  return {
    name,
    playerName,
    description: input.description?.trim() ?? "",
    mcVersion,
    loader: input.loader,
    loaderVersion,
    ramMb: input.ramMb,
  };
}

function mockSaveSettings(settings: Settings): Settings {
  writeStorage(SETTINGS_KEY, settings);
  return settings;
}

function mockListProfiles(): Profile[] {
  const stored = readStorage<Profile[]>(PROFILES_KEY, []);
  if (stored.length > 0) return normalizeStoredProfiles(stored);
  const profiles = [clone(DEFAULT_PROFILE)];
  writeStorage(PROFILES_KEY, profiles);
  return profiles;
}

function mockCreateProfile(input: NewProfile): Profile {
  const parsed = validateProfileInput(input);
  const profiles = mockListProfiles();
  const id = newId();
  const now = new Date().toISOString();
  const profile: Profile = {
    id,
    name: parsed.name,
    playerName: parsed.playerName,
    description: parsed.description,
    mcVersion: parsed.mcVersion,
    loader: parsed.loader,
    loaderVersion: parsed.loaderVersion ?? null,
    ramMb: parsed.ramMb,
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
  const parsed = validateProfileInput(input);
  const profiles = mockListProfiles();
  const index = profiles.findIndex((profile) => profile.id === id);
  if (index < 0) throw new Error("Ce profil n'existe pas.");
  const existing = profiles[index];
  const loaderChanged =
    parsed.loader !== existing.loader ||
    parsed.mcVersion.trim() !== existing.mcVersion.trim();
  const loaderVersion =
    parsed.loader === "vanilla" || loaderChanged
      ? null
      : input.loaderVersion === undefined
        ? existing.loaderVersion
        : parsed.loaderVersion ?? null;
  const updated: Profile = {
    ...existing,
    name: parsed.name,
    // Un pseudo omis conserve la valeur existante ; `null` l'efface.
    playerName:
      input.playerName === undefined ? existing.playerName : parsed.playerName,
    description: parsed.description,
    mcVersion: parsed.mcVersion,
    loader: parsed.loader,
    loaderVersion,
    ramMb: parsed.ramMb,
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
    playerName: source.playerName,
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

function mockGetPlayerStats(profileId: string): PlayerStats {
  const profile = mockListProfiles().find((item) => item.id === profileId);
  if (!profile) throw new Error("Ce profil n'existe pas.");
  const today = new Date();
  const daily = Array.from({ length: 14 }, (_, index) => {
    const date = new Date(today);
    date.setDate(today.getDate() - (13 - index));
    const month = String(date.getMonth() + 1).padStart(2, "0");
    const day = String(date.getDate()).padStart(2, "0");
    return { date: `${date.getFullYear()}-${month}-${day}`, seconds: 0 };
  });
  return {
    profileId,
    totalSeconds: 0,
    totalSessions: 0,
    longestSessionSeconds: 0,
    averageSessionSeconds: 0,
    daysPlayed: 0,
    currentStreakDays: 0,
    bestStreakDays: 0,
    firstPlayedAt: null,
    lastPlayedAt: null,
    favoriteVersion: null,
    favoriteLoader: null,
    modsInstalled: 0,
    worldsCount: 0,
    bestDaySeconds: 0,
    bestDayDate: null,
    daily,
    recentSessions: [],
  };
}

function mockGetBadges(profileId: string): BadgeSummary {
  const profile = mockListProfiles().find((item) => item.id === profileId);
  if (!profile) throw new Error("Ce profil n'existe pas.");
  const badges = MOCK_BADGE_CATALOG.map((badge) => ({ ...badge }));
  return {
    badges,
    unlockedCount: badges.filter((badge) => badge.unlocked).length,
    totalCount: badges.length,
    newlyUnlocked: [],
  };
}

function mockListWorlds(): WorldInfo[] {
  const now = Date.now();
  return [
    {
      folderName: "Monde principal",
      name: "Monde principal",
      versionName: "26.4",
      versionId: 26,
      gameMode: 0,
      hardcore: false,
      lastPlayedAt: new Date(now - 26 * 3600 * 1000).toISOString(),
      sizeBytes: 148_320_512,
      playtimeSeconds: 3 * 3600 + 25 * 60,
      iconDataUrl: null,
    },
    {
      folderName: "Monde créatif",
      name: "Monde créatif",
      versionName: "1.21.1",
      versionId: 3955,
      gameMode: 1,
      hardcore: false,
      lastPlayedAt: new Date(now - 9 * 24 * 3600 * 1000).toISOString(),
      sizeBytes: 52_428_800,
      playtimeSeconds: 47 * 60,
      iconDataUrl: null,
    },
  ];
}

const OFFICIAL_SERVER_ADDRESS = "nexus.exilone.fr:9014";

function mockListServers(): ServerInfo[] {
  const stored = readStorage<ServerInfo[] | null>(SERVERS_KEY, null);
  let base: ServerInfo[];
  if (stored) {
    base = stored;
  } else {
    base = [
      {
        address: "localhost:25565",
        name: "Serveur local",
        favorite: true,
        defaultServer: false,
        iconDataUrl: null,
        playtimeSeconds: 1 * 3600 + 30 * 60,
        lastPlayedAt: new Date(Date.now() - 2 * 24 * 3600 * 1000).toISOString(),
        createdAt: new Date(Date.now() - 5 * 24 * 3600 * 1000).toISOString(),
      },
    ];
    writeStorage(SERVERS_KEY, base);
  }
  const existingOfficial = base.find(
    (server) => server.address === OFFICIAL_SERVER_ADDRESS,
  );
  const official: ServerInfo = {
    address: OFFICIAL_SERVER_ADDRESS,
    name: "Astralith",
    favorite: existingOfficial?.favorite ?? false,
    defaultServer: true,
    iconDataUrl: astralithIcon,
    playtimeSeconds: existingOfficial?.playtimeSeconds ?? 0,
    lastPlayedAt: existingOfficial?.lastPlayedAt ?? null,
    createdAt: existingOfficial?.createdAt ?? null,
  };
  const others = base
    .filter((server) => server.address !== OFFICIAL_SERVER_ADDRESS)
    .map((server) => ({
      ...server,
      defaultServer: false,
      iconDataUrl: null,
    }));
  return [official, ...others];
}

function mockNormalizeAddress(value: string): string {
  const trimmed = value.trim().toLowerCase();
  if (!trimmed) throw new Error("L'adresse du serveur est obligatoire.");
  return trimmed;
}

function mockAddServerFavorite(name: string, address: string): ServerInfo {
  const trimmedName = name.trim();
  if (!trimmedName) throw new Error("Le nom du serveur est obligatoire.");
  const normalized = mockNormalizeAddress(address);
  const servers = mockListServers();
  const existing = servers.find((server) => server.address === normalized);
  const next: ServerInfo = existing
    ? {
        ...existing,
        name: existing.defaultServer ? existing.name : trimmedName,
        favorite: true,
      }
    : {
        address: normalized,
        name: trimmedName,
        favorite: true,
        defaultServer: false,
        iconDataUrl: null,
        playtimeSeconds: 0,
        lastPlayedAt: null,
        createdAt: new Date().toISOString(),
      };
  writeStorage(SERVERS_KEY, [
    ...servers.filter((server) => server.address !== normalized),
    next,
  ]);
  return next;
}

function mockGetDefaultServerStatus(): Promise<ServerStatus> {
  return new Promise((resolve) => {
    setTimeout(() => resolve({ online: 24, max: 200 }), 450);
  });
}

function mockRemoveServerFavorite(address: string): boolean {
  const normalized = mockNormalizeAddress(address);
  const servers = mockListServers();
  const next = servers
    .map((server) =>
      server.address === normalized ? { ...server, favorite: false } : server,
    )
    .filter(
      (server) =>
        server.defaultServer || server.favorite || server.playtimeSeconds > 0,
    );
  writeStorage(SERVERS_KEY, next);
  return true;
}

const browserOnlyError =
  "L'installation et le lancement réels nécessitent l'application Windows. L'aperçu navigateur ne simule rien.";
const browserTransferError =
  "L'export et l'import complets nécessitent l'application Windows. L'aperçu navigateur ne copie aucun fichier.";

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

  async startInstall(
    profileId: string,
    versionId: string,
    installerVersion = false,
  ): Promise<string> {
    if (!isTauri) throw new Error(browserOnlyError);
    return invoke<string>("start_install", {
      profileId,
      versionId,
      installerVersion,
    });
  },

  async startLaunch(profileId: string): Promise<string> {
    if (!isTauri) throw new Error(browserOnlyError);
    return invoke<string>("start_launch", { profileId });
  },

  async cancelJob(jobId: string): Promise<boolean> {
    if (!isTauri) return false;
    return invoke<boolean>("cancel_job", { jobId });
  },

  async getPlayerStats(profileId: string): Promise<PlayerStats> {
    if (!isTauri) return mockGetPlayerStats(profileId);
    return invoke<PlayerStats>("get_player_stats", { profileId });
  },

  async getBadges(profileId: string): Promise<BadgeSummary> {
    if (!isTauri) return mockGetBadges(profileId);
    return invoke<BadgeSummary>("get_badges", { profileId });
  },

  async listWorlds(profileId: string): Promise<WorldInfo[]> {
    if (!isTauri) return mockListWorlds();
    return invoke<WorldInfo[]>("list_worlds", { profileId });
  },

  async listServers(profileId: string): Promise<ServerInfo[]> {
    if (!isTauri) return mockListServers();
    return invoke<ServerInfo[]>("list_servers", { profileId });
  },

  async getDefaultServerStatus(): Promise<ServerStatus> {
    if (!isTauri) return mockGetDefaultServerStatus();
    return invoke<ServerStatus>("get_default_server_status");
  },

  async addServerFavorite(
    profileId: string,
    name: string,
    address: string,
  ): Promise<ServerInfo> {
    if (!isTauri) return mockAddServerFavorite(name, address);
    return invoke<ServerInfo>("add_server_favorite", {
      profileId,
      name,
      address,
    });
  },

  async removeServerFavorite(
    profileId: string,
    address: string,
  ): Promise<boolean> {
    if (!isTauri) return mockRemoveServerFavorite(address);
    return invoke<boolean>("remove_server_favorite", { profileId, address });
  },

  async appInfo(): Promise<AppInfo> {
    if (!isTauri) {
      return { version: "0.9.7", platform: "web-preview" };
    }
    return invoke<AppInfo>("app_info");
  },

  async exportAll(destination: string): Promise<ExportAllReport> {
    if (!isTauri) throw new Error(browserTransferError);
    return invoke<ExportAllReport>("export_all_data", { destination });
  },

  async importAll(archivePath: string): Promise<ImportAllReport> {
    if (!isTauri) throw new Error(browserTransferError);
    return invoke<ImportAllReport>("import_all_data", { archivePath });
  },
};

/** Traduit les codes techniques restants en phrases compréhensibles. */
function humanizeErrorMessage(message: string): string {
  const lower = message.toLowerCase();
  const has = (...needles: string[]) =>
    needles.some((needle) => lower.includes(needle));
  if (
    has(
      "outofmemoryerror",
      "out of memory",
      "could not reserve enough space",
      "java heap space",
      "pas assez de mémoire",
      "insufficient memory",
    )
  ) {
    return "Pas assez de mémoire pour continuer. Ferme des applications ouvertes, réduis la RAM allouée dans Paramètres, puis réessaie.";
  }
  if (has("os error 112", "os error 28", "os error 39", "no space left", "disk full")) {
    return "Pas assez d'espace disque. Libère de la place sur le disque, puis réessaie.";
  }
  if (has("os error 5", "access is denied", "permission denied", "accès refusé")) {
    return "Windows a refusé l'accès à un fichier nécessaire. Ferme le programme qui l'utilise ou vérifie les droits, puis réessaie.";
  }
  if (
    has(
      "os error 2",
      "os error 3",
      "no such file or directory",
      "cannot find the file",
    )
  ) {
    return "Un fichier nécessaire est introuvable. Vérifie que la version est bien installée et que Java est présent, puis réessaie.";
  }
  if (
    /code\s+-?\d+/.test(lower) &&
    /arrêté|arrêt|sortie|exited|exit/.test(lower)
  ) {
    return "Minecraft s'est arrêté à cause d'une erreur pendant le démarrage. Ouvre l'onglet Journaux pour voir la première erreur.";
  }
  if (
    lower.includes("signature") &&
    has(
      "invalide",
      "invalid",
      "mismatch",
      "ne correspond",
      "correspond pas",
      "failed",
      "échou",
      "verification",
    )
  ) {
    return "La signature de la mise à jour est invalide ou ne correspond pas à la version publiée. Télécharge l'installeur depuis la page GitHub des versions.";
  }
  if (
    /(?:répondu|http|status|statut)\s*429\b/.test(lower) ||
    has("too many requests")
  ) {
    return "Le service en ligne reçoit trop de demandes. Patiente quelques minutes, puis réessaie.";
  }
  if (
    /(?:répondu|http|status|statut)\s*403\b/.test(lower) ||
    has("forbidden")
  ) {
    return "Le service en ligne refuse la demande pour le moment. Réessaie plus tard ou vérifie ta connexion.";
  }
  if (
    /(?:répondu|http|status|statut)\s*5\d\d\b/.test(lower) ||
    has(
      "service unavailable",
      "bad gateway",
      "internal server error",
      "gateway timeout",
    )
  ) {
    return "Le service en ligne rencontre un problème temporaire. Réessaie dans quelques minutes.";
  }
  if (
    has(
      "error sending request",
      "connection refused",
      "timed out",
      "operation timed out",
      "dns error",
      "failed to lookup",
      "network is unreachable",
      "connection reset",
      "connect error",
      "could not connect",
      "no route to host",
    )
  ) {
    return "Connexion Internet impossible ou trop lente. Vérifie ta connexion, puis réessaie.";
  }
  if (
    has(
      "invalid utf-8",
      "invalid utf8",
      "stream did not contain valid utf-8",
      "not valid utf-8",
      "utf-8 error",
      "encodage invalide",
    )
  ) {
    return "Un fichier ou une réponse est illisible (encodage invalide). Réessaie ou réinstalle la version.";
  }
  return message;
}

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return translate(humanizeErrorMessage(error));
  if (error && typeof error === "object" && "message" in error) {
    return translate(
      humanizeErrorMessage(String((error as { message: unknown }).message)),
    );
  }
  return translate("Une erreur inattendue est survenue.");
}
