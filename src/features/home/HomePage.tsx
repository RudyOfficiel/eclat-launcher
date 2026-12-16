import { useState } from "react";
import type { ReactNode } from "react";
import type { LucideIcon } from "lucide-react";
import {
  Boxes,
  Check,
  Clock3,
  Coffee,
  Download,
  Loader2,
  LockKeyhole,
  Play,
  Rocket,
  Settings2,
  ShieldCheck,
  StopCircle,
  WifiOff,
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
import { isTauri } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels } from "../../types";
import { profileVersionId } from "../../lib/versionId";

const stages = [
  { key: "preparing", label: "Préparation", icon: Settings2 },
  { key: "downloading", label: "Téléchargement", icon: Download },
  { key: "verifying", label: "Vérification", icon: ShieldCheck },
  { key: "java", label: "Java", icon: Coffee },
  { key: "starting", label: "Démarrage", icon: Rocket },
] as const;

const stageLabels: Record<string, string> = {
  preparing: "Préparation",
  downloading: "Téléchargement",
  extracting: "Extraction",
  verifying: "Vérification",
  done: "Terminé",
  java: "Java",
  starting: "Démarrage",
  launching: "Lancement",
  installing: "Installation",
};

function stageIndex(stage: string, kind: "install" | "launch"): number {
  if (stage === "preparing") return 0;
  if (stage === "downloading" || stage === "extracting") return 1;
  if (stage === "verifying" || stage === "done") return 2;
  if (stage === "java") return 3;
  if (stage === "starting" || stage === "launching") return 4;
  if (kind === "launch") return -1;
  return -1;
}

/**
 * Étapes déjà terminées. Un lancement ne passe pas par le téléchargement ni
 * la vérification : ces étapes restent neutres au lieu d'être cochées à tort.
 */
function stepIsDone(
  index: number,
  currentStage: number,
  kind: "install" | "launch" | null,
): boolean {
  if (kind === null || currentStage < 0) return false;
  if (kind === "launch") {
    const launchOrder = [0, 3, 4];
    const currentPosition = launchOrder.indexOf(currentStage);
    const stepPosition = launchOrder.indexOf(index);
    return (
      currentPosition >= 0 &&
      stepPosition >= 0 &&
      stepPosition < currentPosition
    );
  }
  return currentStage > index;
}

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
  if (Number.isNaN(date.getTime())) return "—";
  try {
    return new Intl.DateTimeFormat("fr-FR", {
      dateStyle: "short",
      timeStyle: "short",
    }).format(date);
  } catch {
    return "—";
  }
}

function StatusRow({
  icon,
  label,
  value,
  tone,
}: {
  icon: ReactNode;
  label: string;
  value: string;
  tone: "success" | "warning" | "muted";
}) {
  const toneClass =
    tone === "success"
      ? "text-success"
      : tone === "warning"
        ? "text-warning"
        : "text-subtle";

  return (
    <li className="flex items-center justify-between gap-3">
      <span className="flex items-center gap-2 text-muted">
        <span className={toneClass}>{icon}</span>
        {label}
      </span>
      <span className={toneClass}>{value}</span>
    </li>
  );
}

function FoundationCard({
  icon: Icon,
  title,
  text,
}: {
  icon: LucideIcon;
  title: string;
  text: string;
}) {
  return (
    <Card className="card-hover p-5">
      <div className="grid h-9 w-9 place-items-center rounded-xl border border-accent/20 bg-accent-soft text-accent">
        <Icon className="h-[18px] w-[18px]" />
      </div>
      <h3 className="mt-4 font-display text-sm font-semibold">{title}</h3>
      <p className="mt-1.5 text-xs leading-relaxed text-muted">{text}</p>
    </Card>
  );
}

export function HomePage() {
  const profile = useAppStore((state) => state.activeProfile);
  const installedVersions = useAppStore((state) => state.installedVersions);
  const settings = useAppStore((state) => state.settings);
  const startInstall = useJobsStore((state) => state.startInstall);
  const startLaunch = useJobsStore((state) => state.startLaunch);
  const cancel = useJobsStore((state) => state.cancel);
  const jobs = useJobsStore((state) => state.jobs);
  const finished = useJobsStore((state) => state.finished);
  const jobsError = useJobsStore((state) => state.error);
  const push = useToastStore((state) => state.push);

  const [dialog, setDialog] = useState<"install" | "browser" | null>(null);
  const [busy, setBusy] = useState(false);

  const expectedVersionId = profile ? profileVersionId(profile) : null;
  const installed = expectedVersionId
    ? installedVersions.some((version) => version.id === expectedVersionId)
    : false;
  const playerName = profile?.playerName ?? settings.localUsername;
  const activeJob =
    Object.values(jobs).find(
      (job) => job.kind === "install" || job.kind === "launch",
    ) ?? null;
  const currentStage = activeJob
    ? stageIndex(activeJob.stage, activeJob.kind)
    : -1;
  const initial = (Array.from((profile?.name ?? "É").trim())[0] ?? "É").toUpperCase();

  async function handlePlay() {
    if (!profile) {
      push({
        tone: "error",
        title: "Aucun profil",
        message: "Crée un profil dans l'onglet Profils.",
      });
      return;
    }
    if (!isTauri) {
      setDialog("browser");
      return;
    }
    if (!installed) {
      setDialog("install");
      return;
    }
    setBusy(true);
    try {
      await startLaunch(profile.id);
    } catch {
      // The jobs store shows the error toast.
    } finally {
      setBusy(false);
    }
  }

  async function handleInstall() {
    if (!profile) return;
    if (!isTauri) {
      setDialog("browser");
      return;
    }
    setBusy(true);
    try {
      await startInstall(profile.id, profile.mcVersion);
      setDialog(null);
      push({
        tone: "info",
        title: "Installation lancée",
        message:
          profile.loader === "vanilla"
            ? `${profile.mcVersion} est en cours de téléchargement.`
            : `${loaderLabels[profile.loader]} pour ${profile.mcVersion} est en cours d'installation.`
      });
    } catch {
      // The jobs store shows the error toast.
    } finally {
      setBusy(false);
    }
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.35, ease: [0.22, 1, 0.36, 1] }}
      className="space-y-6"
    >
      {jobsError && (
        <Card className="border-danger/25 bg-danger/5 p-4">
          <p role="alert" className="text-[12.5px] leading-relaxed text-danger">
            {jobsError}
          </p>
        </Card>
      )}
      <section className="relative overflow-hidden rounded-[26px] border border-line-strong shadow-[var(--shadow-panel)]">
        <div className="absolute inset-0 bg-gradient-to-br from-accent/25 via-panel to-bg" />
        <div className="pointer-events-none absolute -right-24 -top-24 h-80 w-80 rounded-full bg-accent/20 blur-3xl" />
        <div className="pointer-events-none absolute -bottom-28 left-1/3 h-72 w-72 rounded-full bg-[#a78bfa]/15 blur-3xl" />
        <div className="absolute inset-0 bg-gradient-to-r from-bg via-bg/85 to-bg/10" />
        <div className="absolute inset-0 bg-gradient-to-t from-bg via-bg/20 to-transparent" />

        <div className="relative z-10 flex min-h-[420px] flex-col justify-between gap-10 p-7 md:p-9">
          <div className="flex flex-wrap items-start justify-between gap-5">
            <div className="max-w-xl">
              <Badge variant="accent">Vanilla · Fabric · Quilt · Forge · NeoForge</Badge>
              <h1 className="text-balance mt-4 font-display text-3xl font-semibold tracking-tight md:text-[40px] md:leading-[1.08]">
                Votre prochain monde commence ici.
              </h1>
              <p className="mt-3 max-w-lg text-sm leading-relaxed text-muted">
                {isTauri
                  ? "Le moteur est prêt : téléchargements vérifiés, Java automatique, loaders Fabric, Quilt, Forge et NeoForge, mods Modrinth et sauvegardes."
                  : "Aperçu navigateur : l'interface est complète, mais l'installation et le lancement réels nécessitent l'application Windows."}
              </p>
            </div>

            <Card className="w-full max-w-[250px] bg-bg/55 p-4 backdrop-blur-2xl">
              <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
                État du launcher
              </p>
              <ul className="mt-3 space-y-2.5 text-[12.5px]">
                <StatusRow
                  icon={<Check className="h-3.5 w-3.5" />}
                  label="Interface"
                  value="Prête"
                  tone="success"
                />
                <StatusRow
                  icon={<Clock3 className="h-3.5 w-3.5" />}
                  label="Moteur"
                  value={installed ? "Prêt" : "Non installé"}
                  tone={installed ? "success" : "warning"}
                />
                <StatusRow
                  icon={<LockKeyhole className="h-3.5 w-3.5" />}
                  label="Compte"
                  value={`Local · ${playerName}`}
                  tone="muted"
                />
              </ul>
            </Card>
          </div>

          <div className="flex flex-wrap items-end justify-between gap-6">
            <div className="flex items-center gap-4">
              <div className="grid h-14 w-14 place-items-center rounded-2xl border border-white/10 bg-gradient-to-br from-accent to-[#e5761a] font-display text-xl font-bold text-accent-contrast shadow-lg">
                {initial}
              </div>
              <div>
                <p className="text-[10px] font-medium uppercase tracking-[0.18em] text-subtle">
                  Profil actif
                </p>
                <p className="mt-1 font-display text-lg font-semibold">
                  {profile?.name ?? "Aucun profil"}
                </p>
                <div className="mt-2 flex flex-wrap items-center gap-1.5">
                  <Badge>{profile?.mcVersion ?? "—"}</Badge>
                  <Badge>
                    {profile ? loaderLabels[profile.loader] : "—"}
                  </Badge>
                  <Badge variant="outline">Pseudo : {playerName}</Badge>
                  <Badge variant={installed ? "success" : "warning"}>
                    {installed ? "Version installée" : "Non installé"}
                  </Badge>
                </div>
              </div>
            </div>

            <div className="flex flex-col items-stretch gap-2 sm:items-end">
              {activeJob ? (
                <Button
                  variant="danger"
                  size="lg"
                  className="min-w-[220px]"
                  onClick={() => void cancel(activeJob.jobId)}
                >
                  <StopCircle className="h-4 w-4" />
                  ANNULER
                </Button>
              ) : (
                <Button
                  variant="primary"
                  size="lg"
                  data-sound="launch"
                  className="eclat-cta-glow min-w-[220px]"
                  onClick={() => void handlePlay()}
                  disabled={busy || !profile}
                >
                  {busy ? (
                    <Loader2 className="h-4 w-4 animate-spin" />
                  ) : (
                    <Play className="h-4 w-4 fill-current" />
                  )}
                  JOUER
                </Button>
              )}
              <p className="max-w-[260px] text-center text-[11px] leading-relaxed text-subtle sm:text-right">
                {activeJob
                  ? activeJob.message
                  : "Moteurs : Vanilla, Fabric, Quilt, Forge, NeoForge · Compte : local"}
              </p>
            </div>
          </div>
        </div>
      </section>

      <div className="grid gap-5 xl:grid-cols-[minmax(0,1fr)_320px]">
        <Card className="p-6">
          <div className="flex items-center justify-between gap-3">
            <div>
              <h2 className="font-display text-base font-semibold">
                Démarrage en 5 étapes
              </h2>
              <p className="mt-1 text-xs text-muted">
                {activeJob
                  ? "Progression réelle de la tâche en cours."
                  : "Les étapes réelles de l'installation et du lancement."}
              </p>
            </div>
            <Badge variant="outline">Moteur</Badge>
          </div>
          <ol className="mt-5 grid grid-cols-1 gap-2.5 sm:grid-cols-5">
            {stages.map((stage, index) => {
              const active = index === currentStage;
              const done = stepIsDone(
                index,
                currentStage,
                activeJob?.kind ?? null,
              );
              return (
                <li
                  key={stage.key}
                  className={
                    active
                      ? "rounded-xl border border-accent/40 bg-accent-soft p-3"
                      : done
                        ? "rounded-xl border border-success/20 bg-success/5 p-3"
                        : "rounded-xl border border-line bg-panel-strong/60 p-3"
                  }
                >
                  <div
                    className={
                      active
                        ? "flex items-center gap-2 text-accent"
                        : done
                          ? "flex items-center gap-2 text-success"
                          : "flex items-center gap-2 text-subtle"
                    }
                  >
                    {active && activeJob ? (
                      <Loader2 className="h-4 w-4 animate-spin" />
                    ) : done ? (
                      <Check className="h-4 w-4" />
                    ) : (
                      <stage.icon className="h-4 w-4" />
                    )}
                    <span className="text-[10px] font-semibold tracking-wider">
                      0{index + 1}
                    </span>
                  </div>
                  <p
                    className={
                      active
                        ? "mt-2 text-[12px] font-medium text-accent"
                        : done
                          ? "mt-2 text-[12px] font-medium text-success"
                          : "mt-2 text-[12px] font-medium text-muted"
                    }
                  >
                    {stage.label}
                  </p>
                </li>
              );
            })}
          </ol>

          {activeJob && (
            <div className="mt-5 rounded-xl border border-line bg-bg/35 p-4">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <p className="text-[12px] font-medium">{activeJob.message}</p>
                <span className="font-display text-sm font-semibold text-accent">
                  {Math.round(activeJob.percent)} %
                </span>
              </div>
              <div
                role="progressbar"
                aria-label={`Progression de la tâche : ${stageLabels[activeJob.stage] ?? activeJob.stage}`}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={Math.round(activeJob.percent)}
                className="mt-2.5 h-2 overflow-hidden rounded-full bg-panel-strong"
              >
                <div
                  className="progress-shimmer h-full rounded-full bg-gradient-to-r from-accent to-[#ffca63] transition-[width] duration-300 ease-out"
                  style={{
                    width: `${Math.max(0, Math.min(100, activeJob.percent))}%`,
                  }}
                />
              </div>
              <div className="mt-2 flex justify-between text-[11px] text-subtle">
                <span>{stageLabels[activeJob.stage] ?? activeJob.stage}</span>
                <span>
                  {activeJob.bytesTotal > 0
                    ? `${formatBytes(activeJob.bytesDownloaded)} / ${formatBytes(activeJob.bytesTotal)}`
                    : activeJob.total > 0
                      ? `${activeJob.current} / ${activeJob.total} fichiers`
                      : "En cours"}
                </span>
              </div>
            </div>
          )}
        </Card>

        <Card className="p-6">
          <h2 className="font-display text-base font-semibold">Activité</h2>
          <p className="mt-1 text-xs text-muted">
            Historique local de cette session, sans télémétrie.
          </p>
          {finished.length === 0 ? (
            <div className="mt-5 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
              <Clock3 className="h-6 w-6 text-subtle" />
              <p className="mt-3 text-sm font-medium">Aucune activité</p>
              <p className="mt-1 text-xs leading-relaxed text-subtle">
                Lance une installation ou un jeu pour commencer. Rien n'est
                inventé.
              </p>
            </div>
          ) : (
            <ul className="mt-4 space-y-2">
              {finished.slice(0, 4).map((job) => (
                <li
                  key={`${job.jobId}-${job.at}`}
                  className="rounded-xl border border-line bg-bg/35 p-3"
                >
                  <div className="flex items-center gap-2">
                    <span
                      className={
                        job.ok
                          ? "h-1.5 w-1.5 rounded-full bg-success"
                          : "h-1.5 w-1.5 rounded-full bg-danger"
                      }
                    />
                    <p className="text-[11px] font-medium text-muted">
                      {job.kind === "install" ? "Installation" : "Lancement"}
                    </p>
                    <span className="ml-auto text-[10px] text-subtle">
                      {formatDate(job.at)}
                    </span>
                  </div>
                  <p className="mt-1 text-[11.5px] leading-relaxed text-muted">
                    {job.message}
                  </p>
                </li>
              ))}
            </ul>
          )}
        </Card>
      </div>

      <div className="grid gap-4 md:grid-cols-3">
        <FoundationCard
          icon={Boxes}
          title="Moteur Vanilla"
          text="Téléchargement officiel depuis Mojang, bibliothèques, ressources et composants natifs extraits. Le Java requis est préparé automatiquement."
        />
        <FoundationCard
          icon={ShieldCheck}
          title="Téléchargements vérifiés"
          text="SHA-1 sur chaque fichier, reprise après coupure et conservation des fichiers déjà valides."
        />
        <FoundationCard
          icon={WifiOff}
          title="Compte local"
          text="Chaque profil a son propre pseudo hors ligne, modifiable à tout moment. La connexion Microsoft n'est pas encore disponible ; aucun jeton n'est stocké."
        />
      </div>

      <Dialog
        open={dialog !== null}
        onOpenChange={(open) => {
          if (!open) setDialog(null);
        }}
      >
        <DialogContent>
          {dialog === "install" && (
            <>
              <Badge variant="accent">Installation</Badge>
              <DialogTitle className="mt-3 font-display text-xl font-semibold">
                {profile && profile.loader !== "vanilla"
                  ? `Installer ${loaderLabels[profile.loader]} pour Minecraft ${profile.mcVersion}`
                  : `Installer Minecraft ${profile?.mcVersion}`}
              </DialogTitle>
              <DialogDescription className="mt-2 text-sm leading-relaxed">
                Le moteur va télécharger le client, les bibliothèques, les
                assets et Java depuis Mojang. Chaque fichier est vérifié par
                SHA-1. Cette opération peut prendre plusieurs minutes.
                {profile && profile.loader !== "vanilla"
                  ? " La version Vanilla de base est installée d'abord, puis le loader officiel."
                  : ""}
              </DialogDescription>
              <DialogActions>
                <DialogClose asChild>
                  <Button variant="secondary" size="sm" disabled={busy}>
                    Annuler
                  </Button>
                </DialogClose>
                <Button
                  variant="primary"
                  size="sm"
                  disabled={busy}
                  onClick={() => void handleInstall()}
                >
                  {busy ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  ) : (
                    <Download className="h-3.5 w-3.5" />
                  )}
                  Installer maintenant
                </Button>
              </DialogActions>
            </>
          )}

          {dialog === "browser" && (
            <>
              <Badge variant="warning">Aperçu navigateur</Badge>
              <DialogTitle className="mt-3 font-display text-xl font-semibold">
                Application Windows requise
              </DialogTitle>
              <DialogDescription className="mt-2 text-sm leading-relaxed">
                L'aperçu navigateur ne peut pas installer ni lancer Minecraft.
                Le moteur Rust est compilé dans l'application Windows ; aucun
                lancement simulé n'est affiché.
              </DialogDescription>
              <DialogActions>
                <DialogClose asChild>
                  <Button variant="secondary" size="sm">
                    Compris
                  </Button>
                </DialogClose>
              </DialogActions>
            </>
          )}
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
