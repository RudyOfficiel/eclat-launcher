import {
  Archive,
  ChevronDown,
  Cpu,
  Download,
  FileText,
  Gauge,
  Home,
  Layers3,
  Puzzle,
  Settings,
  Sparkles,
  Users,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { Link, NavLink } from "react-router-dom";
import { cn } from "../../lib/cn";
import { useAppStore } from "../../stores/app";
import { loaderLabels } from "../../types";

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

const groups: NavGroup[] = [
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
  const initial = (profile?.name ?? "É").charAt(0).toUpperCase();

  return (
    <aside className="flex w-[244px] shrink-0 flex-col border-r border-line bg-bg-elevated/45">
      <div className="p-3">
        <Link
          to="/profiles"
          className="group flex items-center gap-3 rounded-xl border border-line bg-panel/60 p-2.5 transition-all duration-200 hover:border-line-strong hover:bg-panel"
        >
          <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-gradient-to-br from-accent to-[#e5761a] font-display text-sm font-bold text-accent-contrast shadow-lg transition-transform duration-300 group-hover:scale-105 group-hover:rotate-3">
            {initial}
          </div>
          <div className="min-w-0 flex-1">
            <p className="truncate text-[13px] font-medium text-text">
              {profile?.name ?? "Aucun profil"}
            </p>
            <p className="mt-0.5 truncate text-[11px] text-subtle">
              {profile
                ? `${loaderLabels[profile.loader]} · ${profile.mcVersion}`
                : "Aucun profil"}
            </p>
          </div>
          <ChevronDown className="h-4 w-4 shrink-0 text-subtle transition-transform group-hover:translate-y-0.5" />
        </Link>
      </div>

      <nav aria-label="Navigation principale" className="min-h-0 flex-1 overflow-y-auto px-3 pb-3">
        {groups.map((group) => (
          <div key={group.label} className="mt-4 first:mt-1">
            <p className="px-3 pb-1.5 text-[10px] font-semibold uppercase tracking-[0.2em] text-subtle">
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
                      "group relative flex items-center gap-3 rounded-xl px-3 py-2.5 text-[13px] font-medium transition-all duration-200 hover:translate-x-0.5",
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
                          isActive ? "text-accent" : "text-subtle group-hover:text-muted",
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

      <div className="mt-auto px-3 pb-4">
        <NavLink
          to="/settings"
          className={({ isActive }) =>
            cn(
              "group relative flex items-center gap-3 rounded-xl px-3 py-2.5 text-[13px] font-medium transition-all duration-200 hover:translate-x-0.5",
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

        <div className="mt-3 rounded-xl border border-line bg-panel/45 p-3">
          <p className="text-[10px] leading-relaxed text-subtle">
            Projet indépendant. Non affilié à Mojang ou Microsoft.
          </p>
        </div>
        <div className="mt-3 flex items-center justify-between gap-2 px-1">
          <span className="flex items-center gap-1.5 text-[10.5px] tracking-wide text-subtle">
            <Sparkles className="h-3 w-3 text-accent" />
            Créé par{" "}
            <span className="font-semibold text-muted">Rudy</span>
          </span>
          <span className="text-[10px] text-subtle">v0.2.0</span>
        </div>
      </div>
    </aside>
  );
}
