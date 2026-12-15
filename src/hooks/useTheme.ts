import { useEffect } from "react";
import type { Settings, Theme } from "../types";

/** Applique immédiatement le thème au document, avant tout aller-retour IPC. */
export function applyTheme(
  theme: Theme,
  animations = true,
  accent?: string,
): void {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  root.dataset.theme = theme;
  root.dataset.motion = animations ? "on" : "off";
  if (accent) root.style.setProperty("--accent", accent);
  const meta = document.querySelector('meta[name="theme-color"]');
  if (meta) {
    meta.setAttribute("content", theme === "light" ? "#f4f2ee" : "#08080b");
  }
}

export function useTheme(settings: Settings): void {
  useEffect(() => {
    applyTheme(settings.theme, settings.animations, settings.accent);
  }, [settings.theme, settings.accent, settings.animations]);
}
