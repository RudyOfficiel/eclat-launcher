import { invoke } from "@tauri-apps/api/core";
import { isTauri } from "./ipc";

export type BackupKind = "manual" | "automatic" | "before-restore";

export interface BackupInfo {
  id: string;
  profileId: string;
  profileName: string;
  fileName: string;
  path: string;
  sizeBytes: number;
  createdAt: string;
  kind: BackupKind;
  mcVersion: string;
}

export interface RestoreReport {
  restoredFiles: number;
  safetyBackupId: string | null;
}

/**
 * The browser preview cannot read or write the user's files. These calls fail
 * with an explicit message instead of faking a backup.
 */
export const backupBrowserNote =
  "Aperçu navigateur : aucune sauvegarde réelle n'est possible ici. Utilise l'application Windows.";

function browserOnly(): never {
  throw new Error(backupBrowserNote);
}

export const backupIpc = {
  async list(): Promise<BackupInfo[]> {
    if (!isTauri) return [];
    return invoke<BackupInfo[]>("list_backups");
  },

  async create(profileId: string): Promise<BackupInfo> {
    if (!isTauri) browserOnly();
    return invoke<BackupInfo>("create_backup", { profileId });
  },

  async restore(profileId: string, backupId: string): Promise<RestoreReport> {
    if (!isTauri) browserOnly();
    return invoke<RestoreReport>("restore_backup", { profileId, backupId });
  },

  async remove(profileId: string, backupId: string): Promise<void> {
    if (!isTauri) browserOnly();
    await invoke("delete_backup", { profileId, backupId });
  },

  /** Creates an automatic backup when one is due; returns null when skipped. */
  async autoBackupIfDue(profileId: string): Promise<BackupInfo | null> {
    if (!isTauri) return null;
    return invoke<BackupInfo | null>("auto_backup_if_due", { profileId });
  },
};
