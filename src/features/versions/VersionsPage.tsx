import { useEffect, useMemo, useState } from "react";
import {
  CheckCircle2,
  Download,
  Loader2,
  RefreshCw,
  Search,
} from "lucide-react";
import { motion } from "motion/react";
import { useNavigate } from "react-router-dom";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { Input } from "../../components/ui/Input";
import { errorMessage, ipc } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels, type VersionSummary } from "../../types";

const typeLabels: Record<string, string> = {
  release: "Release",
  snapshot: "Snapshot",
  old_beta: "Ancienne bêta",
  old_alpha: "Ancienne alpha",
};

const stageLabels: Record<string, string> = {
  preparing: "Préparation",
  downloading: "Téléchargement",
  extracting: "Extraction",
  java: "Java",
  verifying: "Vérification",
  done: "Terminé",
  starting: "Démarrage",
};

function formatDate(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return "—";
  try {
    return new Intl.DateTimeFormat("fr-FR", {
      dateStyle: "medium",
    }).format(date);
  } catch {
    return "—";
  }
}

export function VersionsPage() {
  const installedVersions = useAppStore((state) => state.installedVersions);
  const activeProfile = useAppStore((state) => state.activeProfile);
  const updateProfile = useAppStore((state) => state.updateProfile);
  const startInstall = useJobsStore((state) => state.startInstall);
  const jobs = useJobsStore((state) => state.jobs);
  const cancel = useJobsStore((state) => state.cancel);
  const push = useToastStore((state) => state.push);
  const navigate = useNavigate();

  const [versions, setVersions] = useState<VersionSummary[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [includeSnapshots, setIncludeSnapshots] = useState(false);
  const [search, setSearch] = useState("");
  const [visibleCount, setVisibleCount] = useState(60);
  const [reloadKey, setReloadKey] = useState(0);
  const [busyVersion, setBusyVersion] = useState<string | null>(null);
  const [pendingJobs, setPendingJobs] = useState<Record<string, string>>({});

  useEffect(() => {
    setPendingJobs((previous) => {
      const next: Record<string, string> = {};
      let changed = false;
      for (const [versionId, jobId] of Object.entries(previous)) {
        if (jobs[jobId]) next[versionId] = jobId;
        else changed = true;
      }
      return changed ? next : previous;
    });
  }, [jobs]);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    ipc
      .listMinecraftVersions(includeSnapshots)
      .then((data) => {
        if (!cancelled) setVersions(data);
      })
      .catch((err: unknown) => {
        if (!cancelled) setError(errorMessage(err));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [includeSnapshots, reloadKey]);

  const installedIds = useMemo(
    () => new Set(installedVersions.map((version) => version.id)),
    [installedVersions],
  );

  const filtered = useMemo(() => {
    const query = search.trim().toLowerCase();
    if (!query) return versions;
    return versions.filter((version) =>
      version.id.toLowerCase().includes(query),
    );
  }, [versions, search]);

  const visible = filtered.slice(0, visibleCount);
  const activeInstall = Object.values(jobs).find(
    (job) => job.kind === "install",
  );
  const hasActiveJob = Object.keys(jobs).length > 0;
  const hasActiveInstall = activeInstall !== undefined;
  const canInstall = activeProfile !== null;

  function isVersionJobActive(versionId: string): boolean {
    const jobId = pendingJobs[versionId];
    return jobId !== undefined && jobs[jobId] !== undefined;
  }

  async function install(version: VersionSummary) {
    if (!activeProfile) {
      push({
        tone: "error",
        title: "Aucun profil actif",
        message: "Crée un profil avant d'installer une version.",
      });
      return;
    }
    if (hasActiveInstall) {
      push({
        tone: "info",
        title: "Installation déjà en cours",
        message: "Attends la fin de l'installation en cours avant d'en lancer une autre.",
      });
      return;
    }
    setBusyVersion(version.id);
    try {
      // `installerVersion` demande au backend d'installer le loader pour la
      // version cliquée (et non pour l'ancienne version du profil).
      const jobId = await startInstall(activeProfile.id, version.id, true);
      setPendingJobs((previous) => ({ ...previous, [version.id]: jobId }));
      push({
        tone: "info",
        title: "Installation lancée",
        message:
          activeProfile.loader === "vanilla"
            ? `${version.id} est en cours de téléchargement.`
            : `Installation de ${version.id}, puis de ${loaderLabels[activeProfile.loader]}.`,
      });
      navigate("/downloads");
    } catch {
      // The jobs store already shows the error toast.
    } finally {
      setBusyVersion(null);
    }
  }

  async function useVersion(version: VersionSummary) {
    if (!activeProfile) {
      push({
        tone: "error",
        title: "Aucun profil actif",
        message: "Crée un profil avant de choisir une version.",
      });
      return;
    }
    if (hasActiveJob) {
      push({
        tone: "info",
        title: "Changement impossible pour le moment",
        message:
          "Attends la fin de l'installation ou de la partie en cours avant de changer la version du profil.",
      });
      return;
    }
    const versionChanged =
      version.id.trim() !== activeProfile.mcVersion.trim();
    try {
      await updateProfile(activeProfile.id, {
        name: activeProfile.name,
        playerName: activeProfile.playerName,
        description: activeProfile.description,
        mcVersion: version.id,
        loader: activeProfile.loader,
        // Changer de version Minecraft rend l'ancienne version de loader
        // inutilisable : on l'efface pour éviter un profil incohérent.
        loaderVersion: versionChanged ? null : activeProfile.loaderVersion,
        ramMb: activeProfile.ramMb,
      });
      push({
        tone: "success",
        title: "Version sélectionnée",
        message: `${activeProfile.name} utilisera ${version.id}.`,
      });
      navigate("/");
    } catch (err) {
      push({
        tone: "error",
        title: "Impossible de changer de version",
        message: errorMessage(err),
      });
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
              Versions
            </h1>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Manifeste officiel Mojang. Le client, les bibliothèques, les assets
            et Java sont téléchargés puis vérifiés par SHA-1.
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Button
            variant={includeSnapshots ? "primary" : "secondary"}
            size="sm"
            aria-pressed={includeSnapshots}
            onClick={() => {
              setIncludeSnapshots((value) => !value);
              setVisibleCount(60);
            }}
          >
            Snapshots
          </Button>
          <Button
            variant="secondary"
            size="sm"
            onClick={() => setReloadKey((value) => value + 1)}
            disabled={loading}
          >
            <RefreshCw
              className={loading ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"}
            />
            Actualiser
          </Button>
        </div>
      </header>

      {!activeProfile && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Aucun profil actif. Crée un profil dans l'onglet Profils pour
            installer une version.
          </p>
        </Card>
      )}

      {activeInstall && (
        <Card className="p-5">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
                Installation en cours
              </p>
              <p className="mt-1 text-sm font-medium">{activeInstall.message}</p>
            </div>
            <Button
              variant="danger"
              size="sm"
              onClick={() => void cancel(activeInstall.jobId)}
            >
              Annuler
            </Button>
          </div>
          <div
            role="progressbar"
            aria-label={`Progression de l'installation : ${activeInstall.message}`}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(activeInstall.percent)}
            className="mt-3 h-2 overflow-hidden rounded-full bg-panel-strong"
          >
            <div
              className="progress-shimmer h-full rounded-full bg-gradient-to-r from-accent to-[#ffca63] transition-[width] duration-300 ease-out"
              style={{
                width: `${Math.max(0, Math.min(100, activeInstall.percent))}%`,
              }}
            />
          </div>
          <div className="mt-2 flex justify-between text-[11px] text-subtle">
            <span>{stageLabels[activeInstall.stage] ?? activeInstall.stage}</span>
            <span>{Math.round(activeInstall.percent)} %</span>
          </div>
        </Card>
      )}

      <Card className="p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="font-display text-base font-semibold">
              Versions installées
            </h2>
            <p className="mt-1 text-xs text-muted">
              Les fichiers déjà valides sont conservés et vérifiés.
            </p>
          </div>
          <Badge variant="outline">{installedVersions.length}</Badge>
        </div>

        {installedVersions.length === 0 ? (
          <div className="mt-4 rounded-xl border border-dashed border-line px-4 py-6 text-center">
            <Download className="mx-auto h-5 w-5 text-subtle" />
            <p className="mt-2 text-sm font-medium">Aucune version installée</p>
            <p className="mt-1 text-xs text-subtle">
              Choisis une release ci-dessous pour commencer.
            </p>
          </div>
        ) : (
          <div className="mt-4 grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
            {installedVersions.map((version) => {
              const isLoaderVersion = version.id.includes("-loader-");
              return (
              <div
                key={version.id}
                className="card-hover rounded-xl border border-line bg-bg/35 p-3.5"
              >
                <div className="flex items-center justify-between gap-2">
                  <p className="font-display text-sm font-semibold">
                    {version.id}
                  </p>
                  <Badge variant="success">
                    <CheckCircle2 className="h-3 w-3" />
                    Installée
                  </Badge>
                </div>
                <p className="mt-1 text-[11px] text-subtle">
                  Java {version.javaMajor ?? "?"} ·{" "}
                  {formatDate(version.installedAt)}
                </p>
                {!isLoaderVersion && (
                  <div className="mt-3 flex gap-1.5">
                    <Button
                      size="sm"
                      variant="secondary"
                      disabled={hasActiveJob}
                      onClick={() =>
                        void useVersion({
                          id: version.id,
                          type: version.versionType,
                          url: "",
                          time: version.installedAt,
                          releaseTime: version.installedAt,
                        })
                      }
                    >
                      Utiliser
                    </Button>
                    <Button
                      size="sm"
                      variant="ghost"
                      disabled={
                        !canInstall ||
                        hasActiveInstall ||
                        busyVersion !== null ||
                        isVersionJobActive(version.id)
                      }
                      onClick={() =>
                        void install({
                          id: version.id,
                          type: version.versionType,
                          url: "",
                          time: version.installedAt,
                          releaseTime: version.installedAt,
                        })
                      }
                    >
                      Réinstaller
                    </Button>
                  </div>
                )}
              </div>
              );
            })}
          </div>
        )}
      </Card>

      <Card className="overflow-hidden">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line p-4">
          <div className="relative w-full max-w-xs">
            <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-subtle" />
            <Input
              value={search}
              onChange={(event) => {
                setSearch(event.target.value);
                setVisibleCount(60);
              }}
              placeholder="Rechercher une version…"
              className="pl-9"
              aria-label="Rechercher une version Minecraft"
            />
          </div>
          <p className="text-[11px] text-subtle">
            {loading
              ? "Lecture du manifeste…"
              : `${filtered.length} version${filtered.length > 1 ? "s" : ""} · piston-meta.mojang.com`}
          </p>
        </div>

        {loading ? (
          <div className="space-y-2 p-4">
            {Array.from({ length: 6 }).map((_, index) => (
              <div
                key={index}
                className="h-12 animate-pulse rounded-xl bg-panel-strong/60"
              />
            ))}
          </div>
        ) : error ? (
          <div className="p-6 text-center">
            <p className="text-sm font-medium text-danger">
              Le manifeste n'a pas pu être chargé.
            </p>
            <p className="mt-1 text-xs text-muted">{error}</p>
            <Button
              className="mt-4"
              size="sm"
              variant="secondary"
              onClick={() => setReloadKey((value) => value + 1)}
            >
              Réessayer
            </Button>
          </div>
        ) : visible.length === 0 ? (
          <div className="p-8 text-center">
            <p className="text-sm font-medium">Aucune version trouvée</p>
            <p className="mt-1 text-xs text-subtle">
              Essaie un autre identifiant ou active les snapshots.
            </p>
          </div>
        ) : (
          <div className="divide-y divide-line">
            {visible.map((version) => {
              const installed = installedIds.has(version.id);
              const busy =
                busyVersion === version.id || isVersionJobActive(version.id);
              return (
                <div
                  key={version.id}
                  className="flex flex-wrap items-center gap-3 px-4 py-3 transition-colors hover:bg-white/[0.02]"
                >
                  <div className="min-w-[120px] flex-1">
                    <p className="font-display text-[13px] font-semibold">
                      {version.id}
                    </p>
                    <p className="mt-0.5 text-[11px] text-subtle">
                      {formatDate(version.releaseTime)}
                    </p>
                  </div>
                  <Badge
                    variant={
                      version.type === "release"
                        ? "accent"
                        : version.type === "snapshot"
                          ? "warning"
                          : "outline"
                    }
                  >
                    {typeLabels[version.type] ?? version.type}
                  </Badge>
                  {installed ? (
                    <Badge variant="success">
                      <CheckCircle2 className="h-3 w-3" />
                      Installée
                    </Badge>
                  ) : (
                    <Badge variant="outline">Non installée</Badge>
                  )}
                  <div className="ml-auto flex items-center gap-1.5">
                    {installed && (
                      <Button
                        size="sm"
                        variant="secondary"
                        disabled={hasActiveJob}
                        onClick={() => void useVersion(version)}
                      >
                        Utiliser
                      </Button>
                    )}
                    <Button
                      size="sm"
                      variant={installed ? "ghost" : "primary"}
                      disabled={
                        busy ||
                        !canInstall ||
                        hasActiveInstall ||
                        busyVersion !== null
                      }
                      onClick={() => void install(version)}
                    >
                      {busy ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : (
                        <Download className="h-3.5 w-3.5" />
                      )}
                      {installed ? "Réinstaller" : "Installer"}
                    </Button>
                  </div>
                </div>
              );
            })}
          </div>
        )}

        {!loading && !error && visible.length < filtered.length && (
          <div className="border-t border-line p-4 text-center">
            <Button
              variant="secondary"
              size="sm"
              onClick={() => setVisibleCount((value) => value + 60)}
            >
              Afficher plus de versions
            </Button>
          </div>
        )}
      </Card>
    </motion.div>
  );
}
