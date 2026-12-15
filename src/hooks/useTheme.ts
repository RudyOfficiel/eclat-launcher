import { useEffect } from "react";
import type { Settings } from "../types";

export function useTheme(settings: Settings): void {
  useEffect(() => {
    const root = document.documentElement;
    root.dataset.theme = settings.theme;
    root.dataset.motion = settings.animations ? "on" : "off";
    root.style.setProperty("--accent", settings.accent);
  }, [settings.theme, settings.accent, settings.animations]);
}
