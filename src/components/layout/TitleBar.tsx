import type { ReactNode } from "react";
import { Minus, Moon, Square, Sun, X } from "lucide-react";
import { isTauri } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { LogoMark } from "../brand/Logo";
import { Badge } from "../ui/Badge";
import { Tooltip } from "../ui/Tooltip";

async function windowAction(
  action: "minimize" | "toggleMaximize" | "close",
): Promise<void> {
  if (!isTauri) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  const window = getCurrentWindow();
  if (action === "minimize") await window.minimize();
  else if (action === "toggleMaximize") await window.toggleMaximize();
  else await window.close();
}

function WindowButton({
  label,
  danger = false,
  onClick,
  children,
}: {
  label: string;
  danger?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <Tooltip content={label} side="bottom">
      <button
        type="button"
        aria-label={label}
        onClick={onClick}
        className={
          danger
            ? "grid h-9 w-10 place-items-center rounded-md text-muted transition-colors hover:bg-danger hover:text-white focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
            : "grid h-9 w-10 place-items-center rounded-md text-muted transition-colors hover:bg-white/[0.06] hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
        }
      >
        {children}
      </button>
    </Tooltip>
  );
}

export function TitleBar() {
  const theme = useAppStore((state) => state.settings.theme);
  const saving = useAppStore((state) => state.saving);
  const updateSettings = useAppStore((state) => state.updateSettings);

  return (
    <header className="relative z-40 flex h-12 shrink-0 items-center border-b border-line bg-bg-elevated/80 backdrop-blur-xl">
      <div
        data-tauri-drag-region
        className="flex h-full min-w-0 flex-1 items-center gap-3 px-4"
      >
        <LogoMark className="h-6 w-6" />
        <div className="flex items-baseline gap-2">
          <span className="font-display text-[13px] font-semibold tracking-[0.18em] text-text">
            ÉCLAT
          </span>
          <span className="text-[10px] font-medium tracking-[0.22em] text-subtle">
            LAUNCHER
          </span>
        </div>
        <Badge variant="accent" className="ml-1">
          Phases 0 à 7
        </Badge>
      </div>

      <div className="flex h-full items-center gap-1 px-2">
        <Tooltip content={theme === "dark" ? "Thème clair" : "Thème sombre"}>
          <button
            type="button"
            aria-label={theme === "dark" ? "Activer le thème clair" : "Activer le thème sombre"}
            disabled={saving}
            onClick={() =>
              void updateSettings({ theme: theme === "dark" ? "light" : "dark" })
            }
            className="grid h-9 w-9 place-items-center rounded-md text-muted transition-colors hover:bg-white/[0.06] hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60 disabled:opacity-50"
          >
            {theme === "dark" ? (
              <Sun className="h-4 w-4" />
            ) : (
              <Moon className="h-4 w-4" />
            )}
          </button>
        </Tooltip>

        {isTauri && (
          <div className="ml-1 flex h-full items-center">
            <WindowButton
              label="Réduire"
              onClick={() => void windowAction("minimize")}
            >
              <Minus className="h-4 w-4" />
            </WindowButton>
            <WindowButton
              label="Agrandir"
              onClick={() => void windowAction("toggleMaximize")}
            >
              <Square className="h-3.5 w-3.5" />
            </WindowButton>
            <WindowButton
              label="Fermer"
              danger
              onClick={() => void windowAction("close")}
            >
              <X className="h-4 w-4" />
            </WindowButton>
          </div>
        )}
      </div>
    </header>
  );
}
