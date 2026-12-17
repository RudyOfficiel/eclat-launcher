import { useState } from "react";
import type { LucideIcon } from "lucide-react";
import {
  Boxes,
  Check,
  Clock3,
  Coffee,
  Download,
  Gamepad2,
  Loader2,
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
import { formatBytes, formatDate } from "../../lib/format";
import { useT } from "../../lib/i18n";
import { isTauri } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels, type JobKind } from "../../types";
import { profileVersionId } from "../../lib/versionId";

interface Step {
  key: string;
  label: string;
  icon: LucideIcon;
}

const installSteps: Step[] = [
  { key: "preparing", label: "Préparation", icon: Settings2 },
  { key: "downloading", label: "Téléchargement", icon: Download },
  { key: "java", label: "Java", icon: Coffee },
  { key: "verifying", label: "Vérification", icon: ShieldCheck },
  { key: "done", label: "Terminé", icon: Check },
];

const launchSteps: Step[] = [
  { key: "preparing", label: "Préparation", icon: Settings2 },
  { key: "java", label: "Java", icon: Coffee },
  { key: "starting", label: "Démarrage", icon: Rocket },
  { key: "running", label: "En jeu", icon: Gamepad2 },
];

const stageLabels: Record<string, string> = {
  preparing: "Préparation",
  downloading: "Téléchargement",
  extracting: "Extraction",
  verifying: "Vérification",
  done: "Terminé",
  java: "Java",
  starting: "Démarrage",
  launching: "Lancement",
  running: "En jeu",
  installing: "Installation",
};

/**
 * Position réelle de l'étape dans la liste affichée. L'installation passe par
 * Java avant la vérification, et le lancement ne montre que ses propres étapes.
 */
function stagePosition(stage: string, kind: JobKind): number {
  if (kind === "install") {
    if (stage === "preparing") return 0;
    if (stage === "downloading" || stage === "extracting") return 1;
    if (stage === "java") return 2;
    if (stage === "verifying") return 3;
    if (stage === "done") return 4;
    return -1;
  }
  if (stage === "preparing") return 0;
  if (stage === "java") return 1;
  if (stage === "starting" || stage === "launching") return 2;
  if (stage === "running") return 3;
  return -1;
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
  const t = useT();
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
  const inGame = activeJob?.kind === "launch" && activeJob.stage === "running";
  const steps = activeJob?.kind === "install" ? installSteps : launchSteps;
  const currentPosition = activeJob
    ? stagePosition(activeJob.stage, activeJob.kind)
    : -1;
  const hasProgress =
    activeJob !== null && (activeJob.bytesTotal > 0 || activeJob.total > 0);
  const initial = (Array.from(playerName.trim())[0] ?? "J").toUpperCase();

  async function handlePlay() {
    if (!profile) {
      push({
        tone: "error",
        title: t("Aucune version sélectionnée"),
        message: t("Ouvre l'onglet Versions pour choisir une version à lancer."),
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
        title: t("Installation lancée"),
        message:
          profile.loader === "vanilla"
            ? t("{version} est en cours de téléchargement.", {
                version: profile.mcVersion,
              })
            : t("{loader} pour {version} est en cours d'installation.", {
                loader: loaderLabels[profile.loader],
                version: profile.mcVersion,
              }),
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
        <div
          className={
            inGame
              ? "absolute inset-0 bg-gradient-to-br from-success/20 via-panel to-bg transition-colors duration-700"
              : "absolute inset-0 bg-gradient-to-br from-accent/25 via-panel to-bg transition-colors duration-700"
          }
        />
        <div
          className={
            inGame
              ? "pointer-events-none absolute -right-24 -top-24 h-80 w-80 rounded-full bg-success/20 blur-3xl transition-colors duration-700"
              : "pointer-events-none absolute -right-24 -top-24 h-80 w-80 rounded-full bg-accent/20 blur-3xl transition-colors duration-700"
          }
        />
        <div className="pointer-events-none absolute -bottom-28 left-1/3 h-72 w-72 rounded-full bg-[#a78bfa]/15 blur-3xl" />
        <div className="absolute inset-0 bg-gradient-to-r from-bg via-bg/85 to-bg/10" />
        <div className="absolute inset-0 bg-gradient-to-t from-bg via-bg/20 to-transparent" />

        <div className="relative z-10 flex min-h-[420px] flex-col justify-between gap-10 p-7 md:p-9">
          <div className="max-w-xl">
            <Badge variant="accent">Vanilla · Fabric · Quilt · Forge · NeoForge</Badge>
            <h1 className="text-balance mt-4 font-display text-3xl font-semibold tracking-tight md:text-[40px] md:leading-[1.08]">
              {t("Votre prochain monde commence ici.")}
            </h1>
            <p className="mt-3 max-w-lg text-sm leading-relaxed text-muted">
              {isTauri
                ? t("Le moteur est prêt : téléchargements vérifiés, Java automatique, loaders Fabric, Quilt, Forge et NeoForge, mods, modpacks .mrpack, packs de textures et shaders Modrinth, sauvegardes.")
                : t("Aperçu navigateur : l'interface est complète, mais l'installation et le lancement réels nécessitent l'application Windows.")}
            </p>
          </div>

          <div className="flex flex-wrap items-end justify-between gap-6">
            <div className="flex items-center gap-4">
              <div className="grid h-14 w-14 place-items-center rounded-2xl border border-white/10 bg-gradient-to-br from-accent to-[#e5761a] font-display text-xl font-bold text-accent-contrast shadow-lg">
                {initial}
              </div>
              <div>
                <p className="text-[10px] font-medium uppercase tracking-[0.18em] text-subtle">
                  {t("Joueur")}
                </p>
                <p className="mt-1 font-display text-lg font-semibold">
                  {playerName}
                </p>
                <div className="mt-2 flex flex-wrap items-center gap-1.5">
                  <Badge>{profile?.mcVersion ?? "—"}</Badge>
                  <Badge>
                    {profile ? loaderLabels[profile.loader] : "—"}
                  </Badge>
                  <Badge variant={installed ? "success" : "warning"}>
                    {installed ? t("Version installée") : t("Non installé")}
                  </Badge>
                  {inGame && (
                    <Badge variant="success" className="border-success/40">
                      <span className="relative flex h-1.5 w-1.5">
                        <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-success opacity-70" />
                        <span className="relative inline-flex h-1.5 w-1.5 rounded-full bg-success" />
                      </span>
                      {t("En jeu")}
                    </Badge>
                  )}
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
                  {inGame ? t("ARRÊTER LE JEU") : t("ANNULER")}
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
                  {t("JOUER")}
                </Button>
              )}
              <p className="max-w-[260px] text-center text-[11px] leading-relaxed text-subtle sm:text-right">
                {inGame
                  ? t("Minecraft est lancé. Bon jeu !")
                  : activeJob
                    ? t(activeJob.message)
                    : t("Moteurs : Vanilla, Fabric, Quilt, Forge, NeoForge · Compte : local")}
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
                {inGame
                  ? t("En jeu")
                  : activeJob
                    ? activeJob.kind === "install"
                      ? t("Installation en cours")
                      : t("Lancement en cours")
                    : t("Progression")}
              </h2>
              <p className="mt-1 text-xs text-muted">
                {inGame
                  ? t("Minecraft est lancé. Bon jeu !")
                  : activeJob
                    ? t("Progression réelle de la tâche en cours.")
                    : t("Les étapes réelles du lancement et de l'installation.")}
              </p>
            </div>
            {inGame ? (
              <Badge variant="success">{t("En jeu")}</Badge>
            ) : activeJob ? (
              <Badge variant="accent">
                {activeJob.kind === "install" ? t("Installation") : t("Lancement")}
              </Badge>
            ) : (
              <Badge variant="outline">{t("Moteur")}</Badge>
            )}
          </div>

          <ol className="mt-6 flex items-start">
            {steps.map((step, index) => {
              const active = index === currentPosition;
              const done = currentPosition > index;
              const running = active && step.key === "running";
              const last = index === steps.length - 1;
              return (
                <li
                  key={step.key}
                  className="relative flex flex-1 flex-col items-center text-center"
                >
                  {!last && (
                    <span
                      aria-hidden
                      className="absolute left-1/2 top-5 h-[2px] w-full -translate-y-1/2 overflow-hidden rounded-full bg-line"
                    >
                      <span
                        className={
                          done
                            ? "block h-full w-full rounded-full bg-success/70 transition-transform duration-500 ease-out"
                            : "block h-full w-full origin-left scale-x-0 rounded-full bg-success/70 transition-transform duration-500 ease-out"
                        }
                      />
                    </span>
                  )}
                  <span
                    className={
                      running
                        ? "relative z-10 grid h-10 w-10 place-items-center rounded-full border border-success/50 bg-success/15 text-success ring-4 ring-success/15 transition-all duration-300"
                        : active
                          ? "relative z-10 grid h-10 w-10 place-items-center rounded-full border border-accent/60 bg-accent-soft text-accent ring-4 ring-accent/10 transition-all duration-300"
                          : done
                            ? "relative z-10 grid h-10 w-10 place-items-center rounded-full border border-success/30 bg-success/10 text-success transition-all duration-300"
                            : "relative z-10 grid h-10 w-10 place-items-center rounded-full border border-line bg-panel-strong/70 text-subtle transition-all duration-300"
                    }
                  >
                    {running ? (
                      <step.icon className="h-[18px] w-[18px]" />
                    ) : active ? (
                      <Loader2 className="h-[18px] w-[18px] animate-spin" />
                    ) : done ? (
                      <Check className="h-[18px] w-[18px]" />
                    ) : (
                      <step.icon className="h-[18px] w-[18px]" />
                    )}
                  </span>
                  <span
                    className={
                      running
                        ? "mt-2.5 text-[11.5px] font-semibold text-success"
                        : active
                          ? "mt-2.5 text-[11.5px] font-semibold text-accent"
                          : done
                            ? "mt-2.5 text-[11.5px] font-medium text-muted"
                            : "mt-2.5 text-[11.5px] font-medium text-subtle"
                    }
                  >
                    {t(step.label)}
                  </span>
                </li>
              );
            })}
          </ol>

          {inGame && (
            <div className="animate-eclat-rise mt-5 flex items-center gap-3 rounded-xl border border-success/25 bg-success/5 p-4">
              <span className="relative flex h-2.5 w-2.5 shrink-0">
                <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-success opacity-60" />
                <span className="relative inline-flex h-2.5 w-2.5 rounded-full bg-success" />
              </span>
              <div className="min-w-0">
                <p className="text-[12.5px] font-medium text-success">{t("En jeu")}</p>
                <p className="mt-0.5 text-[11.5px] leading-relaxed text-muted">
                  {t("Minecraft est lancé. Tu peux jouer, puis fermer le jeu ou l'arrêter depuis Accueil.")}
                </p>
              </div>
            </div>
          )}

          {activeJob && !inGame && (
            <div className="animate-eclat-rise mt-5 rounded-xl border border-line bg-bg/35 p-4">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <p className="text-[12px] font-medium">{t(activeJob.message)}</p>
                {hasProgress && (
                  <span className="font-display text-sm font-semibold text-accent">
                    {Math.round(activeJob.percent)} %
                  </span>
                )}
              </div>
              {hasProgress ? (
                <div
                  role="progressbar"
                  aria-label={t("Progression de la tâche : {stage}", {
                    stage: t(stageLabels[activeJob.stage] ?? activeJob.stage),
                  })}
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
              ) : (
                <div
                  role="progressbar"
                  aria-label={t("Progression de la tâche : {stage}", {
                    stage: t(stageLabels[activeJob.stage] ?? activeJob.stage),
                  })}
                  className="progress-indeterminate mt-2.5 h-2 overflow-hidden rounded-full bg-panel-strong"
                />
              )}
              <div className="mt-2 flex justify-between text-[11px] text-subtle">
                <span>{t(stageLabels[activeJob.stage] ?? activeJob.stage)}</span>
                <span>
                  {activeJob.bytesTotal > 0
                    ? `${formatBytes(activeJob.bytesDownloaded)} / ${formatBytes(activeJob.bytesTotal)}`
                    : activeJob.total > 0
                      ? t("{current} / {total} fichiers", {
                          current: activeJob.current,
                          total: activeJob.total,
                        })
                      : t("En cours")}
                </span>
              </div>
            </div>
          )}
        </Card>

        <Card className="p-6">
          <h2 className="font-display text-base font-semibold">{t("Activité")}</h2>
          <p className="mt-1 text-xs text-muted">
            {t("Historique local de cette session, sans télémétrie.")}
          </p>
          {finished.length === 0 ? (
            <div className="mt-5 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
              <Clock3 className="h-6 w-6 text-subtle" />
              <p className="mt-3 text-sm font-medium">{t("Aucune activité")}</p>
              <p className="mt-1 text-xs leading-relaxed text-subtle">
                {t("Lance une installation ou un jeu pour commencer. Rien n'est inventé.")}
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
                      {job.kind === "install" ? t("Installation") : t("Lancement")}
                    </p>
                    <span className="ml-auto text-[10px] text-subtle">
                      {formatDate(job.at, { dateStyle: "short", timeStyle: "short" })}
                    </span>
                  </div>
                  <p className="mt-1 text-[11.5px] leading-relaxed text-muted">
                    {t(job.message)}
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
          title={t("Moteur Vanilla")}
          text={t("Téléchargement officiel depuis Mojang, bibliothèques, ressources et composants natifs extraits. Le Java requis est préparé automatiquement.")}
        />
        <FoundationCard
          icon={ShieldCheck}
          title={t("Téléchargements vérifiés")}
          text={t("SHA-1 sur chaque fichier, reprise après coupure et conservation des fichiers déjà valides.")}
        />
        <FoundationCard
          icon={WifiOff}
          title={t("Compte local")}
          text={t("Ton pseudo hors ligne est modifiable à tout moment. La connexion Microsoft n'est pas encore disponible ; aucun jeton n'est stocké.")}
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
              <Badge variant="accent">{t("Installation")}</Badge>
              <DialogTitle className="mt-3 font-display text-xl font-semibold">
                {profile && profile.loader !== "vanilla"
                  ? t("Installer {loader} pour Minecraft {version}", {
                      loader: loaderLabels[profile.loader],
                      version: profile.mcVersion,
                    })
                  : t("Installer Minecraft {version}", {
                      version: profile?.mcVersion ?? "",
                    })}
              </DialogTitle>
              <DialogDescription className="mt-2 text-sm leading-relaxed">
                {t("Le moteur va télécharger le client, les bibliothèques, les assets et Java depuis Mojang. Chaque fichier est vérifié par SHA-1. Cette opération peut prendre plusieurs minutes.")}
                {profile && profile.loader !== "vanilla"
                  ? ` ${t("La version Vanilla de base est installée d'abord, puis le loader officiel.")}`
                  : ""}
              </DialogDescription>
              <DialogActions>
                <DialogClose asChild>
                  <Button variant="secondary" size="sm" disabled={busy}>
                    {t("Annuler")}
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
                  {t("Installer maintenant")}
                </Button>
              </DialogActions>
            </>
          )}

          {dialog === "browser" && (
            <>
              <Badge variant="warning">{t("Aperçu navigateur")}</Badge>
              <DialogTitle className="mt-3 font-display text-xl font-semibold">
                {t("Application Windows requise")}
              </DialogTitle>
              <DialogDescription className="mt-2 text-sm leading-relaxed">
                {t("L'aperçu navigateur ne peut pas installer ni lancer Minecraft. Le moteur Rust est compilé dans l'application Windows ; aucun lancement simulé n'est affiché.")}
              </DialogDescription>
              <DialogActions>
                <DialogClose asChild>
                  <Button variant="secondary" size="sm">
                    {t("Compris")}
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
