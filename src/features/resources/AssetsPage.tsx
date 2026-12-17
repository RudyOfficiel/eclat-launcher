import { useEffect, useMemo, useRef, useState } from "react";
import {
  CircleAlert,
  Loader2,
  PackageOpen,
  Palette,
  RefreshCw,
  Search,
  Sparkles,
  Trash2,
  TrendingUp,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { motion } from "motion/react";
import {
  addToSet,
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
import { formatBytes } from "../../lib/format";
import { useT } from "../../lib/i18n";
import { errorMessage, isTauri } from "../../lib/ipc";
import {
  assetsIpc,
  type AssetKind,
  type InstalledMod,
  type ModSearchHit,
} from "../../lib/ipcMods";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels } from "../../types";

type Translator = (
  source: string,
  vars?: Record<string, string | number>,
) => string;

interface AssetCopy {
  title: string;
  singular: string;
  singularTitle: string;
  plural: string;
  folder: string;
  folderLabel: string;
  icon: LucideIcon;
  placeholder: string;
  description: string;
  filterType: string;
  filterNote: string;
  installedTitle: string;
  emptyTitle: string;
  emptyHint: (mcVersion: string) => string;
  searchPlaceholder: string;
  loadingLabel: string;
  featuredTitle: string;
  countLabel: (total: number, mcVersion: string) => string;
  installedSummary: (count: number) => string;
  emptyInstalledTitle: string;
  emptyInstalledHint: string;
  noProfileHint: string;
  installMessage: string;
  removeDialogTitle: string;
  removedMessage: string;
  alreadyRemovedMessage: string;
  jobsMessage: string;
  loadingInstalledLabel: string;
}

function buildCopy(kind: AssetKind, t: Translator): AssetCopy {
  if (kind === "resourcepack") {
    return {
      title: t("Packs de textures"),
      singular: t("pack de textures"),
      singularTitle: t("Pack de textures"),
      plural: t("packs de textures"),
      folder: "resourcepacks",
      folderLabel: t("Dossier des packs de textures"),
      icon: Palette,
      placeholder: "Fresh Animations, Faithful, Better Leaves…",
      description: t(
        "Packs de textures réels sur Modrinth. Sans recherche, les plus téléchargés pour ta version s'affichent. Chaque fichier est vérifié par SHA-1 et placé dans le dossier resourcepacks de ta version, suivi par Éclat. Un pack de textures fonctionne avec ou sans loader.",
      ),
      filterType: t("pack de textures"),
      filterNote: t(
        "Aucun filtre de loader n'est appliqué : les packs de textures fonctionnent avec toutes les versions.",
      ),
      installedTitle: t("Packs de textures installés"),
      emptyTitle: t("Aucun pack de textures trouvé"),
      emptyHint: (mcVersion) =>
        t(
          "Aucun pack de textures n'est publié pour Minecraft {version}. Essaie une autre version de Minecraft dans l'onglet Versions.",
          { version: mcVersion },
        ),
      searchPlaceholder: t("Rechercher un pack de textures sur Modrinth"),
      loadingLabel: t("Chargement des packs de textures"),
      featuredTitle: t("Les packs de textures les plus téléchargés"),
      countLabel: (total, mcVersion) =>
        total === 1
          ? t(
              "{count} pack de textures compatible avec Minecraft {version}",
              { count: total, version: mcVersion },
            )
          : t(
              "{count} packs de textures compatibles avec Minecraft {version}",
              { count: total, version: mcVersion },
            ),
      installedSummary: (count) =>
        count === 1
          ? t("1 pack de textures suivi par Éclat.")
          : t("{count} packs de textures suivis par Éclat.", { count }),
      emptyInstalledTitle: t("Aucun pack de textures installé"),
      emptyInstalledHint: t(
        "Cherche un pack de textures ci-dessus. Il sera placé dans le dossier resourcepacks de la version sélectionnée.",
      ),
      noProfileHint: t(
        "Choisis une version dans l'onglet Versions pour installer des packs de textures.",
      ),
      installMessage: t(
        "Le fichier est vérifié et placé dans le dossier resourcepacks de la version.",
      ),
      removeDialogTitle: t("Supprimer ce pack de textures ?"),
      removedMessage: t("Le fichier a été retiré du dossier resourcepacks."),
      alreadyRemovedMessage: t(
        "Le fichier était déjà absent. L'entrée a été retirée.",
      ),
      jobsMessage: t(
        "Une partie ou une installation est en cours. Attends la fin avant d'installer ou de supprimer un pack de textures.",
      ),
      loadingInstalledLabel: t("Chargement des packs de textures installés…"),
    };
  }
  return {
    title: t("Shaders"),
    singular: t("shader"),
    singularTitle: t("Shader"),
    plural: t("shaders"),
    folder: "shaderpacks",
    folderLabel: t("Dossier des shaders"),
    icon: Sparkles,
    placeholder: "Complementary, BSL, Sildur's…",
    description: t(
      "Shaders réels sur Modrinth. Sans recherche, les plus téléchargés pour ta version s'affichent. Chaque fichier est vérifié par SHA-1 et placé dans le dossier shaderpacks de ta version, suivi par Éclat. Pour les activer dans Minecraft, un mod de shaders comme Iris ou OptiFine est nécessaire.",
    ),
    filterType: t("shader"),
    filterNote: t(
      "Aucun filtre de loader n'est appliqué : les shaders sont compatibles avec toutes les versions. Iris ou OptiFine est nécessaire pour les afficher dans le jeu.",
    ),
    installedTitle: t("Shaders installés"),
    emptyTitle: t("Aucun shader trouvé"),
    emptyHint: (mcVersion) =>
      t(
        "Aucun shader n'est publié pour Minecraft {version}. Essaie une autre version de Minecraft dans l'onglet Versions.",
        { version: mcVersion },
      ),
    searchPlaceholder: t("Rechercher un shader sur Modrinth"),
    loadingLabel: t("Chargement des shaders"),
    featuredTitle: t("Les shaders les plus téléchargés"),
    countLabel: (total, mcVersion) =>
      total === 1
        ? t("{count} shader compatible avec Minecraft {version}", {
            count: total,
            version: mcVersion,
          })
        : t("{count} shaders compatibles avec Minecraft {version}", {
            count: total,
            version: mcVersion,
          }),
    installedSummary: (count) =>
      count === 1
        ? t("1 shader suivi par Éclat.")
        : t("{count} shaders suivis par Éclat.", { count }),
    emptyInstalledTitle: t("Aucun shader installé"),
    emptyInstalledHint: t(
      "Cherche un shader ci-dessus. Il sera placé dans le dossier shaderpacks de la version sélectionnée.",
    ),
    noProfileHint: t(
      "Choisis une version dans l'onglet Versions pour installer des shaders.",
    ),
    installMessage: t(
      "Le fichier est vérifié et placé dans le dossier shaderpacks de la version. Active-le avec Iris ou OptiFine dans Minecraft.",
    ),
    removeDialogTitle: t("Supprimer ce shader ?"),
    removedMessage: t("Le fichier a été retiré du dossier shaderpacks."),
    alreadyRemovedMessage: t(
      "Le fichier était déjà absent. L'entrée a été retirée.",
    ),
    jobsMessage: t(
      "Une partie ou une installation est en cours. Attends la fin avant d'installer ou de supprimer un shader.",
    ),
    loadingInstalledLabel: t("Chargement des shaders installés…"),
  };
}

export function AssetsPage({ kind }: { kind: AssetKind }) {
  const t = useT();
  const copy = buildCopy(kind, t);
  const Icon = copy.icon;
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
  const mutationBusy = busyProjects.size > 0 || removingProjects.size > 0;

  const installedIds = useMemo(
    () => new Set(installed.map((item) => item.projectId)),
    [installed],
  );

  // Changement de version : on vide immédiatement l'ancienne liste et on ignore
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
    assetsIpc
      .listInstalled(kind, activeProfileId)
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
  }, [activeProfileId, kind]);

  const featuredKey = activeProfile
    ? `${activeProfile.id}|${activeProfile.mcVersion}|${kind}`
    : null;

  // Sans recherche, l'onglet met en avant les projets les plus téléchargés de
  // Modrinth compatibles avec la version sélectionnée.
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
    assetsIpc
      .search(kind, "", activeProfile.mcVersion, 0)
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
    if (!activeProfile) return;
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
      const result = await assetsIpc.search(
        kind,
        text,
        profile.mcVersion,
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
      const entries = await assetsIpc.listInstalled(kind, profileId);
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
      const report = await assetsIpc.install(kind, profileId, hit.projectId);
      push({
        tone: "success",
        title: t("{name} installé", { name: report.installed.name }),
        message: copy.installMessage,
      });
      await refreshInstalled(profileId);
    } catch (err) {
      push({
        tone: "error",
        title: t("Installation impossible"),
        message: errorMessage(err),
      });
      // Le fichier a pu être installé avant un échec d'écriture du manifeste :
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
      const removed = await assetsIpc.remove(kind, profileId, mod.projectId);
      if (removed) {
        push({
          tone: "success",
          title: t("{name} supprimé", { name: mod.name }),
          message: mod.present ? copy.removedMessage : copy.alreadyRemovedMessage,
        });
      } else {
        push({
          tone: "info",
          title: t("{item} déjà retiré", { item: copy.singularTitle }),
          message: t("{name} ne figure plus dans la liste des {items} suivis.", {
            name: mod.name,
            items: copy.plural,
          }),
        });
      }
      setPendingRemoval(null);
      await refreshInstalled(profileId);
    } catch (err) {
      push({
        tone: "error",
        title: t("Suppression impossible"),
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
              {copy.title}
            </h1>
            <Badge variant="accent">Modrinth</Badge>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            {copy.description}
          </p>
        </div>
      </header>

      {!activeProfile && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {t("Aucune version sélectionnée.")} {copy.noProfileHint}
          </p>
        </Card>
      )}

      {activeProfile && jobsActive && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {copy.jobsMessage}
          </p>
        </Card>
      )}

      {activeProfile && (
        <Card className="flex flex-wrap items-center gap-x-6 gap-y-2 p-4">
          <div>
            <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
              {t("Version sélectionnée")}
            </p>
            <p className="mt-1 text-[13px] font-medium text-text">
              {activeProfile.mcVersion}
            </p>
          </div>
          <div className="flex flex-wrap gap-1.5">
            <Badge>{loaderLabels[activeProfile.loader]}</Badge>
            <Badge variant="success">{t("Compatible")}</Badge>
            {kind === "shader" && (
              <Badge variant="outline">
                {t("Iris / OptiFine requis en jeu")}
              </Badge>
            )}
          </div>
          <p className="ml-auto text-[11.5px] text-subtle">
            {t("{label} : instances/{id}/{folder}", {
              label: copy.folderLabel,
              id: activeProfile.id,
              folder: copy.folder,
            })}
          </p>
        </Card>
      )}

      {!isTauri && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {t(
              "Aperçu navigateur : la recherche interroge la vraie API Modrinth. L'installation et la suppression réelles nécessitent l'application Windows.",
            )}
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
              placeholder={copy.placeholder}
              className="pl-9"
              disabled={!activeProfile || loading}
              aria-label={copy.searchPlaceholder}
            />
          </div>
          <Button
            type="submit"
            variant="primary"
            disabled={!activeProfile || loading}
          >
            {loading ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <Search className="h-4 w-4" />
            )}
            {t("Chercher")}
          </Button>
        </form>

        <p className="mt-3 text-[11.5px] leading-relaxed text-subtle">
          {t(
            "Filtres appliqués automatiquement : version {version}, type {type}. {note} Laisse le champ vide puis clique sur Chercher pour revenir aux {items} les plus téléchargés. Rien n'est inventé : tout vient de Modrinth.",
            {
              version: activeProfile?.mcVersion ?? "—",
              type: copy.filterType,
              note: copy.filterNote,
              items: copy.plural,
            },
          )}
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
            {copy.loadingLabel}{" "}
            {t("pour Minecraft {version}…", {
              version: activeProfile?.mcVersion ?? "—",
            })}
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
                    ? t("Résultats pour « {query} »", { query: submittedQuery })
                    : copy.featuredTitle}
                </p>
                <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                  {copy.countLabel(total, activeProfile?.mcVersion ?? "—")}
                  {submittedQuery
                    ? ""
                    : t(" · classés par téléchargements sur Modrinth")}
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
              {t("Actualiser")}
            </Button>
          </div>
        )}

        {hits.length === 0 && !loading && !error && featuredKey && (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <PackageOpen className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">{copy.emptyTitle}</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {copy.emptyHint(activeProfile?.mcVersion ?? "—")}
            </p>
          </div>
        )}

        {hits.length === 0 && !loading && !error && !featuredKey && (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <PackageOpen className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">{t("Aucun résultat affiché")}</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {t(
                "Choisis une version dans l'onglet Versions pour voir les {items} les plus téléchargés.",
                { items: copy.plural },
              )}
            </p>
          </div>
        )}

        <div className="mt-4 space-y-2">
          {hits.map((hit) => (
            <ProjectResultRow
              key={hit.projectId}
              hit={hit}
              installed={installedIds.has(hit.projectId)}
              busy={busyProjects.has(hit.projectId)}
              disabled={!isTauri || jobsActive || mutationBusy}
              onInstall={() => void install(hit)}
              fallbackIcon={Icon}
            />
          ))}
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
              {t("Voir plus")}
            </Button>
          </div>
        )}
      </Card>

      <Card className="p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="font-display text-base font-semibold">
              {copy.installedTitle}
            </h2>
            <p className="mt-1 text-xs text-muted">
              {!activeProfile
                ? t("Aucune version sélectionnée.")
                : installedLoading
                  ? t("Lecture du dossier {folder}…", { folder: copy.folder })
                  : installed.length === 0
                    ? t("Aucun {item} suivi par Éclat pour cette version.", {
                        item: copy.singular,
                      })
                    : copy.installedSummary(installed.length)}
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
            {t("Vérifier")}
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
            <Icon className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">
              {!activeProfile
                ? t("Aucune version sélectionnée")
                : installedLoading
                  ? copy.loadingInstalledLabel
                  : copy.emptyInstalledTitle}
            </p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {!activeProfile
                ? copy.noProfileHint
                : installedLoading
                  ? t("La liste arrive dès que le dossier {folder} a été lu.", {
                      folder: copy.folder,
                    })
                  : copy.emptyInstalledHint}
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
                  <Icon className="h-4 w-4" />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="truncate text-[13px] font-medium">{mod.name}</p>
                    {!mod.present && (
                      <Badge variant="danger">{t("Fichier manquant")}</Badge>
                    )}
                  </div>
                  <p className="mt-0.5 truncate font-mono text-[11px] text-subtle">
                    {mod.filename}
                  </p>
                </div>
                <div className="flex flex-wrap items-center gap-1.5">
                  <Badge variant="outline">{mod.gameVersion}</Badge>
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
                  title={t("Supprimer ce {item} et son fichier", {
                    item: copy.singular,
                  })}
                  aria-label={t("Supprimer {name}", { name: mod.name })}
                >
                  {removingProjects.has(mod.projectId) ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  ) : (
                    <Trash2 className="h-3.5 w-3.5" />
                  )}
                  {t("Supprimer")}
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
          <Badge variant="danger">{t("Suppression")}</Badge>
          <DialogTitle className="mt-3 font-display text-xl font-semibold">
            {copy.removeDialogTitle}
          </DialogTitle>
          <DialogDescription className="mt-2 text-sm leading-relaxed">
            {t(
              "Le fichier {filename} sera retiré du dossier {folder} de la version sélectionnée. Cette action ne peut pas être annulée.",
              {
                filename: pendingRemoval?.filename ?? "",
                folder: copy.folder,
              },
            )}
          </DialogDescription>
          <DialogActions>
            <DialogClose asChild>
              <Button variant="ghost" disabled={mutationBusy}>
                {t("Annuler")}
              </Button>
            </DialogClose>
            <Button
              variant="danger"
              onClick={() => {
                if (pendingRemoval) void remove(pendingRemoval);
              }}
              disabled={mutationBusy || jobsActive}
            >
              {pendingRemoval &&
                removingProjects.has(pendingRemoval.projectId) && (
                  <Loader2 className="h-4 w-4 animate-spin" />
                )}
              {t("Supprimer")}
            </Button>
          </DialogActions>
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
