import { useState } from "react";
import type { FormEvent } from "react";
import {
  Archive,
  BarChart3,
  Download,
  FileText,
  Globe,
  Home,
  Layers3,
  Newspaper,
  Package,
  Palette,
  Pencil,
  Puzzle,
  Settings,
  Shirt,
  Sparkles,
  Sun,
  Trophy,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { NavLink } from "react-router-dom";
import { latestChangelogVersion } from "../../lib/changelog";
import { cn } from "../../lib/cn";
import { useT } from "../../lib/i18n";
import { errorMessage } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useToastStore } from "../../stores/toasts";
import { Button } from "../ui/Button";
import {
  Dialog,
  DialogActions,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "../ui/Dialog";
import { Field, Input } from "../ui/Input";

interface NavItem {
  to: string;
  label: string;
  icon: LucideIcon;
  end?: boolean;
  dot?: boolean;
}

interface NavGroup {
  label: string;
  items: NavItem[];
}

const PLAYER_NAME_PATTERN = /^[A-Za-z0-9_]{3,16}$/;

export function Sidebar() {
  const t = useT();
  const profile = useAppStore((state) => state.activeProfile);
  const settings = useAppStore((state) => state.settings);
  const appVersion = useAppStore((state) => state.appVersion);
  const updateSettings = useAppStore((state) => state.updateSettings);
  const syncActiveProfile = useAppStore((state) => state.syncActiveProfile);
  const push = useToastStore((state) => state.push);

  const [renaming, setRenaming] = useState(false);
  const [pseudo, setPseudo] = useState("");
  const [renameError, setRenameError] = useState<string | null>(null);
  const [renameBusy, setRenameBusy] = useState(false);

  const playerName = profile?.playerName ?? settings.localUsername;
  const initial = (Array.from(playerName.trim())[0] ?? "J").toUpperCase();
  const latestChangelog = latestChangelogVersion();
  const hasUnseenChangelog =
    latestChangelog !== "" &&
    settings.seenChangelogVersion !== latestChangelog;

  const groups: NavGroup[] = [
    {
      label: t("Jouer"),
      items: [
        { to: "/", label: t("Accueil"), icon: Home, end: true },
        { to: "/versions", label: t("Versions"), icon: Layers3 },
        { to: "/skins", label: t("Skins"), icon: Shirt },
        {
          to: "/worlds",
          label: t("Mondes & Serveurs"),
          icon: Globe,
        },
        { to: "/mods", label: t("Mods"), icon: Puzzle },
        { to: "/modpacks", label: t("Modpacks"), icon: Package },
        { to: "/textures", label: t("Packs de textures"), icon: Palette },
        { to: "/shaders", label: t("Shaders"), icon: Sun },
      ],
    },
    {
      label: t("Progression"),
      items: [
        { to: "/stats", label: t("Statistiques"), icon: BarChart3 },
        ...(settings.badgesEnabled
          ? [{ to: "/badges", label: t("Badges"), icon: Trophy }]
          : []),
      ],
    },
    {
      label: t("Outils"),
      items: [
        { to: "/downloads", label: t("Téléchargements"), icon: Download },
        { to: "/logs", label: t("Journaux"), icon: FileText },
        { to: "/backups", label: t("Sauvegardes"), icon: Archive },
      ],
    },
  ];

  function openRename() {
    setPseudo(playerName);
    setRenameError(null);
    setRenaming(true);
  }

  async function submitRename(event: FormEvent) {
    event.preventDefault();
    const trimmed = pseudo.trim();
    if (!PLAYER_NAME_PATTERN.test(trimmed)) {
      setRenameError(t("Le pseudo doit contenir 3 à 16 lettres, chiffres ou tirets bas."));
      return;
    }
    setRenameBusy(true);
    setRenameError(null);
    try {
      await syncActiveProfile({ playerName: trimmed });
      await updateSettings({ localUsername: trimmed });
      const saveError = useAppStore.getState().saveError;
      if (saveError) {
        setRenameError(saveError);
        return;
      }
      push({
        tone: "success",
        title: t("Pseudo modifié"),
        message: t("Tu t'appelleras {name} dans Minecraft.", { name: trimmed }),
      });
      setRenaming(false);
    } catch (error) {
      setRenameError(errorMessage(error));
    } finally {
      setRenameBusy(false);
    }
  }

  return (
    <>
      <aside className="sidebar flex w-[244px] shrink-0 flex-col overflow-hidden border-r border-line bg-bg-elevated/45">
        <div className="sidebar-profile shrink-0 p-3">
          <div className="sidebar-profile-card group flex items-center rounded-xl border border-line bg-panel/60 transition-all duration-200 hover:border-line-strong hover:bg-panel">
            <div className="sidebar-profile-link flex min-w-0 flex-1 items-center gap-3 p-2.5">
              <div className="sidebar-avatar grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-gradient-to-br from-accent to-[#e5761a] font-display text-sm font-bold text-accent-contrast shadow-lg transition-transform duration-300 group-hover:scale-105 group-hover:rotate-3">
                {initial}
              </div>
              <div className="min-w-0 flex-1">
                <p
                  className="truncate font-display text-[13px] font-semibold text-text"
                  title={playerName}
                >
                  {playerName}
                </p>
              </div>
            </div>
            <button
              type="button"
              onClick={openRename}
              aria-label={t("Changer de pseudo")}
              title={t("Changer de pseudo")}
              className="mr-2 grid h-7 w-7 shrink-0 place-items-center rounded-lg text-subtle transition-colors hover:bg-white/[0.06] hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
            >
              <Pencil className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>

        <div className="sidebar-scroll min-h-0 flex-1 overflow-y-auto overflow-x-hidden px-3 pb-3">
          <nav aria-label={t("Navigation principale")} className="sidebar-nav">
            {groups.map((group) => (
              <div key={group.label} className="sidebar-group mt-4 first:mt-1">
                <p className="sidebar-group-label px-3 pb-1.5 text-[10px] font-semibold uppercase tracking-[0.2em] text-subtle">
                  {group.label}
                </p>
                <div className="space-y-0.5">
                  {group.items.map((item) => (
                    <NavLink
                      key={item.to}
                      to={item.to}
                      end={item.end}
                      title={
                        item.dot
                          ? t("Nouvelles notes de version disponibles")
                          : undefined
                      }
                      className={({ isActive }) =>
                        cn(
                          "sidebar-item group relative flex items-center gap-3 rounded-xl px-3 py-2.5 text-[13px] font-medium transition-colors duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
                          isActive
                            ? "bg-accent-soft text-accent"
                            : "text-muted hover:bg-white/[0.04] hover:text-text",
                        )
                      }
                    >
                      {({ isActive }) => (
                        <>
                          {isActive && (
                            <span className="animate-eclat-bar absolute left-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-full bg-accent" />
                          )}
                          <item.icon
                            className={cn(
                              "h-[18px] w-[18px] shrink-0 transition-transform duration-200 group-hover:scale-110",
                              isActive
                                ? "text-accent"
                                : "text-subtle group-hover:text-muted",
                            )}
                          />
                          {item.label}
                          {item.dot && (
                            <>
                              <span
                                aria-hidden
                                className="ml-auto h-2 w-2 shrink-0 rounded-full bg-accent shadow-[0_0_8px_var(--accent)]"
                              />
                              <span className="sr-only">
                                {t("Nouvelles notes de version disponibles")}
                              </span>
                            </>
                          )}
                        </>
                      )}
                    </NavLink>
                  ))}
                </div>
              </div>
            ))}
          </nav>

          <div className="sidebar-note mt-4 rounded-xl border border-line bg-panel/45 p-3">
            <p className="text-[10px] leading-relaxed text-subtle">
              {t("Projet indépendant. Non affilié à Mojang ou Microsoft.")}
            </p>
          </div>
        </div>

        <div className="sidebar-footer shrink-0 border-t border-line px-3 pb-4 pt-3">
          <NavLink
            to="/changelog"
            title={
              hasUnseenChangelog
                ? t("Nouvelles notes de version disponibles")
                : undefined
            }
            className={({ isActive }) =>
              cn(
                "sidebar-item group relative flex items-center gap-3 rounded-xl px-3 py-2.5 text-[13px] font-medium transition-colors duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
                isActive
                  ? "bg-accent-soft text-accent"
                  : "text-muted hover:bg-white/[0.04] hover:text-text",
              )
            }
          >
            {({ isActive }) => (
              <>
                {isActive && (
                  <span className="animate-eclat-bar absolute left-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-full bg-accent" />
                )}
                <Newspaper
                  className={cn(
                    "h-[18px] w-[18px] shrink-0 transition-transform duration-200 group-hover:scale-110",
                    isActive ? "text-accent" : "text-subtle group-hover:text-muted",
                  )}
                />
                {t("Nouveautés")}
                {hasUnseenChangelog && (
                  <>
                    <span
                      aria-hidden
                      className="ml-auto h-2 w-2 shrink-0 rounded-full bg-accent shadow-[0_0_8px_var(--accent)]"
                    />
                    <span className="sr-only">
                      {t("Nouvelles notes de version disponibles")}
                    </span>
                  </>
                )}
              </>
            )}
          </NavLink>

          <NavLink
            to="/settings"
            className={({ isActive }) =>
              cn(
                "sidebar-item group relative mt-0.5 flex items-center gap-3 rounded-xl px-3 py-2.5 text-[13px] font-medium transition-colors duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
                isActive
                  ? "bg-accent-soft text-accent"
                  : "text-muted hover:bg-white/[0.04] hover:text-text",
              )
            }
          >
            {({ isActive }) => (
              <>
                {isActive && (
                  <span className="animate-eclat-bar absolute left-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-full bg-accent" />
                )}
                <Settings
                  className={cn(
                    "h-[18px] w-[18px] shrink-0 transition-transform duration-200 group-hover:rotate-45",
                    isActive ? "text-accent" : "text-subtle group-hover:text-muted",
                  )}
                />
                {t("Paramètres")}
              </>
            )}
          </NavLink>

          <div className="sidebar-credits mt-3 flex items-center justify-between gap-2 px-1">
            <span className="flex items-center gap-1.5 text-[10.5px] tracking-wide text-subtle">
              <Sparkles className="h-3 w-3 text-accent" />
              {t("Créé par")}{" "}
              <span className="font-semibold text-muted">Rudy</span>
            </span>
            {appVersion && (
              <span className="text-[10px] text-subtle">v{appVersion}</span>
            )}
          </div>
        </div>
      </aside>

      <Dialog
        open={renaming}
        onOpenChange={(open) => {
          if (!renameBusy) setRenaming(open);
        }}
      >
        <DialogContent className="w-[min(92vw,420px)]">
          <form onSubmit={submitRename}>
            <DialogTitle className="font-display text-xl font-semibold">
              {t("Changer de pseudo")}
            </DialogTitle>
            <DialogDescription className="mt-1.5 text-sm leading-relaxed">
              {t(
                "C'est le nom affiché dans Minecraft et en haut à gauche du launcher. Tu peux le changer à tout moment.",
              )}
            </DialogDescription>

            <div className="mt-5 space-y-4">
              <Field
                label={t("Pseudo")}
                hint={t("3 à 16 lettres, chiffres ou tirets bas.")}
              >
                <Input
                  value={pseudo}
                  onChange={(event) => setPseudo(event.target.value)}
                  maxLength={16}
                  placeholder="Rudy_26"
                  aria-invalid={renameError ? true : undefined}
                  autoFocus
                />
              </Field>

              {renameError && (
                <p
                  role="alert"
                  aria-live="assertive"
                  className="rounded-xl border border-danger/20 bg-danger/10 px-3 py-2.5 text-[12px] text-danger"
                >
                  {renameError}
                </p>
              )}
            </div>

            <DialogActions>
              <DialogClose asChild>
                <Button variant="secondary" size="sm" disabled={renameBusy}>
                  {t("Annuler")}
                </Button>
              </DialogClose>
              <Button
                type="submit"
                variant="primary"
                size="sm"
                disabled={renameBusy}
              >
                {renameBusy ? t("Enregistrement…") : t("Enregistrer")}
              </Button>
            </DialogActions>
          </form>
        </DialogContent>
      </Dialog>
    </>
  );
}
