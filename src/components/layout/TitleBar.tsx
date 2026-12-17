import { useEffect, useState } from "react";
import type { ReactNode } from "react";
import { Copy, Minus, Moon, Square, Sun, X } from "lucide-react";
import { useT } from "../../lib/i18n";
import { isTauri } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useToastStore } from "../../stores/toasts";
import { LogoMark } from "../brand/Logo";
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
            ? "grid h-9 w-10 place-items-center rounded-md text-muted transition-all duration-150 hover:bg-danger hover:text-white active:scale-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
            : "grid h-9 w-10 place-items-center rounded-md text-muted transition-all duration-150 hover:bg-white/[0.06] hover:text-text active:scale-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
        }
      >
        {children}
      </button>
    </Tooltip>
  );
}

export function TitleBar() {
  const t = useT();
  const settings = useAppStore((state) => state.settings);
  const saving = useAppStore((state) => state.saving);
  const updateSettings = useAppStore((state) => state.updateSettings);
  const push = useToastStore((state) => state.push);
  const theme = settings.theme;
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    if (!isTauri) return;
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        const { getCurrentWindow } = await import("@tauri-apps/api/window");
        const window = getCurrentWindow();
        if (cancelled) return;
        setMaximized(await window.isMaximized());
        const off = await window.onResized(async () => {
          try {
            setMaximized(await window.isMaximized());
          } catch {
            // La fenêtre peut être fermée pendant la lecture de son état.
          }
        });
        if (cancelled) off();
        else unlisten = off;
      } catch {
        // Sans accès à la fenêtre, le bouton garde son libellé par défaut.
      }
    })();
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);

  async function toggleTheme() {
    const next = theme === "dark" ? "light" : "dark";
    await updateSettings({ theme: next });
    const error = useAppStore.getState().saveError;
    if (error) {
      push({
        tone: "error",
        title: t("Thème appliqué, mais non enregistré"),
        message: `${error} ${t("Le thème reste actif jusqu'au prochain démarrage.")}`,
      });
    }
  }

  return (
    <header className="relative z-40 flex h-12 shrink-0 items-center border-b border-line bg-bg-elevated/80 backdrop-blur-xl">
      <div
        data-tauri-drag-region
        className="flex h-full min-w-0 flex-1 items-center gap-3 px-4"
      >
        <LogoMark className="pointer-events-none h-6 w-6" />
        <div className="pointer-events-none flex select-none items-baseline gap-2">
          <span className="font-display text-[13px] font-semibold tracking-[0.18em] text-text">
            ÉCLAT
          </span>
          <span className="text-[10px] font-medium tracking-[0.22em] text-subtle">
            LAUNCHER
          </span>
        </div>
      </div>

      <div className="flex h-full items-center gap-1 px-2">
        <Tooltip content={theme === "dark" ? t("Thème clair") : t("Thème sombre")}>
          <button
            type="button"
            aria-label={
              theme === "dark"
                ? t("Activer le thème clair")
                : t("Activer le thème sombre")
            }
            data-sound="toggle"
            disabled={saving}
            onClick={() => void toggleTheme()}
            className="grid h-9 w-9 place-items-center rounded-md text-muted transition-all duration-150 hover:bg-white/[0.06] hover:text-text active:scale-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60 disabled:opacity-50"
          >
            <span key={theme} className="inline-flex animate-eclat-pop">
              {theme === "dark" ? (
                <Sun className="h-4 w-4" />
              ) : (
                <Moon className="h-4 w-4" />
              )}
            </span>
          </button>
        </Tooltip>

        {isTauri && (
          <div className="ml-1 flex h-full items-center">
            <WindowButton
              label={t("Réduire")}
              onClick={() => void windowAction("minimize")}
            >
              <Minus className="h-4 w-4" />
            </WindowButton>
            <WindowButton
              label={maximized ? t("Restaurer") : t("Agrandir")}
              onClick={() => void windowAction("toggleMaximize")}
            >
              {maximized ? (
                <Copy className="h-3.5 w-3.5" />
              ) : (
                <Square className="h-3.5 w-3.5" />
              )}
            </WindowButton>
            <WindowButton
              label={t("Fermer")}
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
