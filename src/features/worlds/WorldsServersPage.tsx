import { useCallback, useEffect, useRef, useState } from "react";
import type { FormEvent } from "react";
import {
  CalendarDays,
  Check,
  CircleAlert,
  Clock3,
  Copy,
  Gamepad2,
  HardDrive,
  Info,
  Loader2,
  Map,
  Plus,
  RefreshCw,
  Server,
  Sparkles,
  Star,
  StarOff,
  TriangleAlert,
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
import { Field, Input } from "../../components/ui/Input";
import { cn } from "../../lib/cn";
import { formatBytes, formatDate, formatDuration } from "../../lib/format";
import { useT } from "../../lib/i18n";
import { errorMessage, ipc } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useToastStore } from "../../stores/toasts";
import type { ServerInfo, ServerStatus, WorldInfo } from "../../types";

type Tab = "worlds" | "servers";

function gameModeLabel(mode: number | null, t: (source: string) => string): string | null {
  switch (mode) {
    case 0:
      return t("Survie");
    case 1:
      return t("Créatif");
    case 2:
      return t("Aventure");
    case 3:
      return t("Spectateur");
    default:
      return null;
  }
}

function WorldCard({
  world,
  profileVersion,
}: {
  world: WorldInfo;
  profileVersion: string | null;
}) {
  const t = useT();
  const versionLabel = world.versionName ?? t("Version inconnue");
  const versionMismatch =
    world.versionName !== null &&
    profileVersion !== null &&
    world.versionName.trim() !== profileVersion.trim();
  const mode = gameModeLabel(world.gameMode, t);
  const lastPlayed = world.lastPlayedAt
    ? formatDate(world.lastPlayedAt, { dateStyle: "medium", timeStyle: "short" })
    : t("Jamais");
  const initial = (Array.from(world.name.trim())[0] ?? "M").toUpperCase();

  return (
    <Card className="flex flex-col p-4">
      <div className="flex items-start gap-4">
        <div className="h-16 w-16 shrink-0 overflow-hidden rounded-2xl border border-line bg-gradient-to-br from-accent/25 via-panel-strong to-bg">
          {world.iconDataUrl ? (
            <img
              src={world.iconDataUrl}
              alt=""
              className="h-full w-full object-cover"
            />
          ) : (
            <div
              aria-hidden
              className="relative grid h-full w-full place-items-center"
            >
              <span className="absolute inset-0 bg-[radial-gradient(circle_at_30%_20%,rgba(245,165,36,0.35),transparent_65%)]" />
              <Map className="relative h-6 w-6 text-accent" />
              <span className="absolute bottom-1 right-1.5 font-display text-[10px] font-bold text-accent/80">
                {initial}
              </span>
            </div>
          )}
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-start justify-between gap-2">
            <div className="min-w-0">
              <h3
                className="truncate font-display text-base font-semibold text-text"
                title={world.name}
              >
                {world.name}
              </h3>
              <p
                className="mt-0.5 truncate font-mono text-[10.5px] text-subtle"
                title={t("Nom du dossier du monde")}
              >
                {world.folderName}
              </p>
            </div>
            {world.hardcore && <Badge variant="danger">{t("Hardcore")}</Badge>}
          </div>

          <div className="mt-2.5 flex flex-wrap items-center gap-1.5">
            <Badge variant={versionMismatch ? "warning" : "accent"}>
              <span className="font-mono">{versionLabel}</span>
            </Badge>
            {mode && <Badge variant="neutral">{mode}</Badge>}
            {versionMismatch && (
              <Badge
                variant="warning"
                title={t(
                  "Ce monde a été joué avec la version {version}. Le profil sélectionné utilise la version {profile}, qui sera utilisée au prochain lancement.",
                  {
                    version: world.versionName ?? "",
                    profile: profileVersion ?? "",
                  },
                )}
              >
                <TriangleAlert className="h-3 w-3" />
                {t("Version différente du profil")}
              </Badge>
            )}
          </div>
          {versionMismatch && (
            <p className="mt-2 text-[11px] leading-relaxed text-warning">
              {t(
                "Ce monde a été joué avec la version {version}. Le profil sélectionné utilise la version {profile}, qui sera utilisée au prochain lancement.",
                {
                  version: world.versionName ?? "",
                  profile: profileVersion ?? "",
                },
              )}
            </p>
          )}
        </div>
      </div>

      <dl className="mt-4 grid grid-cols-2 gap-3 border-t border-line/70 pt-3 sm:grid-cols-3">
        <div className="min-w-0">
          <dt className="flex items-center gap-1.5 text-[10.5px] font-medium uppercase tracking-[0.12em] text-subtle">
            <Clock3 className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {t("Temps de jeu")}
          </dt>
          <dd className="mt-1 truncate text-[13px] font-medium text-text">
            {formatDuration(world.playtimeSeconds)}
          </dd>
        </div>
        <div className="min-w-0">
          <dt className="flex items-center gap-1.5 text-[10.5px] font-medium uppercase tracking-[0.12em] text-subtle">
            <CalendarDays className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {t("Dernière partie")}
          </dt>
          <dd
            className="mt-1 truncate text-[13px] font-medium text-text"
            title={lastPlayed}
          >
            {lastPlayed}
          </dd>
        </div>
        <div className="col-span-2 min-w-0 sm:col-span-1">
          <dt className="flex items-center gap-1.5 text-[10.5px] font-medium uppercase tracking-[0.12em] text-subtle">
            <HardDrive className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {t("Taille")}
          </dt>
          <dd className="mt-1 truncate text-[13px] font-medium text-text">
            {formatBytes(world.sizeBytes)}
          </dd>
        </div>
      </dl>
    </Card>
  );
}

function ServerCard({
  server,
  busy,
  onRemove,
  onFavorite,
}: {
  server: ServerInfo;
  busy: boolean;
  onRemove: (server: ServerInfo) => void;
  onFavorite: (server: ServerInfo) => void;
}) {
  const t = useT();
  const initial = (Array.from(server.name.trim())[0] ?? "S").toUpperCase();
  const lastPlayed = server.lastPlayedAt
    ? formatDate(server.lastPlayedAt, { dateStyle: "medium", timeStyle: "short" })
    : t("Jamais");

  return (
    <Card className="flex flex-col p-4">
      <div className="flex items-start gap-3.5">
        <div
          aria-hidden
          className={cn(
            "grid h-11 w-11 shrink-0 place-items-center rounded-2xl border font-display text-sm font-bold",
            server.favorite
              ? "border-accent/25 bg-accent-soft text-accent"
              : "border-line bg-panel-strong text-muted",
          )}
        >
          {server.favorite ? (
            <Star className="h-4 w-4 fill-current" />
          ) : (
            initial
          )}
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-start justify-between gap-2">
            <div className="min-w-0">
              <div className="flex flex-wrap items-center gap-2">
                <h3
                  className="truncate font-display text-base font-semibold text-text"
                  title={server.name}
                >
                  {server.name}
                </h3>
                {server.favorite && (
                  <Badge variant="accent">
                    <Star className="h-3 w-3 fill-current" aria-hidden />
                    {t("Favori")}
                  </Badge>
                )}
              </div>
              <p className="mt-0.5 break-all font-mono text-[11.5px] text-muted">
                {server.address}
              </p>
            </div>
            {server.favorite ? (
              <Button
                variant="ghost"
                size="sm"
                className="h-8 w-8 shrink-0 px-0"
                onClick={() => onRemove(server)}
                disabled={busy}
                aria-label={t("Retirer {name} des favoris", {
                  name: server.name,
                })}
                title={t("Retirer des favoris")}
              >
                <StarOff className="h-3.5 w-3.5" />
              </Button>
            ) : (
              <Button
                variant="secondary"
                size="sm"
                onClick={() => onFavorite(server)}
                disabled={busy}
              >
                <Star className="h-3.5 w-3.5" />
                {t("Ajouter aux favoris")}
              </Button>
            )}
          </div>
        </div>
      </div>

      <dl className="mt-4 grid grid-cols-2 gap-3 border-t border-line/70 pt-3">
        <div className="min-w-0">
          <dt className="flex items-center gap-1.5 text-[10.5px] font-medium uppercase tracking-[0.12em] text-subtle">
            <Clock3 className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {t("Temps de jeu")}
          </dt>
          <dd className="mt-1 truncate text-[13px] font-medium text-text">
            {formatDuration(server.playtimeSeconds)}
          </dd>
        </div>
        <div className="min-w-0">
          <dt className="flex items-center gap-1.5 text-[10.5px] font-medium uppercase tracking-[0.12em] text-subtle">
            <CalendarDays className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {t("Dernière connexion")}
          </dt>
          <dd
            className="mt-1 truncate text-[13px] font-medium text-text"
            title={lastPlayed}
          >
            {lastPlayed}
          </dd>
        </div>
      </dl>
    </Card>
  );
}

function PlayerCountPill({
  status,
  loading,
  failed,
}: {
  status: ServerStatus | null;
  loading: boolean;
  failed: boolean;
}) {
  const t = useT();

  if (failed) {
    return (
      <span
        className="inline-flex items-center gap-2 rounded-full border border-line bg-bg/55 px-3 py-1.5 text-[11.5px] font-medium text-subtle"
        title={t(
          "Le serveur n'a pas répondu. Il est peut-être hors ligne ou en maintenance.",
        )}
      >
        <span aria-hidden className="h-2 w-2 rounded-full bg-subtle" />
        {t("Serveur hors ligne")}
      </span>
    );
  }

  if (!status) {
    return (
      <span
        className="inline-flex items-center gap-2 rounded-full border border-line bg-bg/55 px-3 py-1.5 text-[11.5px] font-medium text-muted"
        role="status"
        aria-live="polite"
      >
        <Loader2 className="h-3 w-3 animate-spin text-accent" aria-hidden />
        {loading ? t("Vérification du serveur…") : t("Serveur hors ligne")}
      </span>
    );
  }

  const active = status.online > 0;
  return (
    <span
      className={cn(
        "inline-flex items-center gap-2 rounded-full border px-3 py-1.5 text-[11.5px] font-semibold tabular-nums",
        active
          ? "border-success/30 bg-success/10 text-success"
          : "border-line bg-bg/55 text-muted",
      )}
      title={t("Nombre de joueurs connectés à Astralith en ce moment.")}
    >
      <span aria-hidden className="relative flex h-2 w-2">
        {active && (
          <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-success opacity-60" />
        )}
        <span
          className={cn(
            "relative inline-flex h-2 w-2 rounded-full",
            active ? "bg-success" : "bg-subtle",
          )}
        />
      </span>
      {t("{online} / {max} joueurs connectés", {
        online: status.online,
        max: status.max,
      })}
    </span>
  );
}

function DefaultServerCard({
  server,
  busy,
  onRemove,
  onFavorite,
  status,
  statusLoading,
  statusFailed,
}: {
  server: ServerInfo;
  busy: boolean;
  onRemove: (server: ServerInfo) => void;
  onFavorite: (server: ServerInfo) => void;
  status: ServerStatus | null;
  statusLoading: boolean;
  statusFailed: boolean;
}) {
  const t = useT();
  const push = useToastStore((state) => state.push);
  const [copied, setCopied] = useState(false);
  const copiedTimer = useRef<number | null>(null);
  const lastPlayed = server.lastPlayedAt
    ? formatDate(server.lastPlayedAt, { dateStyle: "medium", timeStyle: "short" })
    : t("Jamais");

  useEffect(
    () => () => {
      if (copiedTimer.current !== null) window.clearTimeout(copiedTimer.current);
    },
    [],
  );

  async function copyAddress() {
    try {
      await navigator.clipboard.writeText(server.address);
      setCopied(true);
      push({
        tone: "success",
        title: t("Adresse copiée"),
        message: `${server.name} · ${server.address}`,
      });
      if (copiedTimer.current !== null) window.clearTimeout(copiedTimer.current);
      copiedTimer.current = window.setTimeout(() => setCopied(false), 2200);
    } catch {
      push({
        tone: "error",
        title: t("Impossible de copier l'adresse"),
        message: t("Copie l'adresse à la main : {address}", {
          address: server.address,
        }),
      });
    }
  }

  return (
    <Card className="relative overflow-hidden border-accent/25 bg-gradient-to-br from-accent/15 via-panel to-panel p-5 sm:p-6">
      <div
        aria-hidden
        className="pointer-events-none absolute -right-20 -top-24 h-64 w-64 rounded-full bg-accent/20 blur-3xl"
      />
      <div
        aria-hidden
        className="pointer-events-none absolute -bottom-28 -left-16 h-56 w-56 rounded-full bg-[#7c3aed]/20 blur-3xl"
      />
      <div className="relative flex flex-col gap-5 sm:flex-row sm:items-start">
        <div className="relative h-20 w-20 shrink-0 overflow-hidden rounded-2xl border border-accent/30 bg-bg shadow-[0_18px_45px_-18px_rgba(245,165,36,0.65)]">
          {server.iconDataUrl ? (
            <img
              src={server.iconDataUrl}
              alt=""
              className="h-full w-full object-cover"
            />
          ) : (
            <div className="grid h-full w-full place-items-center">
              <Sparkles className="h-7 w-7 text-accent" aria-hidden />
            </div>
          )}
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <Badge variant="accent">
              <Sparkles className="h-3 w-3" aria-hidden />
              {t("Serveur officiel")}
            </Badge>
            {server.favorite && (
              <Badge variant="accent">
                <Star className="h-3 w-3 fill-current" aria-hidden />
                {t("Favori")}
              </Badge>
            )}
            <PlayerCountPill
              status={status}
              loading={statusLoading}
              failed={statusFailed}
            />
          </div>
          <h3 className="mt-2.5 font-display text-2xl font-semibold tracking-tight text-text">
            {server.name}
          </h3>
          <p className="mt-1.5 max-w-xl text-[13px] leading-relaxed text-muted">
            {t(
              "Rejoins l'aventure sur le serveur officiel d'Éclat Launcher : une adresse, un clic dans Minecraft, et c'est parti !",
            )}
          </p>
          <div className="mt-4 flex flex-wrap items-center gap-2">
            <span className="inline-flex min-w-0 items-center gap-2 rounded-xl border border-line bg-bg/55 px-3 py-2 font-mono text-[12.5px] text-text">
              <Server className="h-3.5 w-3.5 shrink-0 text-accent" aria-hidden />
              <span className="break-all">{server.address}</span>
            </span>
            <Button variant="primary" size="sm" onClick={() => void copyAddress()}>
              {copied ? (
                <Check className="h-3.5 w-3.5" aria-hidden />
              ) : (
                <Copy className="h-3.5 w-3.5" aria-hidden />
              )}
              {copied ? t("Adresse copiée") : t("Copier l'adresse")}
            </Button>
            {server.favorite ? (
              <Button
                variant="ghost"
                size="sm"
                className="h-8 w-8 shrink-0 px-0"
                onClick={() => onRemove(server)}
                disabled={busy}
                aria-label={t("Retirer {name} des favoris", { name: server.name })}
                title={t("Retirer des favoris")}
              >
                <StarOff className="h-3.5 w-3.5" />
              </Button>
            ) : (
              <Button
                variant="secondary"
                size="sm"
                onClick={() => onFavorite(server)}
                disabled={busy}
              >
                <Star className="h-3.5 w-3.5" />
                {t("Ajouter aux favoris")}
              </Button>
            )}
          </div>
        </div>
      </div>

      <dl className="relative mt-5 grid grid-cols-2 gap-3 border-t border-line/70 pt-4 sm:grid-cols-3">
        <div className="min-w-0">
          <dt className="flex items-center gap-1.5 text-[10.5px] font-medium uppercase tracking-[0.12em] text-subtle">
            <Clock3 className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {t("Temps de jeu")}
          </dt>
          <dd className="mt-1 truncate text-[13px] font-medium text-text">
            {formatDuration(server.playtimeSeconds)}
          </dd>
        </div>
        <div className="min-w-0">
          <dt className="flex items-center gap-1.5 text-[10.5px] font-medium uppercase tracking-[0.12em] text-subtle">
            <CalendarDays className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {t("Dernière connexion")}
          </dt>
          <dd
            className="mt-1 truncate text-[13px] font-medium text-text"
            title={lastPlayed}
          >
            {lastPlayed}
          </dd>
        </div>
        <div className="col-span-2 min-w-0 sm:col-span-1">
          <dt className="flex items-center gap-1.5 text-[10.5px] font-medium uppercase tracking-[0.12em] text-subtle">
            <Gamepad2 className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {t("En jeu")}
          </dt>
          <dd className="mt-1 flex items-start gap-1.5 text-[12px] font-medium leading-snug text-muted">
            <Check className="mt-0.5 h-3.5 w-3.5 shrink-0 text-success" aria-hidden />
            <span>{t("Déjà présent dans ta liste Multijoueur de Minecraft.")}</span>
          </dd>
        </div>
      </dl>
    </Card>
  );
}

export function WorldsServersPage() {
  const t = useT();
  const activeProfile = useAppStore((state) => state.activeProfile);
  const push = useToastStore((state) => state.push);
  const profileId = activeProfile?.id ?? null;

  const [tab, setTab] = useState<Tab>("worlds");
  const [worlds, setWorlds] = useState<WorldInfo[]>([]);
  const [servers, setServers] = useState<ServerInfo[]>([]);
  const [worldsLoading, setWorldsLoading] = useState(true);
  const [serversLoading, setServersLoading] = useState(true);
  const [worldsError, setWorldsError] = useState<string | null>(null);
  const [serversError, setServersError] = useState<string | null>(null);
  const [serverStatus, setServerStatus] = useState<ServerStatus | null>(null);
  const [serverStatusLoading, setServerStatusLoading] = useState(false);
  const [serverStatusFailed, setServerStatusFailed] = useState(false);

  const worldsRequest = useRef(0);
  const serversRequest = useRef(0);
  const statusRequest = useRef(0);

  const [dialogOpen, setDialogOpen] = useState(false);
  const [dialogSource, setDialogSource] = useState<ServerInfo | null>(null);
  const [formName, setFormName] = useState("");
  const [formAddress, setFormAddress] = useState("");
  const [formError, setFormError] = useState<string | null>(null);
  const [formBusy, setFormBusy] = useState(false);

  const [confirmRemove, setConfirmRemove] = useState<ServerInfo | null>(null);
  const [removeError, setRemoveError] = useState<string | null>(null);
  const [removeBusy, setRemoveBusy] = useState(false);

  const loadWorlds = useCallback(async (id: string) => {
    const request = ++worldsRequest.current;
    setWorldsLoading(true);
    setWorldsError(null);
    try {
      const list = await ipc.listWorlds(id);
      if (request === worldsRequest.current) setWorlds(list);
    } catch (err) {
      if (request === worldsRequest.current) {
        setWorldsError(errorMessage(err));
      }
    } finally {
      if (request === worldsRequest.current) setWorldsLoading(false);
    }
  }, []);

  const loadServers = useCallback(async (id: string) => {
    const request = ++serversRequest.current;
    setServersLoading(true);
    setServersError(null);
    try {
      const list = await ipc.listServers(id);
      if (request === serversRequest.current) setServers(list);
    } catch (err) {
      if (request === serversRequest.current) {
        setServersError(errorMessage(err));
      }
    } finally {
      if (request === serversRequest.current) setServersLoading(false);
    }
  }, []);

  const loadServerStatus = useCallback(async () => {
    const request = ++statusRequest.current;
    setServerStatusLoading(true);
    try {
      const status = await ipc.getDefaultServerStatus();
      if (request !== statusRequest.current) return;
      setServerStatus(status);
      setServerStatusFailed(false);
    } catch {
      if (request !== statusRequest.current) return;
      setServerStatus(null);
      setServerStatusFailed(true);
    } finally {
      if (request === statusRequest.current) setServerStatusLoading(false);
    }
  }, []);

  useEffect(() => {
    if (!profileId || tab !== "servers") {
      statusRequest.current += 1;
      setServerStatusLoading(false);
      return;
    }
    void loadServerStatus();
    const timer = window.setInterval(() => void loadServerStatus(), 60_000);
    return () => {
      window.clearInterval(timer);
      statusRequest.current += 1;
    };
  }, [profileId, tab, loadServerStatus]);

  useEffect(() => {
    if (!profileId) {
      worldsRequest.current += 1;
      serversRequest.current += 1;
      setWorlds([]);
      setServers([]);
      setWorldsLoading(false);
      setServersLoading(false);
      setWorldsError(null);
      setServersError(null);
      return;
    }
    setWorlds([]);
    setServers([]);
    void loadWorlds(profileId);
    void loadServers(profileId);
  }, [profileId, loadWorlds, loadServers]);

  const refreshing =
    (tab === "worlds" && worldsLoading) || (tab === "servers" && serversLoading);

  function refreshAll() {
    if (!profileId) return;
    void loadWorlds(profileId);
    void loadServers(profileId);
    void loadServerStatus();
  }

  function openAddDialog() {
    setDialogSource(null);
    setFormName("");
    setFormAddress("");
    setFormError(null);
    setDialogOpen(true);
  }

  function openFavoriteDialog(server: ServerInfo) {
    setDialogSource(server);
    setFormName(server.name);
    setFormAddress(server.address);
    setFormError(null);
    setDialogOpen(true);
  }

  async function submitFavorite(event: FormEvent) {
    event.preventDefault();
    if (!profileId || formBusy) return;
    const name = formName.trim();
    const address = formAddress.trim();
    if (!name) {
      setFormError(t("Le nom du serveur est obligatoire."));
      return;
    }
    if (Array.from(name).length > 32) {
      setFormError(t("Le nom du serveur ne doit pas dépasser 32 caractères."));
      return;
    }
    if (!address) {
      setFormError(t("L'adresse du serveur est obligatoire."));
      return;
    }
    setFormBusy(true);
    setFormError(null);
    try {
      const saved = await ipc.addServerFavorite(profileId, name, address);
      setDialogOpen(false);
      setTab("servers");
      push({
        tone: "success",
        title: t("Serveur ajouté aux favoris"),
        message: `${saved.name} · ${saved.address}`,
      });
      await loadServers(profileId);
    } catch (err) {
      setFormError(errorMessage(err));
    } finally {
      setFormBusy(false);
    }
  }

  function openRemoveDialog(server: ServerInfo) {
    setRemoveError(null);
    setConfirmRemove(server);
  }

  async function submitRemoveFavorite() {
    if (!profileId || !confirmRemove || removeBusy) return;
    const target = confirmRemove;
    setRemoveBusy(true);
    setRemoveError(null);
    try {
      await ipc.removeServerFavorite(profileId, target.address);
      setConfirmRemove(null);
      push({
        tone: "success",
        title: t("Serveur retiré des favoris"),
        message: target.name,
      });
      await loadServers(profileId);
    } catch (err) {
      setRemoveError(errorMessage(err));
    } finally {
      setRemoveBusy(false);
    }
  }

  const showEmptyProfile = !activeProfile;
  const featuredServer = servers.find((server) => server.defaultServer) ?? null;
  const otherServers = servers.filter((server) => !server.defaultServer);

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
              {t("Mondes & Serveurs")}
            </h1>
            <Badge variant="accent">{t("Local")}</Badge>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            {t(
              "Retrouve tes mondes solo et tes serveurs : version, temps de jeu et dernière visite.",
            )}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="ghost"
            size="sm"
            onClick={refreshAll}
            disabled={!profileId || refreshing}
          >
            <RefreshCw
              className={cn("h-3.5 w-3.5", refreshing && "animate-spin")}
              aria-hidden
            />
            {t("Actualiser")}
          </Button>
          <Button
            variant="primary"
            size="md"
            onClick={openAddDialog}
            disabled={!profileId || formBusy || removeBusy}
          >
            <Plus className="h-4 w-4" aria-hidden />
            {t("Ajouter un serveur")}
          </Button>
        </div>
      </header>

      {showEmptyProfile ? (
        <Card className="p-6">
          <p className="text-sm text-muted">
            {t(
              "Choisis une version dans l'onglet Versions pour afficher tes mondes et tes serveurs.",
            )}
          </p>
        </Card>
      ) : (
        <>
          <div
            role="tablist"
            aria-label={t("Catégories")}
            className="inline-flex rounded-xl border border-line bg-bg/40 p-1"
          >
            <button
              type="button"
              role="tab"
              id="worlds-tab"
              aria-selected={tab === "worlds"}
              aria-controls="worlds-panel"
              onClick={() => setTab("worlds")}
              className={cn(
                "inline-flex items-center gap-2 rounded-lg px-3.5 py-2 text-[12.5px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
                tab === "worlds"
                  ? "bg-accent-soft text-accent"
                  : "text-muted hover:bg-white/[0.04] hover:text-text",
              )}
            >
              <Map className="h-4 w-4" aria-hidden />
              {t("Mondes")}
              <span
                className={cn(
                  "rounded-full px-1.5 py-0.5 text-[10px] font-semibold tabular-nums",
                  tab === "worlds"
                    ? "bg-accent/15 text-accent"
                    : "bg-panel-strong text-subtle",
                )}
              >
                {worldsLoading ? "…" : worlds.length}
              </span>
            </button>
            <button
              type="button"
              role="tab"
              id="servers-tab"
              aria-selected={tab === "servers"}
              aria-controls="servers-panel"
              onClick={() => setTab("servers")}
              className={cn(
                "inline-flex items-center gap-2 rounded-lg px-3.5 py-2 text-[12.5px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
                tab === "servers"
                  ? "bg-accent-soft text-accent"
                  : "text-muted hover:bg-white/[0.04] hover:text-text",
              )}
            >
              <Server className="h-4 w-4" aria-hidden />
              {t("Serveurs")}
              <span
                className={cn(
                  "rounded-full px-1.5 py-0.5 text-[10px] font-semibold tabular-nums",
                  tab === "servers"
                    ? "bg-accent/15 text-accent"
                    : "bg-panel-strong text-subtle",
                )}
              >
                {serversLoading ? "…" : servers.length}
              </span>
            </button>
          </div>

          {tab === "worlds" ? (
            <div
              role="tabpanel"
              id="worlds-panel"
              aria-labelledby="worlds-tab"
              className="space-y-4"
            >
              <div className="flex items-start gap-2 rounded-xl border border-line bg-panel/45 px-3.5 py-2.5 text-[11.5px] leading-relaxed text-subtle">
                <Info className="mt-0.5 h-3.5 w-3.5 shrink-0 text-accent" aria-hidden />
                <p>
                  {t(
                    "Le temps de jeu est lu dans les statistiques enregistrées par Minecraft pour chaque monde.",
                  )}
                </p>
              </div>

              {worldsLoading ? (
                <Card
                  className="flex items-center justify-center gap-2.5 p-10 text-[12.5px] text-muted"
                  role="status"
                  aria-live="polite"
                >
                  <Loader2 className="h-4 w-4 animate-spin text-accent" aria-hidden />
                  {t("Chargement…")}
                </Card>
              ) : worldsError ? (
                <Card
                  className="border-danger/25 bg-danger/5 p-4"
                  role="alert"
                >
                  <div className="flex items-start gap-2.5">
                    <CircleAlert
                      className="mt-0.5 h-4 w-4 shrink-0 text-danger"
                      aria-hidden
                    />
                    <div className="min-w-0 flex-1">
                      <p className="text-[12.5px] leading-relaxed text-danger">
                        {worldsError}
                      </p>
                      <Button
                        variant="secondary"
                        size="sm"
                        className="mt-3"
                        onClick={() => profileId && void loadWorlds(profileId)}
                      >
                        <RefreshCw className="h-3.5 w-3.5" aria-hidden />
                        {t("Réessayer")}
                      </Button>
                    </div>
                  </div>
                </Card>
              ) : worlds.length === 0 ? (
                <Card className="flex flex-col items-center justify-center border-dashed px-4 py-12 text-center">
                  <div className="grid h-11 w-11 place-items-center rounded-2xl border border-line bg-panel-strong text-subtle">
                    <Map className="h-5 w-5" aria-hidden />
                  </div>
                  <p className="mt-3 text-sm font-medium text-text">
                    {t("Aucun monde détecté")}
                  </p>
                  <p className="mt-1 max-w-md text-xs leading-relaxed text-subtle">
                    {t(
                      "Les mondes apparaissent ici après avoir joué avec le profil sélectionné. Lance une partie et crée ou ouvre un monde.",
                    )}
                  </p>
                </Card>
              ) : (
                <div className="grid gap-3 lg:grid-cols-2">
                  {worlds.map((world) => (
                    <WorldCard
                      key={world.folderName}
                      world={world}
                      profileVersion={activeProfile?.mcVersion ?? null}
                    />
                  ))}
                </div>
              )}
            </div>
          ) : (
            <div
              role="tabpanel"
              id="servers-panel"
              aria-labelledby="servers-tab"
              className="space-y-4"
            >
              <div className="flex items-start gap-2 rounded-xl border border-line bg-panel/45 px-3.5 py-2.5 text-[11.5px] leading-relaxed text-subtle">
                <Info className="mt-0.5 h-3.5 w-3.5 shrink-0 text-accent" aria-hidden />
                <p>
                  {t(
                    "Le temps de jeu par serveur est calculé à partir du journal de Minecraft, à la fin d'une partie ou à la prochaine ouverture du launcher.",
                  )}
                </p>
              </div>

              {serversLoading ? (
                <Card
                  className="flex items-center justify-center gap-2.5 p-10 text-[12.5px] text-muted"
                  role="status"
                  aria-live="polite"
                >
                  <Loader2 className="h-4 w-4 animate-spin text-accent" aria-hidden />
                  {t("Chargement…")}
                </Card>
              ) : serversError ? (
                <Card
                  className="border-danger/25 bg-danger/5 p-4"
                  role="alert"
                >
                  <div className="flex items-start gap-2.5">
                    <CircleAlert
                      className="mt-0.5 h-4 w-4 shrink-0 text-danger"
                      aria-hidden
                    />
                    <div className="min-w-0 flex-1">
                      <p className="text-[12.5px] leading-relaxed text-danger">
                        {serversError}
                      </p>
                      <Button
                        variant="secondary"
                        size="sm"
                        className="mt-3"
                        onClick={() => profileId && void loadServers(profileId)}
                      >
                        <RefreshCw className="h-3.5 w-3.5" aria-hidden />
                        {t("Réessayer")}
                      </Button>
                    </div>
                  </div>
                </Card>
              ) : servers.length === 0 ? (
                <Card className="flex flex-col items-center justify-center border-dashed px-4 py-12 text-center">
                  <div className="grid h-11 w-11 place-items-center rounded-2xl border border-line bg-panel-strong text-subtle">
                    <Server className="h-5 w-5" aria-hidden />
                  </div>
                  <p className="mt-3 text-sm font-medium text-text">
                    {t("Aucun serveur enregistré")}
                  </p>
                  <p className="mt-1 max-w-md text-xs leading-relaxed text-subtle">
                    {t(
                      "Ajoute un serveur favori pour le retrouver ici. Le temps de jeu s'affiche après une connexion avec le launcher ouvert.",
                    )}
                  </p>
                  <Button
                    variant="secondary"
                    size="sm"
                    className="mt-4"
                    onClick={openAddDialog}
                  >
                    <Plus className="h-3.5 w-3.5" aria-hidden />
                    {t("Ajouter un serveur")}
                  </Button>
                </Card>
              ) : (
                <div className="space-y-4">
                  {featuredServer && (
                    <DefaultServerCard
                      server={featuredServer}
                      busy={removeBusy || formBusy}
                      onRemove={openRemoveDialog}
                      onFavorite={openFavoriteDialog}
                      status={serverStatus}
                      statusLoading={serverStatusLoading}
                      statusFailed={serverStatusFailed}
                    />
                  )}
                  {otherServers.length === 0 ? (
                    <Card className="flex flex-col items-center justify-center border-dashed px-4 py-8 text-center">
                      <p className="text-sm font-medium text-text">
                        {t("Aucun autre serveur enregistré")}
                      </p>
                      <p className="mt-1 max-w-md text-xs leading-relaxed text-subtle">
                        {t(
                          "Ajoute un serveur favori pour le retrouver ici. Le temps de jeu s'affiche après une connexion avec le launcher ouvert.",
                        )}
                      </p>
                      <Button
                        variant="secondary"
                        size="sm"
                        className="mt-4"
                        onClick={openAddDialog}
                      >
                        <Plus className="h-3.5 w-3.5" aria-hidden />
                        {t("Ajouter un serveur")}
                      </Button>
                    </Card>
                  ) : (
                    <div className="grid gap-3 lg:grid-cols-2">
                      {otherServers.map((server) => (
                        <ServerCard
                          key={server.address}
                          server={server}
                          busy={removeBusy || formBusy}
                          onRemove={openRemoveDialog}
                          onFavorite={openFavoriteDialog}
                        />
                      ))}
                    </div>
                  )}
                </div>
              )}
            </div>
          )}
        </>
      )}

      <Dialog
        open={dialogOpen}
        onOpenChange={(open) => {
          if (formBusy) return;
          setDialogOpen(open);
          if (!open) setFormError(null);
        }}
      >
        <DialogContent>
          <Badge variant={dialogSource ? "accent" : "neutral"}>
            {dialogSource ? t("Favoris") : t("Nouveau serveur")}
          </Badge>
          <DialogTitle className="mt-3 font-display text-xl font-semibold">
            {dialogSource
              ? t("Ajouter aux favoris")
              : t("Ajouter un serveur favori")}
          </DialogTitle>
          <DialogDescription className="mt-1.5 text-sm leading-relaxed">
            {t(
              "Le serveur sera enregistré dans tes favoris pour le retrouver facilement. Son adresse sert à associer le temps de jeu enregistré.",
            )}
          </DialogDescription>
          <form onSubmit={submitFavorite}>
            <div className="mt-5 space-y-4">
              <Field label={t("Nom")} hint={t("1 à 32 caractères.")}>
                <Input
                  value={formName}
                  onChange={(event) => setFormName(event.target.value)}
                  maxLength={32}
                  placeholder={t("Mon serveur préféré")}
                  disabled={formBusy}
                  autoFocus
                />
              </Field>
              <Field
                label={t("Adresse")}
                hint={t(
                  "Adresse ou IP du serveur, avec le port si nécessaire (ex. play.exemple.fr:25565).",
                )}
              >
                <Input
                  value={formAddress}
                  onChange={(event) => setFormAddress(event.target.value)}
                  placeholder={t("play.exemple.fr:25565")}
                  disabled={formBusy}
                  spellCheck={false}
                  autoCapitalize="none"
                  className="font-mono text-[13px]"
                />
              </Field>
              {formError && (
                <p
                  role="alert"
                  aria-live="assertive"
                  className="rounded-xl border border-danger/20 bg-danger/10 px-3 py-2.5 text-[12px] leading-relaxed text-danger"
                >
                  {formError}
                </p>
              )}
            </div>
            <DialogActions>
              <DialogClose asChild>
                <Button variant="secondary" size="sm" disabled={formBusy}>
                  {t("Annuler")}
                </Button>
              </DialogClose>
              <Button
                type="submit"
                variant="primary"
                size="sm"
                disabled={formBusy}
              >
                {formBusy && <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden />}
                {formBusy ? t("Ajout…") : t("Ajouter")}
              </Button>
            </DialogActions>
          </form>
        </DialogContent>
      </Dialog>

      <Dialog
        open={confirmRemove !== null}
        onOpenChange={(open) => {
          if (removeBusy) return;
          if (!open) {
            setConfirmRemove(null);
            setRemoveError(null);
          }
        }}
      >
        <DialogContent>
          <Badge variant="warning">{t("Favoris")}</Badge>
          <DialogTitle className="mt-3 font-display text-xl font-semibold">
            {t("Retirer ce serveur des favoris ?")}
          </DialogTitle>
          <DialogDescription className="mt-2 text-sm leading-relaxed">
            {t(
              "{name} ({address}) ne sera plus dans tes favoris. Le temps de jeu enregistré est conservé.",
              {
                name: confirmRemove?.name ?? "",
                address: confirmRemove?.address ?? "",
              },
            )}
          </DialogDescription>
          {removeError && (
            <p
              role="alert"
              aria-live="assertive"
              className="mt-4 rounded-xl border border-danger/20 bg-danger/10 px-3 py-2.5 text-[12px] leading-relaxed text-danger"
            >
              {removeError}
            </p>
          )}
          <DialogActions>
            <DialogClose asChild>
              <Button variant="ghost" size="sm" disabled={removeBusy}>
                {t("Annuler")}
              </Button>
            </DialogClose>
            <Button
              variant="danger"
              size="sm"
              onClick={() => void submitRemoveFavorite()}
              disabled={removeBusy}
            >
              {removeBusy && <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden />}
              {removeBusy ? t("Retrait…") : t("Retirer")}
            </Button>
          </DialogActions>
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
