import { useEffect, useMemo, useRef, useState } from "react";
import {
  Check,
  CircleAlert,
  Download,
  Loader2,
  PackageOpen,
  Power,
  PowerOff,
  Puzzle,
  RefreshCw,
  Search,
  Trash2,
  TrendingUp,
} from "lucide-react";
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
  modsIpc,
  type InstalledMod,
  type ModSearchHit,
  type ModUpdatesReport,
} from "../../lib/ipcMods";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { loaderLabels, type LoaderKind } from "../../types";

const supportedLoaders: LoaderKind[] = ["fabric", "quilt", "forge", "neoforge"];

export function ModsPage() {
  const tText = useT();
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
  const [togglingProjects, setTogglingProjects] = useState<Set<string>>(new Set());
  const [pendingRemoval, setPendingRemoval] = useState<InstalledMod | null>(null);

  const [updateReport, setUpdateReport] = useState<ModUpdatesReport | null>(null);
  const [updatesChecking, setUpdatesChecking] = useState(false);
  const [updatesError, setUpdatesError] = useState<string | null>(null);
  const [updatingProjects, setUpdatingProjects] = useState<Set<string>>(new Set());
  const [bulkUpdating, setBulkUpdating] = useState<{
    done: number;
    total: number;
  } | null>(null);
  const updateSeq = useRef(0);

  const activeProfileId = activeProfile?.id ?? null;
  const supported = activeProfile
    ? supportedLoaders.includes(activeProfile.loader)
    : false;
  const mutationBusy =
    busyProjects.size > 0 ||
    removingProjects.size > 0 ||
    togglingProjects.size > 0 ||
    updatingProjects.size > 0 ||
    bulkUpdating !== null;

  const installedIds = useMemo(
    () => new Set(installed.map((mod) => mod.projectId)),
    [installed],
  );

  const updateMap = useMemo(
    () =>
      new Map(
        (updateReport?.updates ?? []).map((entry) => [entry.projectId, entry]),
      ),
    [updateReport],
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
    setTogglingProjects(new Set());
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

  // Vérification des mises à jour dès que la version ou le chargeur change.
  useEffect(() => {
    updateSeq.current += 1;
    setUpdateReport(null);
    setUpdatesError(null);
    setUpdatesChecking(false);
    setUpdatingProjects(new Set());
    setBulkUpdating(null);
    if (!featuredKey) return;
    void checkUpdates();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [featuredKey]);

  async function checkUpdates(profileIdArg?: string) {
    const profile = useAppStore.getState().activeProfile;
    const profileId = profileIdArg ?? profile?.id;
    if (!profileId || !profile || !supportedLoaders.includes(profile.loader)) {
      setUpdateReport(null);
      setUpdatesError(null);
      setUpdatesChecking(false);
      return;
    }
    const seq = ++updateSeq.current;
    setUpdatesChecking(true);
    setUpdatesError(null);
    try {
      const report = await modsIpc.checkUpdates(profileId);
      if (updateSeq.current !== seq) return;
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      setUpdateReport(report);
    } catch (err) {
      if (updateSeq.current !== seq) return;
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      setUpdatesError(errorMessage(err));
    } finally {
      if (updateSeq.current === seq) setUpdatesChecking(false);
    }
  }

  // Sans recherche, l'onglet met en avant les mods les plus téléchargés de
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
      setLoadingMore(false);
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
        title: tText("{name} installé", { name: report.installed.name }),
        message:
          extra > 0
            ? extra === 1
              ? tText("1 dépendance requise installée.")
              : tText("{count} dépendances requises installées.", { count: extra })
            : tText("Le fichier est vérifié et placé dans le dossier mods de la version."),
      });
      if (report.unresolved.length > 0) {
        push({
          tone: "error",
          title: tText("Dépendances incomplètes"),
          message: report.unresolved.join(" · "),
        });
      }
      await refreshInstalled(profileId);
      await checkUpdates(profileId);
    } catch (err) {
      push({
        tone: "error",
        title: tText("Installation impossible"),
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
          title: tText("{name} supprimé", { name: mod.name }),
          message: mod.present
            ? tText("Le fichier a été retiré du dossier mods.")
            : tText("Le fichier était déjà absent. L'entrée a été retirée."),
        });
      } else {
        push({
          tone: "info",
          title: tText("Mod déjà retiré"),
          message: tText("{name} ne figure plus dans la liste des mods suivis.", {
            name: mod.name,
          }),
        });
      }
      setPendingRemoval(null);
      await refreshInstalled(profileId);
      await checkUpdates(profileId);
    } catch (err) {
      push({
        tone: "error",
        title: tText("Suppression impossible"),
        message: errorMessage(err),
      });
    } finally {
      setRemovingProjects((current) => removeFromSet(current, mod.projectId));
    }
  }

  async function toggleMod(mod: InstalledMod) {
    if (!activeProfile || jobsActive || mutationBusy) return;
    const profileId = activeProfile.id;
    const enabling = mod.disabled;
    setTogglingProjects((current) => addToSet(current, mod.projectId));
    try {
      await modsIpc.setEnabled(profileId, mod.projectId, enabling);
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      push({
        tone: "success",
        title: enabling
          ? tText("{name} réactivé", { name: mod.name })
          : tText("{name} désactivé", { name: mod.name }),
        message: enabling
          ? tText("Le fichier est de nouveau chargé au prochain lancement.")
          : tText(
              "Le fichier reste dans le dossier mods mais le jeu ne le charge plus.",
            ),
      });
      await refreshInstalled(profileId);
    } catch (err) {
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      push({
        tone: "error",
        title: enabling
          ? tText("Réactivation impossible")
          : tText("Désactivation impossible"),
        message: errorMessage(err),
      });
      await refreshInstalled(profileId);
    } finally {
      setTogglingProjects((current) => removeFromSet(current, mod.projectId));
    }
  }

  async function updateMod(mod: { projectId: string; name: string }) {
    const profile = useAppStore.getState().activeProfile;
    if (!profile || jobsActive || mutationBusy) return;
    const profileId = profile.id;
    setUpdatingProjects((current) => addToSet(current, mod.projectId));
    try {
      await modsIpc.update(profileId, mod.projectId);
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      push({
        tone: "success",
        title: tText("{name} mis à jour", { name: mod.name }),
        message: tText("Le nouveau fichier est vérifié et installé."),
      });
      await refreshInstalled(profileId);
      await checkUpdates(profileId);
    } catch (err) {
      if (useAppStore.getState().activeProfile?.id !== profileId) return;
      push({
        tone: "error",
        title: tText("Mise à jour impossible"),
        message: errorMessage(err),
      });
      await refreshInstalled(profileId);
    } finally {
      setUpdatingProjects((current) => removeFromSet(current, mod.projectId));
    }
  }

  async function updateAll() {
    const profile = useAppStore.getState().activeProfile;
    if (!profile || jobsActive || mutationBusy) return;
    const targets = (updateReport?.updates ?? []).filter(
      (entry) => entry.status === "update",
    );
    if (targets.length === 0) return;
    const profileId = profile.id;
    const total = targets.length;
    let updatedCount = 0;
    const failures: { name: string; message: string }[] = [];
    setBulkUpdating({ done: 0, total });
    for (let index = 0; index < targets.length; index += 1) {
      const target = targets[index];
      if (useAppStore.getState().activeProfile?.id !== profileId) break;
      setUpdatingProjects((current) => addToSet(current, target.projectId));
      setBulkUpdating({ done: index, total });
      try {
        await modsIpc.update(profileId, target.projectId);
        updatedCount += 1;
      } catch (err) {
        failures.push({ name: target.name, message: errorMessage(err) });
      } finally {
        setUpdatingProjects((current) => removeFromSet(current, target.projectId));
      }
      setBulkUpdating({ done: index + 1, total });
    }
    setBulkUpdating(null);
    if (useAppStore.getState().activeProfile?.id !== profileId) return;
    const summary =
      updatedCount === 1
        ? tText("1 mod mis à jour.")
        : tText("{count} mods mis à jour.", { count: updatedCount });
    if (failures.length === 0) {
      push({
        tone: "success",
        title: tText("Mods mis à jour"),
        message: summary,
      });
    } else {
      const failureCount =
        failures.length === 1
          ? tText("1 échec")
          : tText("{count} échecs", { count: failures.length });
      push({
        tone: updatedCount > 0 ? "info" : "error",
        title:
          updatedCount > 0
            ? tText("Mises à jour incomplètes")
            : tText("Mise à jour impossible"),
        message: `${summary} ${failureCount} · ${failures[0].name} : ${failures[0].message}`,
      });
    }
    await refreshInstalled(profileId);
    await checkUpdates(profileId);
  }

  const updatesBusy = updatingProjects.size > 0 || bulkUpdating !== null;
  const updateCount = updateReport?.updateCount ?? 0;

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
            {tText(
              "Mods réels sur Modrinth. Sans recherche, les plus téléchargés pour ta version s'affichent. Chaque fichier est vérifié par SHA-1, les dépendances requises sont installées et le dossier mods de ta version reste suivi par Éclat. Tu peux désactiver un mod sans le supprimer pour lancer le jeu sans lui, puis le réactiver à tout moment.",
            )}
          </p>
        </div>
      </header>

      {!activeProfile && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {tText(
              "Aucune version sélectionnée. Choisis une version dans l'onglet Versions pour installer des mods.",
            )}
          </p>
        </Card>
      )}

      {activeProfile && !supported && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {tText(
              "La version sélectionnée utilise {loader}. Les mods demandent un loader : Fabric, Quilt, Forge ou NeoForge. Choisis un type de version avec un loader dans l'onglet Versions pour installer des mods.",
              { loader: loaderLabels[activeProfile.loader] },
            )}
          </p>
        </Card>
      )}

      {activeProfile && jobsActive && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {tText(
              "Une partie ou une installation est en cours. Attends la fin avant d'installer, de désactiver ou de supprimer un mod.",
            )}
          </p>
        </Card>
      )}

      {activeProfile && (
        <Card className="flex flex-wrap items-center gap-x-6 gap-y-2 p-4">
          <div>
            <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-subtle">
              {tText("Version sélectionnée")}
            </p>
            <p className="mt-1 text-[13px] font-medium text-text">
              {activeProfile.mcVersion}
            </p>
          </div>
          <div className="flex flex-wrap gap-1.5">
            <Badge>{loaderLabels[activeProfile.loader]}</Badge>
            <Badge variant={supported ? "success" : "warning"}>
              {supported ? tText("Mods possibles") : tText("Mods indisponibles")}
            </Badge>
          </div>
          <p className="ml-auto text-[11.5px] text-subtle">
            {tText("Dossier des mods : instances/{id}/mods", {
              id: activeProfile.id,
            })}
          </p>
        </Card>
      )}

      {!isTauri && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            {tText(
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
              placeholder="Sodium, Iris, Lithium…"
              className="pl-9"
              disabled={!activeProfile || !supported || loading}
              aria-label={tText("Rechercher un mod sur Modrinth")}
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
            {tText("Chercher")}
          </Button>
        </form>

        <p className="mt-3 text-[11.5px] leading-relaxed text-subtle">
          {tText(
            "Filtres appliqués automatiquement : version {version}, chargeur {loader}, type mod. Laisse le champ vide puis clique sur Chercher pour revenir aux mods les plus téléchargés. Rien n'est inventé : tout vient de Modrinth.",
            {
              version: activeProfile?.mcVersion ?? "—",
              loader: activeProfile ? loaderLabels[activeProfile.loader] : "—",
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
            {tText("Chargement des mods pour Minecraft {version} · {loader}…", {
              version: activeProfile?.mcVersion ?? "—",
              loader: activeProfile ? loaderLabels[activeProfile.loader] : "—",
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
                    ? tText("Résultats pour « {query} »", { query: submittedQuery })
                    : tText("Les mods les plus téléchargés")}
                </p>
                <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                  {total === 1
                    ? tText(
                        "{count} mod compatible avec Minecraft {version} · {loader}",
                        {
                          count: total,
                          version: activeProfile?.mcVersion ?? "—",
                          loader: activeProfile
                            ? loaderLabels[activeProfile.loader]
                            : "—",
                        },
                      )
                    : tText(
                        "{count} mods compatibles avec Minecraft {version} · {loader}",
                        {
                          count: total,
                          version: activeProfile?.mcVersion ?? "—",
                          loader: activeProfile
                            ? loaderLabels[activeProfile.loader]
                            : "—",
                        },
                      )}
                  {submittedQuery
                    ? ""
                    : tText(" · classés par téléchargements sur Modrinth")}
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
              {tText("Actualiser")}
            </Button>
          </div>
        )}

        {hits.length === 0 && !loading && !error && featuredKey && (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <PackageOpen className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">{tText("Aucun mod trouvé")}</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {tText(
                "Aucun mod n'est publié pour cette version et ce chargeur. Essaie une autre version de Minecraft ou un autre loader.",
              )}
            </p>
          </div>
        )}

        {hits.length === 0 && !loading && !error && !featuredKey && (
          <div className="mt-4 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-10 text-center">
            <PackageOpen className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">{tText("Aucun résultat affiché")}</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {tText(
                "Choisis une version avec un loader (Fabric, Quilt, Forge ou NeoForge) dans l'onglet Versions pour voir les mods les plus téléchargés.",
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
              disabled={!supported || !isTauri || jobsActive || mutationBusy}
              onInstall={() => void install(hit)}
              fallbackIcon={Puzzle}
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
              {tText("Voir plus")}
            </Button>
          </div>
        )}
      </Card>

      <Card className="p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="font-display text-base font-semibold">
              {tText("Mods installés")}
            </h2>
            <p className="mt-1 text-xs text-muted">
              {!activeProfile
                ? tText("Aucune version sélectionnée.")
                : installedLoading
                  ? tText("Lecture du dossier mods…")
                  : installed.length === 0
                    ? tText("Aucun mod suivi par Éclat pour cette version.")
                    : installed.length === 1
                      ? tText("1 mod suivi.")
                      : tText("{count} mods suivis.", { count: installed.length })}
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
            {tText("Vérifier")}
          </Button>
        </div>

        {activeProfile &&
          supported &&
          (installed.length > 0 || updateReport !== null || updatesChecking) && (
            <div className="mt-4 space-y-2">
              {updateReport && updateCount > 0 && (
                <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-accent/30 bg-accent-soft/60 p-3.5">
                  <div className="flex items-start gap-2.5">
                    <span className="grid h-8 w-8 shrink-0 place-items-center rounded-lg border border-accent/25 bg-accent/10 text-accent">
                      <Download className="h-4 w-4" />
                    </span>
                    <div>
                      <p className="text-[13px] font-medium text-text">
                        {updateCount === 1
                          ? tText("1 mise à jour disponible")
                          : tText("{count} mises à jour disponibles", {
                              count: updateCount,
                            })}
                      </p>
                      {(updateReport.incompatibleCount > 0 || updatesError) && (
                        <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                          {updatesError
                            ? tText("Dernière vérification impossible : {message}", {
                                message: updatesError,
                              })
                            : updateReport.incompatibleCount === 1
                              ? tText(
                                  "1 mod n'est pas compatible avec la version ou le chargeur sélectionné.",
                                )
                              : tText(
                                  "{count} mods ne sont pas compatibles avec la version ou le chargeur sélectionné.",
                                  { count: updateReport.incompatibleCount },
                                )}
                        </p>
                      )}
                    </div>
                  </div>
                  <div className="flex flex-wrap items-center gap-2">
                    <Button
                      size="sm"
                      variant="ghost"
                      onClick={() => void checkUpdates()}
                      disabled={updatesChecking || updatesBusy || jobsActive}
                    >
                      <RefreshCw
                        className={
                          updatesChecking ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"
                        }
                      />
                      {tText("Vérifier les mises à jour")}
                    </Button>
                    <Button
                      size="sm"
                      variant="primary"
                      onClick={() => void updateAll()}
                      disabled={jobsActive || updatesBusy || mutationBusy}
                    >
                      {bulkUpdating ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : (
                        <Download className="h-3.5 w-3.5" />
                      )}
                      {bulkUpdating
                        ? tText("Mise à jour {done} / {total}…", {
                            done: bulkUpdating.done,
                            total: bulkUpdating.total,
                          })
                        : tText("Tout mettre à jour")}
                    </Button>
                  </div>
                </div>
              )}

              {updateReport &&
                updateReport.checked > 0 &&
                updateCount === 0 &&
                installed.length > 0 && (
                  <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-line bg-bg/35 px-3.5 py-2.5">
                    <p className="flex flex-wrap items-center gap-1.5 text-[11.5px] text-subtle">
                      {updatesChecking ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin text-accent" />
                      ) : (
                        <Check className="h-3.5 w-3.5 text-success" />
                      )}
                      {updatesChecking
                        ? tText("Vérification des mises à jour…")
                        : tText("Tous les mods sont à jour.")}
                      {updateReport.incompatibleCount > 0 && !updatesChecking && (
                        <span>
                          ·{" "}
                          {updateReport.incompatibleCount === 1
                            ? tText("1 mod incompatible")
                            : tText("{count} mods incompatibles", {
                                count: updateReport.incompatibleCount,
                              })}
                        </span>
                      )}
                    </p>
                    <Button
                      size="sm"
                      variant="ghost"
                      onClick={() => void checkUpdates()}
                      disabled={updatesChecking || updatesBusy || jobsActive}
                    >
                      <RefreshCw
                        className={
                          updatesChecking ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"
                        }
                      />
                      {tText("Vérifier les mises à jour")}
                    </Button>
                  </div>
                )}

              {updatesChecking && !updateReport && (
                <div className="flex items-center gap-2 rounded-xl border border-line bg-bg/35 px-3.5 py-2.5 text-[11.5px] text-subtle">
                  <Loader2 className="h-3.5 w-3.5 animate-spin text-accent" />
                  {tText("Vérification des mises à jour…")}
                </div>
              )}

              {updatesError && !updateReport && (
                <div
                  role="alert"
                  className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-warning/25 bg-warning/5 px-3.5 py-2.5 text-[11.5px] text-warning"
                >
                  <span className="flex items-start gap-2">
                    <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" />
                    {tText("Vérification des mises à jour impossible : {message}", {
                      message: updatesError,
                    })}
                  </span>
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => void checkUpdates()}
                    disabled={updatesChecking || jobsActive}
                  >
                    {tText("Réessayer")}
                  </Button>
                </div>
              )}
            </div>
          )}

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
                ? tText("Aucune version sélectionnée")
                : !supported
                  ? tText("Cette version n'accepte pas de mods")
                  : installedLoading
                    ? tText("Chargement des mods installés…")
                    : tText("Aucun mod installé")}
            </p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              {!activeProfile
                ? tText("Choisis une version dans l'onglet Versions pour installer des mods.")
                : !supported
                  ? tText(
                      "Choisis une version Fabric, Quilt, Forge ou NeoForge dans l'onglet Versions pour installer des mods.",
                    )
                  : installedLoading
                    ? tText("La liste arrive dès que le dossier mods a été lu.")
                    : tText(
                        "Cherche un mod ci-dessus. Il sera placé dans le dossier mods de la version sélectionnée.",
                      )}
            </p>
          </div>
        ) : (
          <div className="mt-4 space-y-2">
            {installed.map((mod) => {
              const info = updateMap.get(mod.projectId);
              const updating = updatingProjects.has(mod.projectId);
              return (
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
                        <Badge variant="danger">{tText("Fichier manquant")}</Badge>
                      )}
                      {mod.present && mod.disabled && (
                        <Badge variant="outline">{tText("Désactivé")}</Badge>
                      )}
                      {info?.status === "update" && (
                        <Badge variant="accent">{tText("Mise à jour disponible")}</Badge>
                      )}
                      {info?.status === "latest" && (
                        <Badge variant="success">{tText("À jour")}</Badge>
                      )}
                      {info?.status === "incompatible" && (
                        <Badge variant="warning">{tText("Incompatible")}</Badge>
                      )}
                    </div>
                    <p
                      className={`mt-0.5 truncate font-mono text-[11px] text-subtle ${
                        mod.disabled && mod.present ? "line-through" : ""
                      }`}
                    >
                      {mod.disabled && mod.present
                        ? `${mod.filename}.disabled`
                        : mod.filename}
                    </p>
                    {info?.status === "update" &&
                      info.latestVersionNumber && (
                        <p className="mt-0.5 text-[11px] text-accent">
                          {tText("Version {version} disponible", {
                            version: info.latestVersionNumber,
                          })}
                        </p>
                      )}
                    {info?.status === "incompatible" && (
                      <p className="mt-0.5 text-[11px] leading-relaxed text-warning">
                        {tText("Incompatible avec la version ou le chargeur sélectionné.")}
                      </p>
                    )}
                    {info?.status === "unavailable" && (
                      <p className="mt-0.5 text-[11px] text-subtle">
                        {tText("Vérification impossible")}
                      </p>
                    )}
                  </div>
                  <div className="flex flex-wrap items-center gap-1.5">
                    <Badge variant="outline">{mod.loader}</Badge>
                    <Badge variant="outline">{formatBytes(mod.sizeBytes)}</Badge>
                  </div>
                  <div className="flex flex-wrap items-center gap-1.5">
                    {info?.status === "update" && (
                      <Button
                        size="sm"
                        variant="primary"
                        disabled={
                          jobsActive ||
                          mutationBusy ||
                          removingProjects.has(mod.projectId) ||
                          !mod.present
                        }
                        onClick={() => void updateMod(mod)}
                        title={tText("Installer la dernière version compatible")}
                        aria-label={tText("Mettre à jour {name}", { name: mod.name })}
                      >
                        {updating ? (
                          <Loader2 className="h-3.5 w-3.5 animate-spin" />
                        ) : (
                          <Download className="h-3.5 w-3.5" />
                        )}
                        {updating ? tText("Mise à jour…") : tText("Mettre à jour")}
                      </Button>
                    )}
                    <Button
                      size="sm"
                      variant="secondary"
                      disabled={
                        jobsActive ||
                        mutationBusy ||
                        togglingProjects.has(mod.projectId) ||
                        !mod.present
                      }
                      onClick={() => void toggleMod(mod)}
                      title={
                        mod.disabled
                          ? tText("Réactiver ce mod pour le prochain lancement")
                          : tText("Désactiver ce mod sans supprimer son fichier")
                      }
                      aria-label={
                        mod.disabled
                          ? tText("Réactiver {name}", { name: mod.name })
                          : tText("Désactiver {name}", { name: mod.name })
                      }
                    >
                      {togglingProjects.has(mod.projectId) ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : mod.disabled ? (
                        <Power className="h-3.5 w-3.5" />
                      ) : (
                        <PowerOff className="h-3.5 w-3.5" />
                      )}
                      {mod.disabled ? tText("Réactiver") : tText("Désactiver")}
                    </Button>
                    <Button
                      size="sm"
                      variant="danger"
                      disabled={
                        jobsActive ||
                        mutationBusy ||
                        removingProjects.has(mod.projectId)
                      }
                      onClick={() => setPendingRemoval(mod)}
                      title={tText("Supprimer ce mod et son fichier")}
                      aria-label={tText("Supprimer {name}", { name: mod.name })}
                    >
                      {removingProjects.has(mod.projectId) ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : (
                        <Trash2 className="h-3.5 w-3.5" />
                      )}
                      {tText("Supprimer")}
                    </Button>
                  </div>
                </div>
              );
            })}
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
          <Badge variant="danger">{tText("Suppression")}</Badge>
          <DialogTitle className="mt-3 font-display text-xl font-semibold">
            {tText("Supprimer ce mod ?")}
          </DialogTitle>
          <DialogDescription className="mt-2 text-sm leading-relaxed">
            {tText(
              "Le fichier {filename} sera retiré du dossier mods de la version sélectionnée. Cette action ne peut pas être annulée.",
              {
                filename: pendingRemoval
                  ? pendingRemoval.disabled && pendingRemoval.present
                    ? `${pendingRemoval.filename}.disabled`
                    : pendingRemoval.filename
                  : "",
              },
            )}
          </DialogDescription>
          <DialogActions>
            <DialogClose asChild>
              <Button variant="ghost" disabled={mutationBusy}>
                {tText("Annuler")}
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
              {tText("Supprimer")}
            </Button>
          </DialogActions>
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
