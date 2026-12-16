import { useEffect, useRef, useState } from "react";
import {
  CircleAlert,
  Loader2,
  Package,
  PackageOpen,
  RefreshCw,
  Search,
  ShieldCheck,
  Trash2,
  TrendingUp,
} from "lucide-react";
import { motion } from "motion/react";
import {
  addToSet,
  formatBytes,
  mergeHits,
  ProjectResultRow,
  removeFromSet,
} from "../../components/modrinth/ProjectResultRow";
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
import { Input } from "../../components/ui/Input";
import { errorMessage, isTauri } from "../../lib/ipc";
import {
  modpacksIpc,
  type InstalledModpack,
  type ModSearchHit,
} from "../../lib/ipcMods";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels, type LoaderKind } from "../../types";

function plural(count: number, singular: string, pluralForm: string): string {
  return count > 1 ? pluralForm : singular;
}

export function ModpacksPage() {
  const activeProfile = useAppStore((state) => state.activeProfile);
  const push = useToastStore((state) => state.push);
  const jobs = useJobsStore((state) => state.jobs);
  const jobsActive = Object.keys(jobs).length > 0;

  const [query, setQuery] = useState("");
  const [submittedQuery, setSubmittedQuery] = useState("");
  const [hits, setHits] = useState<ModSearchHit[]>([]);
  const [total, setTotal] = useState(0);
  const [nextOffset, setNextOffset] = useState(0);
  const [hasMore, setHasMore] = useState(false);
  const [loading, setLoading] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const requestSeq = useRef(0);

  const [installed, setInstalled] = useState<InstalledModpack | null>(null);
  const [installedLoading, setInstalledLoading] = useState(false);
  const [installedError, setInstalledError] = useState<string | null>(null);
  const installedSeq = useRef(0);
  const [installingProjects, setInstallingProjects] = useState<Set<string>>(
    new Set(),
  );
  const [removing, setRemoving] = useState(false);
  const [pendingRemoval, setPendingRemoval] = useState(false);

  const activeProfileId = activeProfile?.id ?? null;
  const supported = activeProfile ? activeProfile.loader !== "vanilla" : false;
  const mutationBusy = installingProjects.size > 0 || removing;

  // Changement de version : on vide l'état précédent et on ignore les
  // réponses tardives grâce à un numéro de séquence.
  useEffect(() => {
    installedSeq.current += 1;
    const seq = installedSeq.current;
    setInstalled(null);
    setInstalledError(null);
    setInstalledLoading(false);
    setInstallingProjects(new Set());
    setRemoving(false);
    setPendingRemoval(false);
    if (!activeProfileId) return;
    setInstalledLoading(true);
    modpacksIpc
      .getInstalled(activeProfileId)
      .then((entry) => {
        if (installedSeq.current === seq) setInstalled(entry);
      })
      .catch((err: unknown) => {
        if (installedSeq.current === seq) {
          setInstalledError(errorMessage(err));
        }
      })
      .finally(() => {
        if (installedSeq.current === seq) setInstalledLoading(false);
      });
  }, [activeProfileId]);

  const featuredKey =
    activeProfile && supported
      ? `${activeProfile.id}|${activeProfile.mcVersion}|${activeProfile.loader}`
      : null;

  // Sans recherche, l'onglet met en avant les modpacks les plus téléchargés
  // de Modrinth compatibles avec la version et le loader sélectionnés.
  useEffect(() => {
    requestSeq.current += 1;
    const seq = requestSeq.current;
    setHits([]);
    setTotal(0);
    setNextOffset(0);
    setHasMore(false);
    setError(null);
    setSubmittedQuery("");
    setQuery("");
    setLoadingMore(false);
    if (!featuredKey || !activeProfile) {
      setLoading(false);
      return;
    }
    setLoading(true);
    modpacksIpc
      .search("", activeProfile.mcVersion, activeProfile.loader, 0)
      .then((result) => {
        if (seq !== requestSeq.current) return;
        const unique = mergeHits([], result.hits);
        setHits(unique);
        setTotal(result.totalHits);
        setNextOffset(result.hits.length);
        setHasMore(result.hits.length > 0 && result.hits.length < result.totalHits);
      })
      .catch((err: unknown) => {
        if (seq === requestSeq.current) setError(errorMessage(err));
      })
      .finally(() => {
        if (seq === requestSeq.current) setLoading(false);
      });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [featuredKey]);

  async function search(offset = 0, rawQuery = query) {
    if (!activeProfile || !supported) return;
    const profile = activeProfile;
    const text = rawQuery.trim();
    const seq = offset === 0 ? ++requestSeq.current : requestSeq.current;
    if (offset === 0) {
      setLoading(true);
      setLoadingMore(false);
      setError(null);
    } else {
      setLoadingMore(true);
    }
    try {
      const result = await modpacksIpc.search(
        text,
        profile.mcVersion,
        profile.loader,
        offset,
      );
      if (seq !== requestSeq.current) return;
      if (useAppStore.getState().activeProfile?.id !== profile.id) return;
      setTotal(result.totalHits);
      if (offset === 0) {
        setSubmittedQuery(text);
        setHits(mergeHits([], result.hits));
      } else {
        setHits((current) => mergeHits(current, result.hits));
      }
      const newOffset = offset + result.hits.length;
      setNextOffset(newOffset);
      setHasMore(result.hits.length > 0 && newOffset < result.totalHits);
    } catch (err) {
      if (seq === requestSeq.current) setError(errorMessage(err));
    } finally {
      if (seq === requestSeq.current) {
        setLoading(false);
        setLoadingMore(false);
      }
    }
  }

  async function refreshInstalled(profileIdArg?: string) {
    const profileId = profileIdArg ?? useAppStore.getState().activeProfile?.id;
    if (!profileId) return;
    const seq = ++installedSeq.current;
    try {
      const entry = await modpacksIpc.getInstalled(profileId);
      if (installedSeq.current !== seq) return;
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      setInstalled(entry);
      setInstalledError(null);
    } catch (err) {
      if (installedSeq.current !== seq) return;
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      setInstalledError(errorMessage(err));
    }
  }

  async function install(hit: ModSearchHit) {
    if (!activeProfile || jobsActive || mutationBusy) return;
    const profileId = activeProfile.id;
    setInstallingProjects((current) => addToSet(current, hit.projectId));
    try {
      const report = await modpacksIpc.install(profileId, hit.projectId);
      const parts = [
        `${report.downloadedFiles} ${plural(report.downloadedFiles, "fichier téléchargé et vérifié", "fichiers téléchargés et vérifiés")}`,
      ];
      if (report.overrideFiles > 0) {
        parts.push(
          `${report.overrideFiles} ${plural(report.overrideFiles, "override appliqué", "overrides appliqués")}`,
        );
      }
      if (report.skippedFiles > 0) {
        parts.push(
          `${report.skippedFiles} ${plural(report.skippedFiles, "fichier ignoré", "fichiers ignorés")} (non pris en charge côté client)`,
        );
      }
      push({
        tone: "success",
        title: `${report.installed.name} installé`,
        message: `${parts.join(", ")}.`,
      });
      for (const warning of report.warnings) {
        push({
          tone: "info",
          title: "Avertissement du modpack",
          message: warning,
        });
      }
      await refreshInstalled(profileId);
    } catch (err) {
      push({
        tone: "error",
        title: "Installation impossible",
        message: errorMessage(err),
      });
      // Le manifeste a pu changer avant l'échec : on relit l'état réel.
      await refreshInstalled(profileId);
    } finally {
      setInstallingProjects((current) => removeFromSet(current, hit.projectId));
    }
  }

  async function remove() {
    if (!activeProfile || jobsActive || mutationBusy) return;
    const profileId = activeProfile.id;
    setRemoving(true);
    try {
      const report = await modpacksIpc.remove(profileId);
      if (report.removed) {
        const parts = [
          `${report.removedFiles} ${plural(report.removedFiles, "fichier retiré", "fichiers retirés")}`,
        ];
        if (report.keptFiles > 0) {
          parts.push(
            `${report.keptFiles} ${plural(report.keptFiles, "fichier modifié conservé", "fichiers modifiés conservés")}`,
          );
        }
        push({
          tone: "success",
          title: `${installed?.name ?? "Modpack"} supprimé`,
          message: `${parts.join(", ")}.`,
        });
      } else {
        push({
          tone: "info",
          title: "Modpack déjà retiré",
          message: "Aucun modpack n'est suivi par Éclat pour cette version.",
        });
      }
      setPendingRemoval(false);
      await refreshInstalled(profileId);
    } catch (err) {
      push({
        tone: "error",
        title: "Suppression impossible",
        message: errorMessage(err),
      });
    } finally {
      setRemoving(false);
    }
  }

  const loaderLabel = activeProfile
    ? loaderLabels[activeProfile.loader]
    : "—";
  const installedLoaderLabel = installed
    ? (loaderLabels[installed.loader as LoaderKind] ?? installed.loader)
    : "";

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
              Modpacks
            </h1>
            <Badge variant="accent">Modrinth</Badge>
            <Badge variant="outline">.mrpack</Badge>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Modpacks réels sur Modrinth. Sans recherche, les plus téléchargés
            pour ta version s'affichent. Le fichier .mrpack et chaque fichier
            déclaré sont vérifiés par SHA-1, les overrides sont appliqués dans
            l'ordre prévu et le tout est installé dans la version sélectionnée.
            Un seul modpack est suivi par version.
          </p>
        </div>
      </header>

      {!activeProfile && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Aucune version sélectionnée. Choisis une version dans l'onglet
            Versions pour installer un modpack.
          </p>
        </Card>
      )}

      {activeProfile && !supported && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            La version sélectionnée utilise {loaderLabel}. Un modpack demande un
            loader : Fabric, Quilt, Forge ou NeoForge. Choisis une version avec
            un loader dans l'onglet Versions pour installer un modpack.
          </p>
        </Card>
      )}

      {activeProfile && jobsActive && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Une partie, une installation ou un téléchargement est en cours.
            Attends la fin avant d'installer ou de supprimer un modpack.
          </p>
        </Card>
      )}

      {activeProfile && (
        <Card className="flex flex-wrap items-center gap-x-6 gap-y-2 p-4">
          <div>
            <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
              Version sélectionnée
            </p>
            <p className="mt-1 text-[13px] font-medium text-text">
              {activeProfile.mcVersion}
            </p>
          </div>
          <div className="flex flex-wrap gap-1.5">
            <Badge>{loaderLabel}</Badge>
            <Badge variant={supported ? "success" : "warning"}>
              {supported ? "Modpack possible" : "Modpack indisponible"}
            </Badge>
            {activeProfile.loaderVersion && (
              <Badge variant="outline">
                Loader {activeProfile.loaderVersion}
              </Badge>
            )}
          </div>
          <p className="ml-auto text-[11.5px] text-subtle">
            Manifeste : instances/{activeProfile.id}/.eclat-modpacks.json
          </p>
        </Card>
      )}

      {!isTauri && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Aperçu navigateur : la recherche interroge la vraie API Modrinth.
            L'installation et la suppression réelles nécessitent l'application
            Windows.
          </p>
        </Card>
      )}

      <Card className="p-5">
        <form
          className="flex flex-wrap items-center gap-2"
          onSubmit={(event) => {
            event.preventDefault();
            void search(0, query);
          }}
        >
          <div className="relative min-w-[220px] flex-1">
            <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-subtle" />
            <Input
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Fabulously Optimized, Simply Optimized, Prominence…"
              className="pl-9"
              disabled={!activeProfile || !supported || loading}
              aria-label="Rechercher un modpack sur Modrinth"
            />
          </div>
          <Button
            type="submit"
            variant="primary"
            disabled={!activeProfile || !supported || loading}
          >
            {loading ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <Search className="h-4 w-4" />
            )}
            Chercher
          </Button>
        </form>

        <p className="mt-3 text-[11.5px] leading-relaxed text-subtle">
          Filtres appliqués automatiquement : version{" "}
          {activeProfile?.mcVersion ?? "—"}, chargeur {loaderLabel}, type
          modpack. Laisse le champ vide puis clique sur Chercher pour revenir
          aux modpacks les plus téléchargés. Rien n'est inventé : tout vient de
          Modrinth.
        </p>

        {error && (
          <div
            role="alert"
            className="mt-4 flex items-start gap-2 rounded-xl border border-danger/20 bg-danger/10 p-3 text-[12px] leading-relaxed text-danger"
          >
            <CircleAlert className="mt-0.5 h-4 w-4 shrink-0" />
            <span>{error}</span>
          </div>
        )}

        {loading && hits.length === 0 && (
          <div className="mt-4 flex items-center justify-center gap-2 rounded-xl border border-dashed border-line px-4 py-8 text-xs text-muted">
            <Loader2 className="h-4 w-4 animate-spin text-accent" />
            Chargement des modpacks pour Minecraft{" "}
            {activeProfile?.mcVersion ?? "—"} · {loaderLabel}…
          </div>
        )}

        {hits.length > 0 && (
          <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-bg/35 px-3.5 py-3">
            <div className="flex items-start gap-2.5">
              <span className="grid h-8 w-8 shrink-0 place-items-center rounded-lg border border-accent/20 bg-accent-soft text-accent">
                {submittedQuery ? (
                  <Search className="h-4 w-4" />
                ) : (
                  <TrendingUp className="h-4 w-4" />
                )}
              </span>
              <div>
                <p className="text-[13px] font-medium text-text">
                  {submittedQuery
                    ? `Résultats pour « ${submittedQuery} »`
                    : "Les modpacks les plus téléchargés"}
                </p>
                <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                  {total} modpack{total > 1 ? "s" : ""} compatible
                  {total > 1 ? "s" : ""} avec Minecraft{" "}
                  {activeProfile?.mcVersion ?? "—"} · {loaderLabel}
                  {submittedQuery
                    ? ""
                    : " · classés par téléchargements sur Modrinth"}
                </p>
              </div>
            </div>
            <Button
              size="sm"
              variant="ghost"
              onClick={() => void search(0, submittedQuery)}
              disabled={loading}
            >
              <RefreshCw
                className={loading ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"}
              />
              Actualiser
            </Button>
          </div>
        )}

        {hits.length === 0 && !loading && !error && featuredKey && (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <PackageOpen className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">Aucun modpack trouvé</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              Aucun modpack n'est publié pour Minecraft{" "}
              {activeProfile?.mcVersion ?? "—"} avec {loaderLabel}. Essaie une
              autre version de Minecraft ou un autre loader.
            </p>
          </div>
        )}

        {hits.length === 0 && !loading && !error && !featuredKey && (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <PackageOpen className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">Aucun résultat affiché</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {activeProfile
                ? "Choisis une version avec un loader (Fabric, Quilt, Forge ou NeoForge) dans l'onglet Versions pour voir les modpacks les plus téléchargés."
                : "Choisis une version dans l'onglet Versions pour voir les modpacks les plus téléchargés."}
            </p>
          </div>
        )}

        <div className="mt-4 space-y-2">
          {hits.map((hit) => {
            const isInstalled = installed?.projectId === hit.projectId;
            const otherInstalled =
              installed !== null && installed.projectId !== hit.projectId;
            const disabledHint = !isTauri
              ? "L'installation réelle nécessite l'application Windows."
              : otherInstalled
                ? `Un autre modpack (${installed.name}) est déjà installé dans cette version. Supprime-le avant d'en installer un autre.`
                : undefined;
            return (
              <ProjectResultRow
                key={hit.projectId}
                hit={hit}
                installed={isInstalled}
                busy={installingProjects.has(hit.projectId)}
                disabled={
                  !isTauri || jobsActive || mutationBusy || otherInstalled
                }
                disabledHint={disabledHint}
                onInstall={() => void install(hit)}
                fallbackIcon={Package}
              />
            );
          })}
        </div>

        {hits.length > 0 && hasMore && (
          <div className="mt-4 flex justify-center">
            <Button
              variant="secondary"
              size="sm"
              disabled={loading || loadingMore}
              onClick={() => void search(nextOffset, submittedQuery)}
            >
              {loadingMore && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
              Voir plus
            </Button>
          </div>
        )}
      </Card>

      <Card className="p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="font-display text-base font-semibold">
              Modpack installé
            </h2>
            <p className="mt-1 text-xs text-muted">
              {!activeProfile
                ? "Aucune version sélectionnée."
                : installedLoading
                  ? "Lecture du manifeste du modpack…"
                  : installed === null
                    ? "Aucun modpack suivi par Éclat pour cette version."
                    : `${installed.name} ${installed.versionNumber} · ${installed.files.length} ${plural(installed.files.length, "fichier suivi", "fichiers suivis")} · ${formatBytes(installed.sizeBytes)}`}
            </p>
          </div>
          <Button
            size="sm"
            variant="ghost"
            onClick={() => void refreshInstalled()}
            disabled={!activeProfile || installedLoading || mutationBusy || jobsActive}
          >
            <RefreshCw
              className={
                installedLoading ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"
              }
            />
            Vérifier
          </Button>
        </div>

        {installedError && (
          <div
            role="alert"
            className="mt-3 flex items-start gap-2 rounded-xl border border-danger/20 bg-danger/10 p-3 text-[12px] leading-relaxed text-danger"
          >
            <CircleAlert className="mt-0.5 h-4 w-4 shrink-0" />
            <span>{installedError}</span>
          </div>
        )}

        {!activeProfile ? (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
            <Package className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">
              Aucune version sélectionnée
            </p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              Choisis une version dans l'onglet Versions pour installer un
              modpack.
            </p>
          </div>
        ) : installedLoading ? (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
            <Loader2 className="h-5 w-5 animate-spin text-accent" />
            <p className="mt-3 text-sm font-medium">
              Chargement du modpack installé…
            </p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              Le manifeste arrive dès que l'instance a été lue.
            </p>
          </div>
        ) : installed === null ? (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
            <Package className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">
              Aucun modpack installé
            </p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {supported
                ? "Cherche un modpack ci-dessus. Ses fichiers vérifiés et ses overrides seront installés dans la version sélectionnée."
                : "Choisis une version avec un loader (Fabric, Quilt, Forge ou NeoForge) pour pouvoir installer un modpack."}
            </p>
          </div>
        ) : (
          <div className="mt-4 rounded-xl border border-line bg-bg/35 p-3">
            <div className="flex flex-wrap items-center gap-3">
              <div className="grid h-10 w-10 shrink-0 place-items-center rounded-lg border border-accent/20 bg-accent-soft text-accent">
                <Package className="h-5 w-5" />
              </div>
              <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center gap-2">
                  <p className="truncate text-[13.5px] font-medium">
                    {installed.name}
                  </p>
                  <Badge variant="success">Installé</Badge>
                  <Badge variant="outline">{installed.versionNumber}</Badge>
                </div>
                <p className="mt-0.5 text-[11.5px] text-subtle">
                  Minecraft {installed.gameVersion} · {installedLoaderLabel}
                  {installed.loaderVersion ? ` ${installed.loaderVersion}` : ""}{" "}
                  · {installed.files.length}{" "}
                  {plural(installed.files.length, "fichier", "fichiers")} ·{" "}
                  {formatBytes(installed.sizeBytes)}
                </p>
                <p className="mt-0.5 truncate font-mono text-[11px] text-subtle">
                  {installed.filename}
                </p>
              </div>
              <Button
                size="sm"
                variant="danger"
                disabled={jobsActive || mutationBusy}
                onClick={() => setPendingRemoval(true)}
                title="Supprimer ce modpack de la version"
                aria-label={`Supprimer ${installed.name}`}
              >
                {removing ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <Trash2 className="h-3.5 w-3.5" />
                )}
                Supprimer
              </Button>
            </div>

            <details className="mt-3 rounded-lg border border-line bg-panel/40 p-3">
              <summary className="cursor-pointer list-none text-[11.5px] font-medium text-muted">
                <span className="inline-flex items-center gap-1.5">
                  <ShieldCheck className="h-3.5 w-3.5 text-accent" />
                  Voir les {installed.files.length}{" "}
                  {plural(installed.files.length, "fichier suivi", "fichiers suivis")}
                </span>
              </summary>
              <ul className="mt-2 max-h-64 space-y-1 overflow-y-auto pr-1">
                {installed.files.map((file) => (
                  <li
                    key={file.path}
                    className="flex items-center gap-2 rounded-md px-1.5 py-1 text-[11px] hover:bg-white/[0.03]"
                  >
                    <span className="min-w-0 flex-1 truncate font-mono text-muted">
                      {file.path}
                    </span>
                    <Badge variant="outline">
                      {file.source === "override" ? "Override" : "Téléchargé"}
                    </Badge>
                    <span className="w-14 shrink-0 text-right text-subtle">
                      {formatBytes(file.sizeBytes)}
                    </span>
                  </li>
                ))}
              </ul>
            </details>
          </div>
        )}
      </Card>

      <Dialog
        open={pendingRemoval}
        onOpenChange={(open) => {
          if (!open && !mutationBusy) setPendingRemoval(false);
        }}
      >
        <DialogContent>
          <Badge variant="danger">Suppression</Badge>
          <DialogTitle className="mt-3 font-display text-xl font-semibold">
            Supprimer ce modpack ?
          </DialogTitle>
          <DialogDescription className="mt-2 text-sm leading-relaxed">
            Les fichiers ajoutés par {installed?.name ?? "ce modpack"} seront
            retirés de la version s'ils n'ont pas été modifiés. Les fichiers que
            tu as modifiés seront conservés. Le manifeste du modpack sera
            effacé. Cette action ne peut pas être annulée.
          </DialogDescription>
          <DialogActions>
            <DialogClose asChild>
              <Button variant="ghost" disabled={mutationBusy}>
                Annuler
              </Button>
            </DialogClose>
            <Button
              variant="danger"
              onClick={() => void remove()}
              disabled={mutationBusy || jobsActive}
            >
              {removing && <Loader2 className="h-4 w-4 animate-spin" />}
              Supprimer
            </Button>
          </DialogActions>
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
