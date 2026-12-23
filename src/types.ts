export type Theme = "dark" | "light";

export type LoaderKind = "vanilla" | "fabric" | "forge" | "neoforge" | "quilt";

export const loaderLabels: Record<LoaderKind, string> = {
  vanilla: "Vanilla",
  fabric: "Fabric",
  forge: "Forge",
  neoforge: "NeoForge",
  quilt: "Quilt",
};

export interface Settings {
  theme: Theme;
  accent: string;
  language: string;
  animations: boolean;
  sounds: boolean;
  badgesEnabled: boolean;
  onboardingCompleted: boolean;
  minecraftDir: string | null;
  profilesDir: string | null;
  defaultRamMb: number;
  javaPath: string | null;
  localUsername: string;
  jvmArgs: string;
  resolutionWidth: number;
  resolutionHeight: number;
  fullscreen: boolean;
  maxConcurrentDownloads: number;
  downloadLimitKbps: number | null;
  checkUpdates: boolean;
  telemetry: boolean;
  advancedMode: boolean;
  closeLauncherOnGameStart: boolean;
  autoBackupEnabled: boolean;
  selectedSkinId: string | null;
  seenChangelogVersion: string | null;
  activeProfileId: string | null;
}

export interface Profile {
  id: string;
  name: string;
  playerName: string | null;
  description: string;
  mcVersion: string;
  loader: LoaderKind;
  loaderVersion: string | null;
  ramMb: number;
  gameDir: string;
  icon: string | null;
  cover: string | null;
  createdAt: string;
  updatedAt: string;
  lastPlayedAt: string | null;
}

export interface NewProfile {
  name: string;
  playerName?: string | null;
  description?: string | null;
  mcVersion: string;
  loader: LoaderKind;
  loaderVersion?: string | null;
  ramMb: number;
}

export interface AppInfo {
  version: string;
  platform: string;
}

export interface DeleteProfileReport {
  removedInstance: boolean;
  removedVersions: string[];
  removedBackups: boolean;
}

export interface ExportAllReport {
  path: string;
  profiles: number;
  backups: number;
  sizeBytes: number;
}

export interface ImportAllReport {
  profilesAdded: number;
  profilesRenamed: number;
  backupsRestored: number;
  backupsSkipped: number;
  settingsApplied: boolean;
}

export interface VersionSummary {
  id: string;
  type: string;
  url: string;
  sha1?: string;
  complianceLevel?: number;
  time: string;
  releaseTime: string;
}

export interface InstalledVersion {
  id: string;
  versionType: string;
  javaComponent: string | null;
  javaMajor: number | null;
  installedAt: string;
  lastVerifiedAt: string | null;
}

export interface JavaInstallation {
  path: string;
  version: string;
  major: number;
  source: "managed" | "system" | "custom";
}

export type JobKind = "install" | "launch";

export interface JobProgress {
  jobId: string;
  kind: JobKind;
  stage: string;
  message: string;
  current: number;
  total: number;
  bytesDownloaded: number;
  bytesTotal: number;
  percent: number;
}

export interface JobFinished {
  jobId: string;
  kind: JobKind;
  ok: boolean;
  message: string;
}

export interface FinishedJob extends JobFinished {
  at: string;
}

export interface LaunchLog {
  jobId: string;
  line: string;
}

export interface AppPathsInfo {
  root: string;
  instances: string;
  shared: string;
  logs: string;
  backups: string;
}

export interface UpdateInfo {
  currentVersion: string;
  version: string;
  notes: string;
}

export interface UpdateProgress {
  downloaded: number;
  total: number;
  percent: number;
}

export interface DailyPlaytime {
  date: string;
  seconds: number;
}

export interface PlaySession {
  id: number;
  profileId: string;
  versionId: string;
  loader: string;
  startedAt: string;
  endedAt: string | null;
  durationSeconds: number;
  ok: boolean;
}

export interface PlayerStats {
  profileId: string;
  totalSeconds: number;
  totalSessions: number;
  longestSessionSeconds: number;
  averageSessionSeconds: number;
  daysPlayed: number;
  currentStreakDays: number;
  bestStreakDays: number;
  firstPlayedAt: string | null;
  lastPlayedAt: string | null;
  favoriteVersion: string | null;
  favoriteLoader: string | null;
  modsInstalled: number;
  worldsCount: number;
  bestDaySeconds: number;
  bestDayDate: string | null;
  daily: DailyPlaytime[];
  recentSessions: PlaySession[];
}

export interface BadgeState {
  id: string;
  title: string;
  description: string;
  category: string;
  series: string;
  tier: string;
  icon: string;
  unit: string;
  unlocked: boolean;
  unlockedAt: string | null;
  progress: number;
  target: number;
  progressPercent: number;
}

export interface BadgeSummary {
  badges: BadgeState[];
  unlockedCount: number;
  totalCount: number;
  newlyUnlocked: BadgeState[];
}

export interface BadgeUnlockedEvent {
  profileId: string;
  badges: BadgeState[];
}

export interface WorldInfo {
  folderName: string;
  name: string;
  versionName: string | null;
  versionId: number | null;
  gameMode: number | null;
  hardcore: boolean;
  lastPlayedAt: string | null;
  sizeBytes: number;
  playtimeSeconds: number;
  iconDataUrl: string | null;
}

export interface ServerInfo {
  address: string;
  name: string;
  favorite: boolean;
  defaultServer: boolean;
  playtimeSeconds: number;
  lastPlayedAt: string | null;
  createdAt: string | null;
  iconDataUrl: string | null;
}

export interface ServerStatus {
  online: number;
  max: number;
}
