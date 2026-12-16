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
