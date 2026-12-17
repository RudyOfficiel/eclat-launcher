import type { Profile, Settings } from "../types";

export const DEFAULT_PROFILE_ID = "00000000-0000-4000-8000-000000000001";

export const DEFAULT_PROFILE: Profile = {
  id: DEFAULT_PROFILE_ID,
  name: "Mon profil",
  playerName: "Joueur",
  description: "Profil Vanilla par défaut",
  mcVersion: "26.4",
  loader: "vanilla",
  loaderVersion: null,
  ramMb: 4096,
  gameDir: `instances/${DEFAULT_PROFILE_ID}`,
  icon: null,
  cover: null,
  createdAt: "2026-12-13T00:00:00Z",
  updatedAt: "2026-12-13T00:00:00Z",
  lastPlayedAt: null,
};

export const DEFAULT_SETTINGS: Settings = {
  theme: "dark",
  accent: "#f5a524",
  language: "fr",
  animations: true,
  sounds: true,
  badgesEnabled: true,
  onboardingCompleted: false,
  minecraftDir: null,
  profilesDir: null,
  defaultRamMb: 4096,
  javaPath: null,
  localUsername: "Joueur",
  jvmArgs: "",
  resolutionWidth: 1280,
  resolutionHeight: 720,
  fullscreen: false,
  maxConcurrentDownloads: 8,
  downloadLimitKbps: null,
  checkUpdates: true,
  telemetry: false,
  advancedMode: false,
  closeLauncherOnGameStart: false,
  autoBackupEnabled: true,
  selectedSkinId: null,
  seenChangelogVersion: null,
  activeProfileId: DEFAULT_PROFILE_ID,
};
