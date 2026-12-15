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
import { Input } from "../../components/ui/Input";
import { errorMessage, isTauri } from "../../lib/ipc";
import {
  modsIpc,
  type InstalledMod,
  type ModSearchHit,
} from "../../lib/ipcMods";
import { useAppStore } from "../../stores/app";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels, type LoaderKind } from "../../types";

const supportedLoaders: LoaderKind[] = ["fabric", "quilt", "forge", "neoforge"];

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

function ModIcon({ url, title }: { url: string | null; title: string }) {
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    setFailed(false);
  }, [url]);
  if (!url || failed) {
    return (
      <div className="grid h-11 w-11 shrink-0 place-items-center rounded-lg border border-line bg-panel text-subtle">
        <Puzzle className="h-5 w-5" />
      </div>
    );
  }
  return (
    <img
      src={url}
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

  const [query, setQuery] = useState("");
  const [submittedQuery, setSubmittedQuery] = useState("");
  const [hits, setHits] = useState<ModSearchHit[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const requestSeq = useRef(0);

  const [installed, setInstalled] = useState<InstalledMod[]>([]);
  const [installedError, setInstalledError] = useState<string | null>(null);
  const [busyProject, setBusyProject] = useState<string | null>(null);
  const [removingProject, setRemovingProject] = useState<string | null>(null);

  const supported = activeProfile
    ? supportedLoaders.includes(activeProfile.loader)
    : false;

  const installedIds = useMemo(
    () => new Set(installed.map((mod) => mod.projectId)),
    [installed],
  );

  useEffect(() => {
    let cancelled = false;
    if (!activeProfile) {
      setInstalled([]);
      return;
    }
    setInstalledError(null);
    modsIpc
      .listInstalled(activeProfile.id)
      .then((entries) => {
        if (!cancelled) setInstalled(entries);
      })
      .catch((err: unknown) => {
        if (!cancelled) setInstalledError(errorMessage(err));
      });
    return () => {
      cancelled = true;
    };
  }, [activeProfile]);

  const featuredKey = activeProfile && supported
    ? `${activeProfile.id}|${activeProfile.mcVersion}|${activeProfile.loader}`
    : null;

  // Sans recherche, l'onglet met en avant les mods les plus téléchargés de
  // Modrinth compatibles avec le profil actif.
  useEffect(() => {
    requestSeq.current += 1;
    const seq = requestSeq.current;
    setHits([]);
    setTotal(0);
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
        setHits(result.hits);
        setTotal(result.totalHits);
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
        activeProfile.mcVersion,
        activeProfile.loader,
        offset,
      );
      if (seq !== requestSeq.current) return;
      setTotal(result.totalHits);
      if (offset === 0) {
        setSubmittedQuery(text);
        setHits(result.hits);
      } else {
        setHits((current) => [...current, ...result.hits]);
      }
    } catch (err) {
      if (seq === requestSeq.current) setError(errorMessage(err));
    } finally {
      if (seq === requestSeq.current) {
        setLoading(false);
        setLoadingMore(false);
      }
    }
  }

  async function refreshInstalled() {
    if (!activeProfile) return;
    try {
      setInstalled(await modsIpc.listInstalled(activeProfile.id));
      setInstalledError(null);
    } catch (err) {
      setInstalledError(errorMessage(err));
    }
  }

  async function install(hit: ModSearchHit) {
    if (!activeProfile) return;
    setBusyProject(hit.projectId);
    try {
      const report = await modsIpc.install(activeProfile.id, hit.projectId);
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
      await refreshInstalled();
    } catch (err) {
      push({
        tone: "error",
        title: "Installation impossible",
        message: errorMessage(err),
      });
    } finally {
      setBusyProject(null);
    }
  }

  async function remove(mod: InstalledMod) {
    if (!activeProfile) return;
    setRemovingProject(mod.projectId);
    try {
      await modsIpc.remove(activeProfile.id, mod.projectId);
      push({
        tone: "success",
        title: `${mod.name} supprimé`,
        message: mod.present
          ? "Le fichier a été retiré du dossier mods."
          : "Le fichier était déjà absent. L'entrée a été retirée.",
      });
      await refreshInstalled();
    } catch (err) {
      push({
        tone: "error",
        title: "Suppression impossible",
        message: errorMessage(err),
      });
    } finally {
      setRemovingProject(null);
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
          <div className="mt-4 flex items-start gap-2 rounded-xl border border-danger/20 bg-danger/10 p-3 text-[12px] leading-relaxed text-danger">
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
              busy={busyProject === hit.projectId}
              disabled={!supported || !isTauri}
              onInstall={() => void install(hit)}
            />
          ))}
        </div>

        {hits.length > 0 && hits.length < total && (
          <div className="mt-4 flex justify-center">
            <Button
              variant="secondary"
              size="sm"
              disabled={loadingMore}
              onClick={() => void search(hits.length, submittedQuery)}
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
              {installed.length === 0
                ? "Aucun mod suivi par Éclat pour ce profil."
                : `${installed.length} mod${installed.length > 1 ? "s" : ""} suivi${installed.length > 1 ? "s" : ""}.`}
            </p>
          </div>
          <Button
            size="sm"
            variant="ghost"
            onClick={() => void refreshInstalled()}
            disabled={!activeProfile}
          >
            <RefreshCw className="h-3.5 w-3.5" />
            Vérifier
          </Button>
        </div>

        {installedError && (
          <div className="mt-3 flex items-start gap-2 rounded-xl border border-danger/20 bg-danger/10 p-3 text-[12px] leading-relaxed text-danger">
            <CircleAlert className="mt-0.5 h-4 w-4 shrink-0" />
            <span>{installedError}</span>
          </div>
        )}

        {installed.length === 0 ? (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
            <Puzzle className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">Aucun mod installé</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              Cherche un mod ci-dessus. Il sera placé dans le dossier mods de
              l'instance active.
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
                  disabled={removingProject === mod.projectId}
                  onClick={() => void remove(mod)}
                  title="Supprimer ce mod et son fichier"
                >
                  {removingProject === mod.projectId ? (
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
    </motion.div>
  );
}
