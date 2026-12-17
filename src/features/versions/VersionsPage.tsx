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
import { cn } from "../../lib/cn";
import { formatDate } from "../../lib/format";
import { useT } from "../../lib/i18n";
import { errorMessage, ipc } from "../../lib/ipc";
import { profileVersionId } from "../../lib/versionId";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import {
  loaderLabels,
  type LoaderKind,
  type VersionSummary,
} from "../../types";

const LOADER_OPTIONS: LoaderKind[] = [
  "vanilla",
  "fabric",
  "quilt",
  "forge",
  "neoforge",
];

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

/**
 * Retrouve la version du loader installée pour une version Minecraft donnée.
 * L'identifiant officiel est `<loader>-loader-<version>-<mc>` ; on connaît
 * déjà le loader et la version Minecraft, donc aucune ambiguïté.
 */
function installedLoaderVersion(
  installed: { id: string }[],
  loader: LoaderKind,
  mcVersion: string,
): string | null {
  if (loader === "vanilla") return null;
  const prefix = `${loader}-loader-`;
  const suffix = `-${mcVersion}`;
  for (const item of installed) {
    if (
      item.id.startsWith(prefix) &&
      item.id.endsWith(suffix) &&
      item.id.length > prefix.length + suffix.length
    ) {
      return item.id.slice(prefix.length, item.id.length - suffix.length);
    }
  }
  return null;
}

export function VersionsPage() {
  const t = useT();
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
  const [loaderBusy, setLoaderBusy] = useState(false);
  const [pendingJobs, setPendingJobs] = useState<Record<string, string>>({});

  const selectedLoader: LoaderKind = activeProfile?.loader ?? "vanilla";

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
  const expectedVersionId = activeProfile
    ? profileVersionId(activeProfile)
    : null;
  const currentInstalled = expectedVersionId
    ? installedVersions.some((version) => version.id === expectedVersionId)
    : false;

  function loaderVersionFor(versionId: string): string | null {
    return installedLoaderVersion(installedVersions, selectedLoader, versionId);
  }

  function isInstalled(versionId: string): boolean {
    if (selectedLoader === "vanilla") return installedIds.has(versionId);
    return loaderVersionFor(versionId) !== null;
  }

  function isCurrent(versionId: string): boolean {
    if (!activeProfile) return false;
    if (
      activeProfile.mcVersion.trim() !== versionId ||
      activeProfile.loader !== selectedLoader
    ) {
      return false;
    }
    if (selectedLoader === "vanilla") return true;
    const loaderVersion = loaderVersionFor(versionId);
    return (
      loaderVersion !== null && activeProfile.loaderVersion === loaderVersion
    );
  }

  function isVersionJobActive(versionId: string): boolean {
    const jobId = pendingJobs[versionId];
    return jobId !== undefined && jobs[jobId] !== undefined;
  }

  async function chooseLoader(loader: LoaderKind) {
    if (!activeProfile || loader === activeProfile.loader || loaderBusy) return;
    if (hasActiveJob) {
      push({
        tone: "info",
        title: t("Changement impossible pour le moment"),
        message: t(
          "Attends la fin de l'installation ou de la partie en cours avant de changer le type de version.",
        ),
      });
      return;
    }
    setLoaderBusy(true);
    try {
      await updateProfile(activeProfile.id, {
        name: activeProfile.name,
        playerName: activeProfile.playerName,
        description: activeProfile.description,
        mcVersion: activeProfile.mcVersion,
        loader,
        loaderVersion: null,
        ramMb: activeProfile.ramMb,
      });
      push({
        tone: "info",
        title: t("Type de version changé"),
        message: t(
          "{loader} sélectionné. Choisis une version à installer ou à sélectionner.",
          { loader: loaderLabels[loader] },
        ),
      });
    } catch (err) {
      push({
        tone: "error",
        title: t("Impossible de changer de type de version"),
        message: errorMessage(err),
      });
    } finally {
      setLoaderBusy(false);
    }
  }

  async function install(version: VersionSummary) {
    if (!activeProfile) {
      push({
        tone: "error",
        title: t("Aucune version sélectionnée"),
        message: t("Choisis une version à installer."),
      });
      return;
    }
    if (hasActiveInstall) {
      push({
        tone: "info",
        title: t("Installation déjà en cours"),
        message: t(
          "Attends la fin de l'installation en cours avant d'en lancer une autre.",
        ),
      });
      return;
    }
    setBusyVersion(version.id);
    try {
      // `installerVersion` demande au backend d'installer le loader pour la
      // version cliquée (et non pour l'ancienne version sélectionnée).
      const jobId = await startInstall(activeProfile.id, version.id, true);
      setPendingJobs((previous) => ({ ...previous, [version.id]: jobId }));
      push({
        tone: "info",
        title: t("Installation lancée"),
        message:
          selectedLoader === "vanilla"
            ? t(
                "{version} est en cours de téléchargement. Elle sera sélectionnée automatiquement.",
                { version: version.id },
              )
            : t(
                "Installation de {version}, puis de {loader}. Elle sera sélectionnée automatiquement.",
                { version: version.id, loader: loaderLabels[selectedLoader] },
              ),
      });
      navigate("/downloads");
    } catch {
      // The jobs store already shows the error toast.
    } finally {
      setBusyVersion(null);
    }
  }

  async function selectVersion(version: VersionSummary) {
    if (!activeProfile) {
      push({
        tone: "error",
        title: t("Aucune version sélectionnée"),
        message: t("Choisis une version à sélectionner."),
      });
      return;
    }
    if (hasActiveJob) {
      push({
        tone: "info",
        title: t("Changement impossible pour le moment"),
        message: t(
          "Attends la fin de l'installation ou de la partie en cours avant de changer de version.",
        ),
      });
      return;
    }
    const loaderVersion =
      selectedLoader === "vanilla" ? null : loaderVersionFor(version.id);
    if (selectedLoader !== "vanilla" && !loaderVersion) {
      push({
        tone: "error",
        title: t("Version indisponible"),
        message: t(
          "Installe {version} avec {loader} avant de la sélectionner.",
          { version: version.id, loader: loaderLabels[selectedLoader] },
        ),
      });
      return;
    }
    try {
      await updateProfile(activeProfile.id, {
        name: activeProfile.name,
        playerName: activeProfile.playerName,
        description: activeProfile.description,
        mcVersion: version.id,
        loader: selectedLoader,
        loaderVersion,
        ramMb: activeProfile.ramMb,
      });
      push({
        tone: "success",
        title: t("Version sélectionnée"),
        message: t(
          "{version} · {loader} sera lancée quand tu cliques sur JOUER.",
          { version: version.id, loader: loaderLabels[selectedLoader] },
        ),
      });
      navigate("/");
    } catch (err) {
      push({
        tone: "error",
        title: t("Impossible de changer de version"),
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
            {t("Choisis la version à lancer : installe-la ou sélectionne-la, puis clique sur JOUER. Le client, les bibliothèques, les assets et Java sont téléchargés depuis Mojang et vérifiés par SHA-1.")}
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
            {t("Snapshots")}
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
            {t("Actualiser")}
          </Button>
        </div>
      </header>

      {!activeProfile && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {t("Aucune version sélectionnée. Choisis une version ci-dessous pour pouvoir l'installer et la lancer.")}
          </p>
        </Card>
      )}

      {activeInstall && (
        <Card className="p-5">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
                {t("Installation en cours")}
              </p>
              <p className="mt-1 text-sm font-medium">{t(activeInstall.message)}</p>
            </div>
            <Button
              variant="danger"
              size="sm"
              onClick={() => void cancel(activeInstall.jobId)}
            >
              {t("Annuler")}
            </Button>
          </div>
          <div
            role="progressbar"
            aria-label={t("Progression de l'installation : {message}", {
              message: t(activeInstall.message),
            })}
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
            <span>{t(stageLabels[activeInstall.stage] ?? activeInstall.stage)}</span>
            <span>{Math.round(activeInstall.percent)} %</span>
          </div>
        </Card>
      )}

      <Card className="p-5">
        <div className="grid gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] lg:items-center">
          <div>
            <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
              {t("Version sélectionnée")}
            </p>
            <div className="mt-2 flex flex-wrap items-center gap-2">
              <p className="font-display text-2xl font-semibold tracking-tight">
                {activeProfile?.mcVersion ?? "—"}
              </p>
              <Badge>
                {activeProfile ? loaderLabels[activeProfile.loader] : "—"}
              </Badge>
              {activeProfile &&
                activeProfile.loader !== "vanilla" &&
                activeProfile.loaderVersion && (
                  <Badge variant="outline">{activeProfile.loaderVersion}</Badge>
                )}
              <Badge variant={currentInstalled ? "success" : "warning"}>
                {currentInstalled ? t("Installée") : t("Non installée")}
              </Badge>
            </div>
            <p className="mt-2 max-w-lg text-xs leading-relaxed text-muted">
              {activeProfile
                ? currentInstalled
                  ? t("Cette version est prête : le bouton JOUER de l'accueil la lance.")
                  : t("Cette version n'est pas encore installée. Choisis-la dans la liste ci-dessous puis clique sur Installer.")
                : t("Aucune version sélectionnée. Choisis une version ci-dessous.")}
            </p>
          </div>

          <div>
            <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
              {t("Type de version")}
            </p>
            <div
              role="group"
              aria-label={t("Type de version")}
              className="mt-2 flex flex-wrap items-center gap-1.5"
            >
              {LOADER_OPTIONS.map((loader) => {
                const active = selectedLoader === loader;
                return (
                  <button
                    key={loader}
                    type="button"
                    aria-pressed={active}
                    disabled={!activeProfile || loaderBusy || hasActiveJob}
                    onClick={() => void chooseLoader(loader)}
                    className={cn(
                      "rounded-lg border px-3 py-1.5 text-[12px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60 disabled:cursor-not-allowed disabled:opacity-50",
                      active
                        ? "border-accent/40 bg-accent-soft text-accent"
                        : "border-line bg-bg/35 text-muted hover:border-line-strong hover:text-text",
                    )}
                  >
                    {loaderLabels[loader]}
                  </button>
                );
              })}
              {loaderBusy && (
                <Loader2 className="h-4 w-4 animate-spin text-accent" />
              )}
            </div>
            <p className="mt-2 text-[11px] leading-relaxed text-subtle">
              {t("Choisis Vanilla ou un loader, puis installe ou sélectionne une version. Les mods demandent Fabric, Quilt, Forge ou NeoForge.")}
            </p>
          </div>
        </div>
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
              placeholder={t("Rechercher une version…")}
              className="pl-9"
              aria-label={t("Rechercher une version Minecraft")}
            />
          </div>
          <p className="text-[11px] text-subtle">
            {loading
              ? t("Lecture du manifeste…")
              : t("{count} version{s} · piston-meta.mojang.com", {
                  count: filtered.length,
                  s: filtered.length > 1 ? "s" : "",
                })}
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
              {t("Le manifeste n'a pas pu être chargé.")}
            </p>
            <p className="mt-1 text-xs text-muted">{error}</p>
            <Button
              className="mt-4"
              size="sm"
              variant="secondary"
              onClick={() => setReloadKey((value) => value + 1)}
            >
              {t("Réessayer")}
            </Button>
          </div>
        ) : visible.length === 0 ? (
          <div className="p-8 text-center">
            <p className="text-sm font-medium">{t("Aucune version trouvée")}</p>
            <p className="mt-1 text-xs text-subtle">
              {t("Essaie un autre identifiant ou active les snapshots.")}
            </p>
          </div>
        ) : (
          <div className="divide-y divide-line">
            {visible.map((version) => {
              const installed = isInstalled(version.id);
              const current = isCurrent(version.id);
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
                      {formatDate(version.releaseTime, { dateStyle: "medium" })}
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
                    {t(typeLabels[version.type] ?? version.type)}
                  </Badge>
                  {current && (
                    <Badge variant="accent">
                      <CheckCircle2 className="h-3 w-3" />
                      {t("Sélectionnée")}
                    </Badge>
                  )}
                  {installed ? (
                    <Badge variant="success">
                      <CheckCircle2 className="h-3 w-3" />
                      {t("Installée")}
                    </Badge>
                  ) : (
                    <Badge variant="outline">{t("Non installée")}</Badge>
                  )}
                  <div className="ml-auto flex items-center gap-1.5">
                    {installed && !current && (
                      <Button
                        size="sm"
                        variant="secondary"
                        disabled={
                          hasActiveJob || busyVersion !== null || loaderBusy
                        }
                        onClick={() => void selectVersion(version)}
                      >
                        {t("Sélectionner")}
                      </Button>
                    )}
                    <Button
                      size="sm"
                      variant={installed ? "ghost" : "primary"}
                      disabled={
                        busy ||
                        !canInstall ||
                        hasActiveInstall ||
                        busyVersion !== null ||
                        loaderBusy
                      }
                      onClick={() => void install(version)}
                    >
                      {busy ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : (
                        <Download className="h-3.5 w-3.5" />
                      )}
                      {busy
                        ? t("Installation…")
                        : installed
                          ? t("Réinstaller")
                          : t("Installer")}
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
              {t("Afficher plus de versions")}
            </Button>
          </div>
        )}
      </Card>
    </motion.div>
  );
}
