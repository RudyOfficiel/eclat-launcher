import { useId } from "react";
import type { CSSProperties } from "react";
import {
  Check,
  CircleAlert,
  Download,
  Loader2,
  RefreshCw,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import { useT } from "../../lib/i18n";
import { isTauri } from "../../lib/ipc";
import {
  formatDownloadSize,
  updateNotesLines,
} from "../../lib/updates";
import { useJobsStore } from "../../stores/jobs";
import { useUpdatesStore } from "../../stores/updates";
import { cn } from "../../lib/cn";
import { Badge } from "../ui/Badge";
import { Button } from "../ui/Button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "../ui/Dialog";

const RING_RADIUS = 54;
const RING_CIRCUMFERENCE = 2 * Math.PI * RING_RADIUS;

export function UpdateDialog() {
  const t = useT();
  const info = useUpdatesStore((state) => state.info);
  const dialogOpen = useUpdatesStore((state) => state.dialogOpen);
  const installPhase = useUpdatesStore((state) => state.installPhase);
  const progress = useUpdatesStore((state) => state.progress);
  const installError = useUpdatesStore((state) => state.installError);
  const setDialogOpen = useUpdatesStore((state) => state.setDialogOpen);
  const install = useUpdatesStore((state) => state.install);
  const openReleases = useUpdatesStore((state) => state.openReleases);
  const finishPreviewRestart = useUpdatesStore(
    (state) => state.finishPreviewRestart,
  );
  const runningJobs = useJobsStore((state) => Object.keys(state.jobs).length);
  const gradientId = `update-ring-${useId().replace(/[^a-zA-Z0-9_-]/g, "")}`;

  if (!info) return null;

  const notes = updateNotesLines(info.notes);
  const busy =
    installPhase === "downloading" ||
    installPhase === "verifying" ||
    installPhase === "installing";
  const percent = Math.max(
    0,
    Math.min(100, Math.round(progress.percent)),
  );
  const showProgress =
    installPhase === "downloading" ||
    installPhase === "verifying" ||
    installPhase === "installing" ||
    installPhase === "ready";
  const preview = !isTauri;

  const phaseTitle =
    installPhase === "downloading"
      ? t("Téléchargement en cours…")
      : installPhase === "verifying"
        ? t("Vérification de la signature…")
        : installPhase === "installing"
          ? t("Installation en cours…")
          : installPhase === "ready"
            ? t("Mise à jour prête")
            : t("Prêt à télécharger");

  const phaseDescription =
    installPhase === "downloading"
      ? t("Reste sur cette fenêtre : le launcher vérifie la mise à jour puis l'installe tout seul.")
      : installPhase === "verifying"
        ? t("Le launcher contrôle que la mise à jour est authentique avant de l'installer.")
        : installPhase === "installing"
          ? t(
              "Le launcher va se fermer quelques secondes, installer la version {version}, puis redémarrer tout seul.",
              { version: info.version },
            )
          : installPhase === "ready"
            ? t("Le redémarrage est simulé dans l'aperçu navigateur.")
            : preview
              ? t("Dans l'aperçu navigateur, le téléchargement et l'installation sont simulés. Dans l'application Windows, tout se fait ici, sans quitter le launcher.")
              : t("Le téléchargement et l'installation se font ici, sans quitter le launcher.");

  return (
    <Dialog
      open={dialogOpen}
      onOpenChange={(open) => {
        if (!open && busy) return;
        setDialogOpen(open);
      }}
    >
      <DialogContent
        hideClose={busy}
        className="w-[min(94vw,560px)] overflow-hidden border-accent/20 bg-panel p-0"
      >
        <div className="relative">
          <div
            aria-hidden
            className="pointer-events-none absolute inset-x-0 -top-24 mx-auto h-52 w-80 rounded-full bg-accent/20 blur-3xl"
          />
          <div className="relative p-6 sm:p-7">
            <div className="pr-8">
              <p className="flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-[0.24em] text-accent">
                <Sparkles className="h-3 w-3" />
                {t("Mise à jour")}
              </p>
              <DialogTitle className="mt-1.5 font-display text-xl font-semibold">
                Éclat Launcher {info.version}
              </DialogTitle>
              <DialogDescription className="mt-1 text-[12.5px] leading-relaxed">
                {t(
                  "Une nouvelle version est prête. Ton launcher passe de la version {current} à la version {version}.",
                  { current: info.currentVersion, version: info.version },
                )}
              </DialogDescription>
            </div>

            <div className="mt-3 flex items-center gap-2">
              <Badge variant="outline">v{info.currentVersion}</Badge>
              <span aria-hidden className="text-[11px] text-subtle">
                →
              </span>
              <Badge variant="accent">v{info.version}</Badge>
            </div>

            {notes.length > 0 && (
              <div className="mt-4 max-h-32 space-y-1.5 overflow-y-auto rounded-xl border border-line bg-bg/35 px-3.5 py-3">
                {notes.map((line, index) => (
                  <p
                    key={`${index}-${line}`}
                    className="flex gap-2 text-[11.5px] leading-relaxed text-muted"
                  >
                    <span className="mt-[6px] h-1.5 w-1.5 shrink-0 rounded-full bg-accent/80" />
                    {line}
                  </p>
                ))}
              </div>
            )}

            <div className="update-stage mt-4 rounded-2xl border border-accent/15 bg-bg/45 px-4 py-5">
              {installPhase === "error" ? (
                <div
                  role="alert"
                  aria-live="assertive"
                  className="flex flex-col items-center text-center"
                >
                  <div className="relative grid h-16 w-16 place-items-center rounded-full border border-danger/25 bg-danger/10 text-danger">
                    <CircleAlert className="h-7 w-7" />
                  </div>
                  <p className="mt-3 font-display text-[13px] font-medium text-danger">
                    {t("La mise à jour n'a pas abouti")}
                  </p>
                  <p className="mt-1.5 max-w-[400px] text-[11.5px] leading-relaxed text-muted">
                    {installError ??
                      t("Une erreur inattendue est survenue pendant la mise à jour.")}
                  </p>
                  <p className="mt-2 text-[11px] text-subtle">
                    {t("Tu peux réessayer ou télécharger l'installeur depuis GitHub.")}
                  </p>
                  {runningJobs > 0 && (
                    <p className="mt-2 text-[11px] text-warning">
                      {t("Attends la fin de la partie ou de l'installation en cours avant de réessayer.")}
                    </p>
                  )}
                </div>
              ) : (
                <div className="flex flex-col items-center text-center">
                  <div className="relative grid h-[124px] w-[124px] place-items-center">
                    {(installPhase === "idle" ||
                      installPhase === "downloading") && (
                      <span
                        aria-hidden
                        className="update-pulse-ring absolute inset-3 rounded-full border border-accent/40"
                      />
                    )}
                    {installPhase === "downloading" && (
                      <>
                        <span
                          aria-hidden
                          className="update-particle absolute left-5 top-6 h-1.5 w-1.5 rounded-full bg-[#ffd98a]"
                          style={
                            {
                              "--dx": "-14px",
                              animationDelay: "0s",
                            } as CSSProperties
                          }
                        />
                        <span
                          aria-hidden
                          className="update-particle absolute right-5 top-4 h-1 w-1 rounded-full bg-accent"
                          style={
                            {
                              "--dx": "12px",
                              animationDelay: "0.7s",
                            } as CSSProperties
                          }
                        />
                        <span
                          aria-hidden
                          className="update-particle absolute bottom-7 right-7 h-1.5 w-1.5 rotate-45 bg-[#ffd98a]"
                          style={
                            {
                              "--dx": "15px",
                              animationDelay: "1.3s",
                            } as CSSProperties
                          }
                        />
                      </>
                    )}
                    <span
                      aria-hidden
                      className={cn(
                        "update-orbit absolute inset-0 rounded-full border border-dashed border-accent/35",
                        busy && "border-accent/55",
                      )}
                    />
                    <svg
                      className="absolute inset-0 h-full w-full -rotate-90"
                      viewBox="0 0 124 124"
                      aria-hidden
                    >
                      <defs>
                        <linearGradient
                          id={gradientId}
                          x1="0"
                          y1="0"
                          x2="1"
                          y2="1"
                        >
                          <stop stopColor="#FFD98A" />
                          <stop offset="0.5" stopColor="var(--accent)" />
                          <stop offset="1" stopColor="#E5761A" />
                        </linearGradient>
                      </defs>
                      <circle
                        cx="62"
                        cy="62"
                        r={RING_RADIUS}
                        fill="none"
                        stroke="var(--line-strong)"
                        strokeWidth="3"
                      />
                      {showProgress && (
                        <circle
                          cx="62"
                          cy="62"
                          r={RING_RADIUS}
                          fill="none"
                          stroke={`url(#${gradientId})`}
                          strokeWidth="3.5"
                          strokeLinecap="round"
                          strokeDasharray={RING_CIRCUMFERENCE}
                          strokeDashoffset={
                            RING_CIRCUMFERENCE * (1 - percent / 100)
                          }
                          className="transition-[stroke-dashoffset] duration-300 ease-out"
                        />
                      )}
                    </svg>
                    <div className="relative grid h-[80px] w-[80px] place-items-center rounded-full bg-gradient-to-br from-[#ffca63] to-[#e5761a] text-accent-contrast shadow-[0_0_42px_-10px_var(--accent)]">
                      {installPhase === "downloading" ? (
                        <span className="font-display text-xl font-semibold tabular-nums">
                          {percent}%
                        </span>
                      ) : installPhase === "installing" ||
                        installPhase === "verifying" ? (
                        <Loader2 className="h-7 w-7 animate-spin" />
                      ) : installPhase === "ready" ? (
                        <Check className="h-8 w-8" strokeWidth={2.5} />
                      ) : (
                        <Download className="update-icon-bob h-7 w-7" />
                      )}
                    </div>
                  </div>

                  <p
                    className="mt-2 font-display text-[13px] font-medium"
                    aria-live="polite"
                  >
                    {phaseTitle}
                  </p>
                  <p className="mt-1 max-w-[390px] text-[11.5px] leading-relaxed text-subtle">
                    {phaseDescription}
                  </p>

                  {showProgress && (
                    <div className="mt-4 w-full max-w-[400px]">
                      <div
                        role="progressbar"
                        aria-label={
                          installPhase === "downloading"
                            ? t("Progression du téléchargement de la mise à jour")
                            : t("Progression de l'installation de la mise à jour")
                        }
                        aria-valuemin={0}
                        aria-valuemax={100}
                        aria-valuenow={percent}
                        className="relative h-2.5 overflow-hidden rounded-full bg-panel-strong"
                      >
                        <div
                          className="update-progress-fill relative h-full overflow-hidden rounded-full"
                          style={{ width: `${percent}%` }}
                        />
                      </div>
                      <div className="mt-2 flex items-center justify-between text-[11px] text-subtle">
                        <span className="tabular-nums">
                          {formatDownloadSize(progress.downloaded)} /{" "}
                          {formatDownloadSize(progress.total)}
                        </span>
                        <span className="font-medium text-accent tabular-nums">
                          {percent} %
                        </span>
                      </div>
                    </div>
                  )}

                  {preview && showProgress && (
                    <p className="mt-2 text-[10.5px] text-subtle">
                      {t("Aperçu navigateur : téléchargement simulé.")}
                    </p>
                  )}

                  {installPhase === "idle" && (
                    <>
                      <Button
                        variant="primary"
                        className="update-cta relative mt-4 w-full max-w-[320px] overflow-hidden"
                        disabled={runningJobs > 0}
                        onClick={() => void install()}
                      >
                        <Download className="update-icon-bob h-4 w-4" />
                        {t("Télécharger la mise à jour")}
                      </Button>
                      {runningJobs > 0 && (
                        <p className="mt-2 text-[11px] text-warning">
                          {t("Attends la fin de la partie ou de l'installation en cours.")}
                        </p>
                      )}
                    </>
                  )}
                </div>
              )}
            </div>

            <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
              <p className="flex items-center gap-1.5 text-[10.5px] text-subtle">
                <ShieldCheck className="h-3.5 w-3.5 text-success" />
                {t("Réglages et sauvegardes conservés.")}
              </p>
              <div className="flex items-center gap-2">
                {!busy && installPhase !== "ready" && (
                  <button
                    type="button"
                    onClick={() => void openReleases()}
                    className="rounded-lg px-2 py-1 text-[11px] text-subtle underline-offset-4 transition-colors hover:text-accent hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
                  >
                    {t("Télécharger sur GitHub")}
                  </button>
                )}
                {installPhase === "idle" && (
                  <Button
                    variant="secondary"
                    size="sm"
                    onClick={() => setDialogOpen(false)}
                  >
                    {t("Plus tard")}
                  </Button>
                )}
                {installPhase === "error" && (
                  <>
                    <Button
                      variant="secondary"
                      size="sm"
                      onClick={() => setDialogOpen(false)}
                    >
                      {t("Fermer")}
                    </Button>
                    <Button
                      variant="primary"
                      size="sm"
                      disabled={runningJobs > 0}
                      onClick={() => void install()}
                    >
                      <RefreshCw className="h-3.5 w-3.5" />
                      {t("Réessayer")}
                    </Button>
                  </>
                )}
                {installPhase === "ready" && (
                  <Button
                    variant="primary"
                    size="sm"
                    onClick={finishPreviewRestart}
                  >
                    <Check className="h-3.5 w-3.5" />
                    {t("Redémarrer le launcher")}
                  </Button>
                )}
              </div>
            </div>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
