import { useCallback, useEffect, useState } from "react";
import {
  Archive,
  CircleAlert,
  HardDrive,
  Loader2,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Trash2,
} from "lucide-react";
import { motion } from "motion/react";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import {
  Dialog,
  DialogActions,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "../../components/ui/Dialog";
import {
  backupBrowserNote,
  backupIpc,
  type BackupInfo,
  type BackupKind,
} from "../../lib/ipcBackup";
import { errorMessage, isTauri } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels } from "../../types";

const kindLabels: Record<BackupKind, string> = {
  manual: "Manuelle",
  automatic: "Automatique",
  "before-restore": "Avant restauration",
};

const kindVariants: Record<BackupKind, "accent" | "neutral" | "warning"> = {
  manual: "accent",
  automatic: "neutral",
  "before-restore": "warning",
};

function formatBytes(value: number): string {
  if (!Number.isFinite(value) || value <= 0) return "0 o";
  const units = ["o", "Ko", "Mo", "Go"];
  let size = value;
  let unit = 0;
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }
  return `${size.toFixed(unit === 0 ? 0 : 1)} ${units[unit]}`;
}

function formatDate(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return new Intl.DateTimeFormat("fr-FR", {
    dateStyle: "medium",
    timeStyle: "short",
  }).format(date);
}

type Confirmation = {
  action: "restore" | "delete";
  backup: BackupInfo;
};

export function BackupsPage() {
  const activeProfile = useAppStore((state) => state.activeProfile);
  const push = useToastStore((state) => state.push);
  const jobs = useJobsStore((state) => state.jobs);
  const jobsActive = Object.keys(jobs).length > 0;

  const [backups, setBackups] = useState<BackupInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [confirmation, setConfirmation] = useState<Confirmation | null>(null);
  const anyBusy = creating || busyId !== null;

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      setBackups(await backupIpc.list());
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const totalBytes = backups.reduce((sum, backup) => sum + backup.sizeBytes, 0);
  const profileBackups = activeProfile
    ? backups.filter((backup) => backup.profileId === activeProfile.id)
    : [];

  async function createBackup() {
    if (!activeProfile || anyBusy || jobsActive) return;
    setCreating(true);
    setError(null);
    try {
      const backup = await backupIpc.create(activeProfile.id);
      push({
        tone: "success",
        title: "Sauvegarde créée",
        message: `${backup.fileName} · ${formatBytes(backup.sizeBytes)}`,
      });
      await load();
    } catch (err) {
      const message = errorMessage(err);
      setError(message);
      push({ tone: "error", title: "Sauvegarde impossible", message });
    } finally {
      setCreating(false);
    }
  }

  async function runConfirmation() {
    if (!confirmation || anyBusy || jobsActive) return;
    const { action, backup } = confirmation;
    setBusyId(backup.id);
    setError(null);
    try {
      if (action === "restore") {
        const report = await backupIpc.restore(backup.profileId, backup.id);
        push({
          tone: "success",
          title: "Sauvegarde restaurée",
          message:
            report.safetyBackupId !== null
              ? `${report.restoredFiles} fichier${report.restoredFiles > 1 ? "s" : ""} restauré${report.restoredFiles > 1 ? "s" : ""}. Une sauvegarde de sécurité a été créée avant l'opération.`
              : `${report.restoredFiles} fichier${report.restoredFiles > 1 ? "s" : ""} restauré${report.restoredFiles > 1 ? "s" : ""}. L'instance était vide, aucune sauvegarde de sécurité n'était nécessaire.`,
        });
      } else {
        await backupIpc.remove(backup.profileId, backup.id);
        push({
          tone: "success",
          title: "Sauvegarde supprimée",
          message: backup.fileName,
        });
      }
      setConfirmation(null);
      await load();
    } catch (err) {
      const message = errorMessage(err);
      setError(message);
      push({
        tone: "error",
        title:
          action === "restore" ? "Restauration impossible" : "Suppression impossible",
        message,
      });
    } finally {
      setBusyId(null);
    }
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
      className="space-y-6"
    >
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="font-display text-2xl font-semibold tracking-tight">
              Sauvegardes
            </h1>
            <Badge variant="accent">ZIP local</Badge>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Archive zip des mondes et des réglages de l'instance. Avant chaque
            restauration, le lanceur protège l'état actuel.
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="ghost"
            size="sm"
            onClick={() => void load()}
            disabled={loading}
          >
            <RefreshCw
              className={loading ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"}
            />
            Actualiser
          </Button>
          <Button
            variant="primary"
            size="md"
            onClick={() => void createBackup()}
            disabled={!isTauri || !activeProfile || anyBusy || jobsActive}
          >
            {creating ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <Archive className="h-4 w-4" />
            )}
            Sauvegarder maintenant
          </Button>
        </div>
      </header>

      {!isTauri && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {backupBrowserNote}
          </p>
        </Card>
      )}

      {jobsActive && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Une partie ou une installation est en cours. Attends la fin avant de
            créer, restaurer ou supprimer une sauvegarde.
          </p>
        </Card>
      )}

      {error && (
        <Card className="border-danger/25 bg-danger/5 p-4" role="alert">
          <div className="flex items-start gap-2.5">
            <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-danger" />
            <p className="text-[12.5px] leading-relaxed text-danger">{error}</p>
          </div>
        </Card>
      )}

      <div className="grid gap-3 sm:grid-cols-3">
        <Card className="p-4">
          <div className="flex items-center gap-2 text-subtle">
            <Archive className="h-4 w-4" />
            <span className="text-[11px] font-medium uppercase tracking-[0.15em]">
              Sauvegardes
            </span>
          </div>
          <p className="mt-2 font-display text-2xl font-semibold">
            {loading ? "—" : backups.length}
          </p>
        </Card>
        <Card className="p-4">
          <div className="flex items-center gap-2 text-subtle">
            <HardDrive className="h-4 w-4" />
            <span className="text-[11px] font-medium uppercase tracking-[0.15em]">
              Espace utilisé
            </span>
          </div>
          <p className="mt-2 font-display text-2xl font-semibold">
            {loading ? "—" : formatBytes(totalBytes)}
          </p>
        </Card>
        <Card className="p-4">
          <div className="flex items-center gap-2 text-subtle">
            <ShieldCheck className="h-4 w-4" />
            <span className="text-[11px] font-medium uppercase tracking-[0.15em]">
              Version sélectionnée
            </span>
          </div>
          <p className="mt-2 truncate font-display text-base font-semibold">
            {activeProfile
              ? `${activeProfile.mcVersion} · ${loaderLabels[activeProfile.loader]}`
              : "Aucune version"}
          </p>
          <p className="mt-0.5 text-[11px] text-subtle">
            {activeProfile
              ? `${profileBackups.length} sauvegarde${profileBackups.length > 1 ? "s" : ""}`
              : "Choisis une version dans l'onglet Versions."}
          </p>
        </Card>
      </div>

      <Card className="p-5">
        <div className="flex items-center justify-between gap-3">
          <div>
            <h2 className="font-display text-base font-semibold">
              Archives disponibles
            </h2>
            <p className="mt-1 text-xs text-muted">
              Mondes, réglages, packs de ressources et shaders de ta version.
            </p>
          </div>
          {loading && <Loader2 className="h-4 w-4 animate-spin text-accent" />}
        </div>

        {!loading && backups.length === 0 ? (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <Archive className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">Aucune sauvegarde</p>
            <p className="mt-1 max-w-md text-xs leading-relaxed text-subtle">
              Lance le jeu une première fois pour créer les mondes, puis clique
              sur « Sauvegarder maintenant ». La taille affichée est la taille
              réelle de l'archive.
            </p>
          </div>
        ) : (
          <div className="mt-4 space-y-2.5">
            {backups.map((backup) => {
              const busy = busyId === backup.id;
              return (
                <div
                  key={`${backup.profileId}-${backup.id}`}
                  className="flex flex-wrap items-center gap-3 rounded-xl border border-line bg-bg/35 p-3.5"
                >
                  <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl border border-line bg-panel-strong text-subtle">
                    <Archive className="h-4 w-4" />
                  </div>
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <p className="truncate text-[13px] font-medium">
                        Minecraft {backup.mcVersion}
                      </p>
                      <Badge variant={kindVariants[backup.kind]}>
                        {kindLabels[backup.kind]}
                      </Badge>
                    </div>
                    <p className="mt-1 truncate text-[11px] text-subtle">
                      {formatDate(backup.createdAt)} · {formatBytes(backup.sizeBytes)} ·{" "}
                      {backup.fileName}
                    </p>
                  </div>
                  <div className="flex shrink-0 items-center gap-1.5">
                    <Button
                      variant="secondary"
                      size="sm"
                      onClick={() =>
                        setConfirmation({ action: "restore", backup })
                      }
                      disabled={!isTauri || anyBusy || jobsActive || busy}
                      aria-label={`Restaurer ${backup.fileName}`}
                    >
                      {busy ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : (
                        <RotateCcw className="h-3.5 w-3.5" />
                      )}
                      Restaurer
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() => setConfirmation({ action: "delete", backup })}
                      disabled={!isTauri || anyBusy || jobsActive || busy}
                      aria-label={`Supprimer ${backup.fileName}`}
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </Card>

      <Dialog
        open={confirmation !== null}
        onOpenChange={(open) => {
          if (!open && !anyBusy) setConfirmation(null);
        }}
      >
        <DialogContent>
          {confirmation?.action === "restore" ? (
            <>
              <Badge variant="warning">Restauration</Badge>
              <DialogTitle className="mt-3 font-display text-xl font-semibold">
                Restaurer cette sauvegarde ?
              </DialogTitle>
              <DialogDescription className="mt-2 text-sm leading-relaxed">
                Les fichiers présents dans la sauvegarde du{" "}
                {formatDate(confirmation.backup.createdAt)} écraseront les
                versions actuelles de Minecraft {confirmation.backup.mcVersion}
                (mondes, réglages, packs de ressources et shaders). Les fichiers
                absents de la sauvegarde sont conservés. Une sauvegarde de
                sécurité est créée avant l'opération.
              </DialogDescription>
            </>
          ) : (
            <>
              <Badge variant="danger">Suppression</Badge>
              <DialogTitle className="mt-3 font-display text-xl font-semibold">
                Supprimer cette sauvegarde ?
              </DialogTitle>
              <DialogDescription className="mt-2 text-sm leading-relaxed">
                Le fichier {confirmation?.backup.fileName} sera effacé du disque.
                Cette action ne peut pas être annulée.
              </DialogDescription>
            </>
          )}
          <DialogActions>
            <DialogClose asChild>
              <Button variant="ghost" disabled={anyBusy}>
                Annuler
              </Button>
            </DialogClose>
            <Button
              variant={confirmation?.action === "delete" ? "danger" : "primary"}
              onClick={() => void runConfirmation()}
              disabled={anyBusy || jobsActive}
            >
              {busyId !== null && <Loader2 className="h-4 w-4 animate-spin" />}
              {confirmation?.action === "delete" ? "Supprimer" : "Restaurer"}
            </Button>
          </DialogActions>
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
