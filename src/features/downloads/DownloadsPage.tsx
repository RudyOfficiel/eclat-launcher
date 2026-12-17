import {
  CheckCircle2,
  CircleAlert,
  Download,
  Loader2,
  Trash2,
  XCircle,
} from "lucide-react";
import { motion } from "motion/react";
import { Link } from "react-router-dom";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { ProgressBar } from "../../components/ui/ProgressBar";
import { formatBytes, formatDate } from "../../lib/format";
import { useT } from "../../lib/i18n";
import { isTauri } from "../../lib/ipc";
import { useJobsStore } from "../../stores/jobs";

const stageLabels: Record<string, string> = {
  preparing: "Préparation",
  downloading: "Téléchargement",
  extracting: "Extraction",
  java: "Java",
  verifying: "Vérification",
  done: "Terminé",
  starting: "Démarrage",
  running: "En jeu",
};

export function DownloadsPage() {
  const t = useT();
  const jobs = useJobsStore((state) => state.jobs);
  const finished = useJobsStore((state) => state.finished);
  const cancel = useJobsStore((state) => state.cancel);
  const clearFinished = useJobsStore((state) => state.clearFinished);
  const activeJobs = Object.values(jobs);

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
              {t("Téléchargements")}
            </h1>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            {t(
              "Les fichiers sont téléchargés en parallèle, repris après une coupure et vérifiés par SHA-1. Un fichier déjà valide n'est pas retéléchargé.",
            )}
          </p>
        </div>
        <Link to="/versions">
          <Button variant="secondary" size="sm">
            <Download className="h-3.5 w-3.5" />
            {t("Voir les versions")}
          </Button>
        </Link>
      </header>

      {!isTauri && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {t(
              "Aperçu navigateur : aucun téléchargement réel n'est possible ici. Utilise l'application Windows pour installer Minecraft.",
            )}
          </p>
        </Card>
      )}

      <Card className="p-5">
        <div className="flex items-center justify-between gap-3">
          <div>
            <h2 className="font-display text-base font-semibold">
              {t("Tâches en cours")}
            </h2>
            <p className="mt-1 text-xs text-muted">
              {activeJobs.length === 0
                ? t("Aucune tâche active.")
                : t("{count} tâche{s} en cours.", {
                    count: activeJobs.length,
                    s: activeJobs.length > 1 ? "s" : "",
                  })}
            </p>
          </div>
          {activeJobs.length > 0 && (
            <Loader2 className="h-4 w-4 animate-spin text-accent" />
          )}
        </div>

        {activeJobs.length === 0 ? (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <Download className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">
              {t("Aucun téléchargement")}
            </p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {t(
                "Lance une installation depuis l'onglet Versions. La progression réelle apparaîtra ici.",
              )}
            </p>
          </div>
        ) : (
          <div className="mt-4 space-y-3">
            {activeJobs.map((job) => {
              const running = job.kind === "launch" && job.stage === "running";
              return (
                <div
                  key={job.jobId}
                  className="rounded-xl border border-line bg-bg/35 p-4"
                >
                  <div className="flex flex-wrap items-start justify-between gap-3">
                    <div className="min-w-0">
                      <div className="flex flex-wrap items-center gap-2">
                        <Badge
                          variant={job.kind === "install" ? "accent" : "success"}
                        >
                          {job.kind === "install"
                            ? t("Installation")
                            : t("Lancement")}
                        </Badge>
                        {!running && (
                          <span className="text-[11px] font-medium text-muted">
                            {t(stageLabels[job.stage] ?? job.stage)}
                          </span>
                        )}
                      </div>
                      <p className="mt-1.5 truncate text-[12.5px] text-text">
                        {job.message ? t(job.message) : t("En attente…")}
                      </p>
                    </div>
                    <div className="flex items-center gap-2">
                      {running ? (
                        <Badge variant="success">{t("En jeu")}</Badge>
                      ) : (
                        <span className="font-display text-sm font-semibold text-accent">
                          {Math.round(job.percent)} %
                        </span>
                      )}
                      <Button
                        variant="danger"
                        size="sm"
                        onClick={() => void cancel(job.jobId)}
                      >
                        <XCircle className="h-3.5 w-3.5" />
                        {running ? t("Arrêter") : t("Annuler")}
                      </Button>
                    </div>
                  </div>
                  {!running && (
                    <>
                      <ProgressBar
                        value={job.percent}
                        className="mt-3"
                        label={
                          job.kind === "install"
                            ? t("Progression de l'installation")
                            : t("Progression du lancement")
                        }
                      />
                      <div className="mt-2 flex flex-wrap justify-between gap-2 text-[11px] text-subtle">
                        <span>
                          {job.bytesTotal > 0
                            ? `${formatBytes(job.bytesDownloaded)} / ${formatBytes(job.bytesTotal)}`
                            : job.total > 0
                              ? t("{current} / {total} fichiers", {
                                  current: job.current,
                                  total: job.total,
                                })
                              : t("Préparation")}
                        </span>
                        {job.bytesTotal > 0 && job.total > 0 && (
                          <span>
                            {t("{current} / {total} fichiers", {
                              current: job.current,
                              total: job.total,
                            })}
                          </span>
                        )}
                      </div>
                    </>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </Card>

      <Card className="p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="font-display text-base font-semibold">
              {t("Terminés")}
            </h2>
            <p className="mt-1 text-xs text-muted">
              {t("Les 20 dernières tâches de cette session.")}
            </p>
          </div>
          {finished.length > 0 && (
            <Button variant="ghost" size="sm" onClick={clearFinished}>
              <Trash2 className="h-3.5 w-3.5" />
              {t("Effacer")}
            </Button>
          )}
        </div>

        {finished.length === 0 ? (
          <p className="mt-4 rounded-xl border border-dashed border-line px-4 py-6 text-center text-xs text-subtle">
            {t("Aucune tâche terminée pour l'instant.")}
          </p>
        ) : (
          <div className="mt-4 space-y-2">
            {finished.map((job) => (
              <div
                key={`${job.jobId}-${job.at}`}
                className="flex items-start gap-3 rounded-xl border border-line bg-bg/35 p-3.5"
              >
                {job.ok ? (
                  <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-success" />
                ) : (
                  <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-danger" />
                )}
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <Badge variant={job.ok ? "success" : "danger"}>
                      {job.kind === "install" ? t("Installation") : t("Lancement")}
                    </Badge>
                    <span className="text-[11px] text-subtle">
                      {formatDate(job.at, { dateStyle: "short", timeStyle: "short" })}
                    </span>
                  </div>
                  <p className="mt-1 text-[12.5px] text-muted">
                    {t(job.message)}
                  </p>
                </div>
              </div>
            ))}
          </div>
        )}
      </Card>
    </motion.div>
  );
}
