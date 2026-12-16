import { useEffect, useMemo, useRef, useState } from "react";
import {
  CircleAlert,
  Download,
  Loader2,
  PackageOpen,
  Puzzle,
  RefreshCw,
  Search,
  Trash2,
  TrendingUp,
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
import { Input } from "../../components/ui/Input";
import { errorMessage, isTauri } from "../../lib/ipc";
import {
  modsIpc,
  type InstalledMod,
  type ModSearchHit,
} from "../../lib/ipcMods";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels, type LoaderKind } from "../../types";

const supportedLoaders: LoaderKind[] = ["fabric", "quilt", "forge", "neoforge"];

const ICON_HOSTS = new Set(["cdn.modrinth.com", "cdn-raw.modrinth.com"]);

function formatDownloads(value: number): string {
  return new Intl.NumberFormat("fr-FR", {
    notation: "compact",
    maximumFractionDigits: 1,
  }).format(value);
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

function safeIconUrl(value: string | null): string | null {
  if (!value) return null;
  try {
    const url = new URL(value);
    if (url.protocol === "https:" && ICON_HOSTS.has(url.hostname)) {
      return url.toString();
    }
  } catch {
    // URL invalide : l'icône de secours est utilisée.
  }
  return null;
}

function mergeHits(current: ModSearchHit[], incoming: ModSearchHit[]): ModSearchHit[] {
  const seen = new Set(current.map((hit) => hit.projectId));
  const merged = [...current];
  for (const hit of incoming) {
    if (!hit.projectId || seen.has(hit.projectId)) continue;
    seen.add(hit.projectId);
    merged.push(hit);
  }
  return merged;
}

function addToSet(set: Set<string>, value: string): Set<string> {
  const next = new Set(set);
  next.add(value);
  return next;
}

function removeFromSet(set: Set<string>, value: string): Set<string> {
  const next = new Set(set);
  next.delete(value);
  return next;
}

function ModIcon({ url, title }: { url: string | null; title: string }) {
  const [failed, setFailed] = useState(false);
  const safeUrl = safeIconUrl(url);
  useEffect(() => {
    setFailed(false);
  }, [safeUrl]);
  if (!safeUrl || failed) {
    return (
      <div className="grid h-11 w-11 shrink-0 place-items-center rounded-lg border border-line bg-panel text-subtle">
        <Puzzle className="h-5 w-5" />
      </div>
    );
  }
  return (
    <img
      src={safeUrl}
      alt={`Icône de ${title}`}
      loading="lazy"
      referrerPolicy="no-referrer"
      onError={() => setFailed(true)}
      className="h-11 w-11 shrink-0 rounded-lg border border-line bg-panel-strong object-cover"
    />
  );
}

function ResultRow({
  hit,
  installed,
  busy,
  disabled,
  onInstall,
}: {
  hit: ModSearchHit;
  installed: boolean;
  busy: boolean;
  disabled: boolean;
  onInstall: () => void;
}) {
  return (
    <div className="flex flex-wrap items-start gap-3 rounded-xl border border-line bg-bg/35 p-3 transition-all duration-200 hover:-translate-y-0.5 hover:border-line-strong hover:bg-panel/60">
      <ModIcon url={hit.iconUrl} title={hit.title} />

      <div className="min-w-0 flex-1">
        <div className="flex flex-wrap items-center gap-2">
          <p className="truncate text-[13.5px] font-medium text-text">
            {hit.title}
          </p>
          {installed && <Badge variant="success">Installé</Badge>}
        </div>
        <p className="mt-0.5 text-[11.5px] text-subtle">
          {hit.author || "Auteur inconnu"}
          {hit.downloads > 0 && ` · ${formatDownloads(hit.downloads)} téléchargements`}
        </p>
        <p className="mt-1 line-clamp-2 text-[12px] leading-relaxed text-muted">
          {hit.description || "Aucune description fournie."}
        </p>
        {hit.categories.length > 0 && (
          <div className="mt-2 flex flex-wrap gap-1.5">
            {hit.categories.slice(0, 4).map((category) => (
              <Badge key={category} variant="outline">
                {category}
              </Badge>
            ))}
          </div>
        )}
      </div>

      <Button
        size="sm"
        variant={installed ? "secondary" : "primary"}
        disabled={disabled || busy}
        onClick={onInstall}
        aria-label={installed ? `Réinstaller ${hit.title}` : `Installer ${hit.title}`}
        className="shrink-0"
      >
        {busy ? (
          <Loader2 className="h-3.5 w-3.5 animate-spin" />
        ) : (
          <Download className="h-3.5 w-3.5" />
        )}
        {busy ? "Installation" : installed ? "Réinstaller" : "Installer"}
      </Button>
    </div>
  );
}

export function ModsPage() {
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

  const [installed, setInstalled] = useState<InstalledMod[]>([]);
  const [installedLoading, setInstalledLoading] = useState(false);
  const [installedError, setInstalledError] = useState<string | null>(null);
  const installedSeq = useRef(0);
  const [busyProjects, setBusyProjects] = useState<Set<string>>(new Set());
  const [removingProjects, setRemovingProjects] = useState<Set<string>>(new Set());
  const [pendingRemoval, setPendingRemoval] = useState<InstalledMod | null>(null);

  const activeProfileId = activeProfile?.id ?? null;
  const supported = activeProfile
    ? supportedLoaders.includes(activeProfile.loader)
    : false;
  const mutationBusy = busyProjects.size > 0 || removingProjects.size > 0;

  const installedIds = useMemo(
    () => new Set(installed.map((mod) => mod.projectId)),
    [installed],
  );

  // Changement de profil : on vide immédiatement l'ancienne liste et on ignore
  // toute réponse d'une requête précédente grâce à un numéro de séquence.
  useEffect(() => {
    installedSeq.current += 1;
    const seq = installedSeq.current;
    setInstalled([]);
    setInstalledError(null);
    setInstalledLoading(false);
    setBusyProjects(new Set());
    setRemovingProjects(new Set());
    setPendingRemoval(null);
    if (!activeProfileId) return;
    setInstalledLoading(true);
    modsIpc
      .listInstalled(activeProfileId)
      .then((entries) => {
        if (installedSeq.current === seq) setInstalled(entries);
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

  // Sans recherche, l'onglet met en avant les mods les plus téléchargés de
  // Modrinth compatibles avec le profil actif.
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
    modsIpc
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
      setError(null);
    } else {
      setLoadingMore(true);
    }
    try {
      const result = await modsIpc.search(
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
      const entries = await modsIpc.listInstalled(profileId);
      if (installedSeq.current !== seq) return;
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      setInstalled(entries);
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
    setBusyProjects((current) => addToSet(current, hit.projectId));
    try {
      const report = await modsIpc.install(profileId, hit.projectId);
      const extra = report.dependencies.length;
      push({
        tone: report.unresolved.length > 0 ? "info" : "success",
        title: `${report.installed.name} installé`,
        message:
          extra > 0
            ? `${extra} dépendance${extra > 1 ? "s" : ""} requise${extra > 1 ? "s" : ""} installée${extra > 1 ? "s" : ""}.`
            : "Le fichier est vérifié et placé dans le dossier mods du profil.",
      });
      if (report.unresolved.length > 0) {
        push({
          tone: "error",
          title: "Dépendances incomplètes",
          message: report.unresolved.join(" · "),
        });
      }
      await refreshInstalled(profileId);
    } catch (err) {
      push({
        tone: "error",
        title: "Installation impossible",
        message: errorMessage(err),
      });
      // Une dépendance ou un fichier a pu être installé avant l'échec :
      // on relit le manifeste pour afficher l'état réel.
      await refreshInstalled(profileId);
    } finally {
      setBusyProjects((current) => removeFromSet(current, hit.projectId));
    }
  }

  async function remove(mod: InstalledMod) {
    if (!activeProfile || jobsActive || mutationBusy) return;
    const profileId = activeProfile.id;
    setRemovingProjects((current) => addToSet(current, mod.projectId));
    try {
      const removed = await modsIpc.remove(profileId, mod.projectId);
      if (removed) {
        push({
          tone: "success",
          title: `${mod.name} supprimé`,
          message: mod.present
            ? "Le fichier a été retiré du dossier mods."
            : "Le fichier était déjà absent. L'entrée a été retirée.",
        });
      } else {
        push({
          tone: "info",
          title: "Mod déjà retiré",
          message: `${mod.name} ne figure plus dans la liste des mods suivis.`,
        });
     }
      setPendingRemoval(null);
      await refreshInstalled(profileId);
    } catch (err) {
      push({
        tone: "error",
        title: "Suppression impossible",
        message: errorMessage(err),
      });
    } finally {
      setRemovingProjects((current) => removeFromSet(current, mod.projectId));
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
              Mods
            </h1>
            <Badge variant="accent">Modrinth</Badge>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Mods réels sur Modrinth. Sans recherche, les plus téléchargés pour
            ton profil s'affichent. Chaque fichier est vérifié par SHA-1, les
            dépendances requises sont installées et le dossier mods du profil
            reste suivi par Éclat.
          </p>
        </div>
      </header>

      {!activeProfile && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Aucun profil actif. Crée un profil dans l'onglet Profils pour
            installer des mods.
          </p>
        </Card>
      )}

      {activeProfile && !supported && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Le profil « {activeProfile.name} » utilise{" "}
            {loaderLabels[activeProfile.loader]}. Les mods demandent un profil
            avec un loader : Fabric, Quilt, Forge ou NeoForge. Crée ou active un
            autre profil pour installer des mods.
          </p>
        </Card>
      )}

      {activeProfile && jobsActive && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Une partie ou une installation est en cours. Attends la fin avant
            d'installer ou de supprimer un mod.
          </p>
        </Card>
      )}

      {activeProfile && (
        <Card className="flex flex-wrap items-center gap-x-6 gap-y-2 p-4">
          <div>
            <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
              Profil actif
            </p>
            <p className="mt-1 text-[13px] font-medium text-text">
              {activeProfile.name}
            </p>
          </div>
          <div className="flex flex-wrap gap-1.5">
            <Badge>{activeProfile.mcVersion}</Badge>
            <Badge>{loaderLabels[activeProfile.loader]}</Badge>
            <Badge variant={supported ? "success" : "warning"}>
              {supported ? "Mods possibles" : "Mods indisponibles"}
            </Badge>
          </div>
          <p className="ml-auto text-[11.5px] text-subtle">
            Dossier : instances/{activeProfile.id}/mods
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
              placeholder="Sodium, Iris, Lithium…"
              className="pl-9"
              disabled={!activeProfile || !supported || loading}
              aria-label="Rechercher un mod sur Modrinth"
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
          {activeProfile?.mcVersion ?? "—"}, chargeur{" "}
          {activeProfile ? loaderLabels[activeProfile.loader] : "—"}, type mod.
          Laisse le champ vide puis clique sur Chercher pour revenir aux mods
          les plus téléchargés. Rien n'est inventé : tout vient de Modrinth.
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
            Chargement des mods pour Minecraft {activeProfile?.mcVersion} ·{" "}
            {activeProfile ? loaderLabels[activeProfile.loader] : ""}…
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
                    : "Les mods les plus téléchargés"}
                </p>
                <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                  {total} mod{total > 1 ? "s" : ""} compatible
                  {total > 1 ? "s" : ""} avec Minecraft{" "}
                  {activeProfile?.mcVersion} ·{" "}
                  {activeProfile ? loaderLabels[activeProfile.loader] : ""}
                  {submittedQuery ? "" : " · classés par téléchargements sur Modrinth"}
                </p>
              </div>
            </div>
            <Button
              size="sm"
              variant="ghost"
              onClick={() => void search(0, submittedQuery)}
              disabled={loading}
            >
              <RefreshCw className={loading ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"} />
              Actualiser
            </Button>
          </div>
        )}

        {hits.length === 0 && !loading && !error && featuredKey && (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <PackageOpen className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">Aucun mod trouvé</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              Aucun mod n'est publié pour cette version et ce chargeur. Essaie
              une autre version de Minecraft ou un autre loader.
            </p>
          </div>
        )}

        {hits.length === 0 && !loading && !error && !featuredKey && (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <PackageOpen className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">Aucun résultat affiché</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              Active un profil avec un loader (Fabric, Quilt, Forge ou NeoForge)
              pour voir les mods les plus téléchargés.
            </p>
          </div>
        )}

        <div className="mt-4 space-y-2">
          {hits.map((hit) => (
            <ResultRow
              key={hit.projectId}
              hit={hit}
              installed={installedIds.has(hit.projectId)}
              busy={busyProjects.has(hit.projectId)}
              disabled={!supported || !isTauri || jobsActive || mutationBusy}
              onInstall={() => void install(hit)}
            />
          ))}
        </div>

        {hits.length > 0 && hasMore && (
          <div className="mt-4 flex justify-center">
            <Button
              variant="secondary"
              size="sm"
              disabled={loadingMore}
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
              Mods installés
            </h2>
            <p className="mt-1 text-xs text-muted">
              {!activeProfile
                ? "Aucun profil actif."
                : installedLoading
                  ? "Lecture du dossier mods…"
                  : installed.length === 0
                    ? "Aucun mod suivi par Éclat pour ce profil."
                    : `${installed.length} mod${installed.length > 1 ? "s" : ""} suivi${installed.length > 1 ? "s" : ""}.`}
            </p>
          </div>
          <Button
            size="sm"
            variant="ghost"
            onClick={() => void refreshInstalled()}
            disabled={!activeProfile || installedLoading || mutationBusy || jobsActive}
          >
            <RefreshCw
              className={installedLoading ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"}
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

        {installed.length === 0 ? (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
            <Puzzle className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">
              {!activeProfile
                ? "Aucun profil actif"
                : !supported
                  ? "Ce profil n'accepte pas de mods"
                  : installedLoading
                    ? "Chargement des mods installés…"
                    : "Aucun mod installé"}
            </p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {!activeProfile
                ? "Crée ou active un profil dans l'onglet Profils pour installer des mods."
                : !supported
                  ? "Choisis un profil Fabric, Quilt, Forge ou NeoForge pour installer des mods."
                  : installedLoading
                    ? "La liste arrive dès que le dossier mods a été lu."
                    : "Cherche un mod ci-dessus. Il sera placé dans le dossier mods de l'instance active."}
            </p>
          </div>
        ) : (
          <div className="mt-4 space-y-2">
            {installed.map((mod) => (
              <div
                key={mod.projectId}
                className="flex flex-wrap items-center gap-3 rounded-xl border border-line bg-bg/35 p-3"
              >
                <div className="grid h-9 w-9 shrink-0 place-items-center rounded-lg border border-line bg-panel text-subtle">
                  <Puzzle className="h-4 w-4" />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="truncate text-[13px] font-medium">{mod.name}</p>
                    {!mod.present && (
                      <Badge variant="danger">Fichier manquant</Badge>
                    )}
                  </div>
                  <p className="mt-0.5 truncate font-mono text-[11px] text-subtle">
                    {mod.filename}
                  </p>
                </div>
                <div className="flex flex-wrap items-center gap-1.5">
                  <Badge variant="outline">{mod.loader}</Badge>
                  <Badge variant="outline">{formatBytes(mod.sizeBytes)}</Badge>
                </div>
                <Button
                  size="sm"
                  variant="danger"
                  disabled={
                    jobsActive ||
                    mutationBusy ||
                    removingProjects.has(mod.projectId)
                  }
                  onClick={() => setPendingRemoval(mod)}
                  title="Supprimer ce mod et son fichier"
                  aria-label={`Supprimer ${mod.name}`}
                >
                  {removingProjects.has(mod.projectId) ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  ) : (
                    <Trash2 className="h-3.5 w-3.5" />
                  )}
                  Supprimer
                </Button>
              </div>
            ))}
          </div>
        )}
      </Card>

      <Dialog
        open={pendingRemoval !== null}
        onOpenChange={(open) => {
          if (!open && !mutationBusy) setPendingRemoval(null);
        }}
      >
        <DialogContent>
          <Badge variant="danger">Suppression</Badge>
          <DialogTitle className="mt-3 font-display text-xl font-semibold">
            Supprimer ce mod ?
          </DialogTitle>
          <DialogDescription className="mt-2 text-sm leading-relaxed">
            Le fichier {pendingRemoval?.filename} sera retiré du dossier mods
            du profil « {activeProfile?.name} ». Cette action ne peut pas être
            annulée.
          </DialogDescription>
          <DialogActions>
            <DialogClose asChild>
              <Button variant="ghost" disabled={mutationBusy}>
                Annuler
              </Button>
            </DialogClose>
            <Button
              variant="danger"
              onClick={() => {
                if (pendingRemoval) void remove(pendingRemoval);
              }}
              disabled={mutationBusy || jobsActive}
            >
              {pendingRemoval && removingProjects.has(pendingRemoval.projectId) && (
                <Loader2 className="h-4 w-4 animate-spin" />
              )}
              Supprimer
            </Button>
          </DialogActions>
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
