import { useState } from "react";
import type { FormEvent } from "react";
import {
  Archive,
  BarChart3,
  Cpu,
  Download,
  FileText,
  Gauge,
  Home,
  Layers3,
  Pencil,
  Puzzle,
  Settings,
  Sparkles,
  Trophy,
  UserRound,
  Users,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { Link, NavLink } from "react-router-dom";
import { cn } from "../../lib/cn";
import { errorMessage } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useToastStore } from "../../stores/toasts";
import type { NewProfile } from "../../types";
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
}

interface NavGroup {
  label: string;
  items: NavItem[];
}

const PLAYER_NAME_PATTERN = /^[A-Za-z0-9_]{3,16}$/;

const baseGroups: NavGroup[] = [
  {
    label: "Jouer",
    items: [
      { to: "/", label: "Accueil", icon: Home, end: true },
      { to: "/profiles", label: "Profils", icon: Users },
      { to: "/versions", label: "Versions", icon: Layers3 },
      { to: "/mods", label: "Mods", icon: Puzzle },
    ],
  },
  {
    label: "Optimiser",
    items: [
      { to: "/optimize", label: "Optimisation", icon: Gauge },
      { to: "/hardware", label: "Matériel", icon: Cpu },
    ],
  },
  {
    label: "Outils",
    items: [
      { to: "/downloads", label: "Téléchargements", icon: Download },
      { to: "/logs", label: "Journaux", icon: FileText },
      { to: "/backups", label: "Sauvegardes", icon: Archive },
    ],
  },
];

export function Sidebar() {
  const profile = useAppStore((state) => state.activeProfile);
  const settings = useAppStore((state) => state.settings);
  const updateProfile = useAppStore((state) => state.updateProfile);
  const push = useToastStore((state) => state.push);

  const [renaming, setRenaming] = useState(false);
  const [pseudo, setPseudo] = useState("");
  const [renameError, setRenameError] = useState<string | null>(null);
  const [renameBusy, setRenameBusy] = useState(false);

  const initial = (Array.from((profile?.name ?? "É").trim())[0] ?? "É").toUpperCase();
  const playerName = profile?.playerName ?? settings.localUsername;
  const groups: NavGroup[] = [
    baseGroups[0],
    {
      label: "Progression",
      items: [
        { to: "/stats", label: "Statistiques", icon: BarChart3 },
        ...(settings.badgesEnabled
          ? [{ to: "/badges", label: "Badges", icon: Trophy }]
          : []),
      ],
    },
    ...baseGroups.slice(1),
  ];

  function openRename() {
    if (!profile) return;
    setPseudo(profile.playerName ?? settings.localUsername);
    setRenameError(null);
    setRenaming(true);
  }

  async function submitRename(event: FormEvent) {
    event.preventDefault();
    if (!profile) return;
    const trimmed = pseudo.trim();
    if (!PLAYER_NAME_PATTERN.test(trimmed)) {
      setRenameError(
        "Le pseudo en jeu doit contenir 3 à 16 lettres, chiffres ou tirets bas.",
      );
      return;
    }
    const input: NewProfile = {
      name: profile.name,
      playerName: trimmed,
      description: profile.description,
      mcVersion: profile.mcVersion,
      loader: profile.loader,
      loaderVersion: profile.loaderVersion,
      ramMb: profile.ramMb,
    };
    setRenameBusy(true);
    setRenameError(null);
    try {
      await updateProfile(profile.id, input);
      push({
        tone: "success",
        title: "Pseudo en jeu modifié",
        message: `Tu t'appelleras ${trimmed} dans Minecraft avec ce profil.`,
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
            <Link
              to="/profiles"
              className="sidebar-profile-link flex min-w-0 flex-1 items-center gap-3 rounded-xl p-2.5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
            >
              <div className="sidebar-avatar grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-gradient-to-br from-accent to-[#e5761a] font-display text-sm font-bold text-accent-contrast shadow-lg transition-transform duration-300 group-hover:scale-105 group-hover:rotate-3">
                {initial}
              </div>
              <div className="min-w-0 flex-1">
                <p className="truncate text-[13px] font-medium text-text">
                  {profile?.name ?? "Aucun profil"}
                </p>
                <p
                  className="mt-0.5 flex items-center gap-1 truncate text-[11px] text-subtle"
                  title="Pseudo en jeu"
                >
                  {profile ? (
                    <>
                      <UserRound className="h-3 w-3 shrink-0" />
                      <span className="truncate">{playerName}</span>
                    </>
                  ) : (
                    "Crée un profil pour jouer"
                  )}
                </p>
              </div>
            </Link>
            {profile && (
              <button
                type="button"
                onClick={openRename}
                aria-label="Changer de pseudo en jeu"
                title="Changer de pseudo en jeu"
                className="mr-2 grid h-7 w-7 shrink-0 place-items-center rounded-lg text-subtle transition-colors hover:bg-white/[0.06] hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
              >
                <Pencil className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
        </div>

        <div className="sidebar-scroll min-h-0 flex-1 overflow-y-auto overflow-x-hidden px-3 pb-3">
          <nav aria-label="Navigation principale" className="sidebar-nav">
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
              Projet indépendant. Non affilié à Mojang ou Microsoft.
            </p>
          </div>
        </div>

        <div className="sidebar-footer shrink-0 border-t border-line px-3 pb-4 pt-3">
          <NavLink
            to="/settings"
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
                <Settings
                  className={cn(
                    "h-[18px] w-[18px] shrink-0 transition-transform duration-200 group-hover:rotate-45",
                    isActive ? "text-accent" : "text-subtle group-hover:text-muted",
                  )}
                />
                Paramètres
              </>
            )}
          </NavLink>

          <div className="sidebar-credits mt-3 flex items-center justify-between gap-2 px-1">
            <span className="flex items-center gap-1.5 text-[10.5px] tracking-wide text-subtle">
              <Sparkles className="h-3 w-3 text-accent" />
              Créé par{" "}
              <span className="font-semibold text-muted">Rudy</span>
            </span>
            <span className="text-[10px] text-subtle">v0.5.0</span>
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
              Changer de pseudo
            </DialogTitle>
            <DialogDescription className="mt-1.5 text-sm leading-relaxed">
              C'est le nom affiché dans Minecraft pour le profil «{" "}
              {profile?.name} ». Tu peux le changer à tout moment.
            </DialogDescription>

            <div className="mt-5 space-y-4">
              <Field
                label="Pseudo en jeu"
                hint="3 à 16 lettres, chiffres ou tirets bas."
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
                  Annuler
                </Button>
              </DialogClose>
              <Button
                type="submit"
                variant="primary"
                size="sm"
                disabled={renameBusy}
              >
                {renameBusy ? "Enregistrement…" : "Enregistrer"}
              </Button>
            </DialogActions>
          </form>
        </DialogContent>
      </Dialog>
    </>
  );
}
