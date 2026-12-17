import type { BadgeState } from "../types";
import { locale, t } from "./i18n";

/** Formate une durée en secondes pour l'affichage (compact, localisé). */
export function formatDuration(totalSeconds: number): string {
  const seconds = Math.max(
    0,
    Math.floor(Number.isFinite(totalSeconds) ? totalSeconds : 0),
  );
  if (seconds < 60) return `${seconds} ${t("s")}`;
  if (seconds < 3600) {
    const minutes = Math.floor(seconds / 60);
    const rest = seconds % 60;
    return rest > 0 && minutes < 10
      ? `${minutes} ${t("min")} ${rest} ${t("s")}`
      : `${minutes} ${t("min")}`;
  }
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  return minutes > 0
    ? `${hours} ${t("h")} ${String(minutes).padStart(2, "0")}`
    : `${hours} ${t("h")}`;
}

/** Formate une taille en octets (fr : o/Ko/Mo/Go ; en : B/KB/MB/GB). */
export function formatBytes(value: number): string {
  if (!Number.isFinite(value) || value <= 0) return `0 ${t("o")}`;
  const units = [t("o"), t("Ko"), t("Mo"), t("Go")];
  let size = value;
  let unit = 0;
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }
  const formatted = new Intl.NumberFormat(locale(), {
    minimumFractionDigits: unit === 0 ? 0 : 1,
    maximumFractionDigits: unit === 0 ? 0 : 1,
  }).format(size);
  return `${formatted} ${units[unit]}`;
}

function parseDate(value: string): Date | null {
  const normalized = /^\d{4}-\d{2}-\d{2}$/.test(value)
    ? `${value}T12:00:00`
    : value;
  const date = new Date(normalized);
  return Number.isNaN(date.getTime()) ? null : date;
}

export function formatDate(
  value: string | null | undefined,
  options: {
    dateStyle?: "short" | "medium" | "long";
    timeStyle?: "short" | "medium";
  } = {},
): string {
  if (!value) return "—";
  const date = parseDate(value);
  if (!date) return "—";
  try {
    return new Intl.DateTimeFormat(locale(), {
      dateStyle: options.dateStyle ?? "short",
      ...(options.timeStyle ? { timeStyle: options.timeStyle } : {}),
    }).format(date);
  } catch {
    return "—";
  }
}

export function formatShortDay(date: string): string {
  const parsed = parseDate(date);
  if (!parsed) return "";
  try {
    return new Intl.DateTimeFormat(locale(), { day: "numeric" }).format(parsed);
  } catch {
    return "";
  }
}

export function formatLongDay(date: string): string {
  const parsed = parseDate(date);
  if (!parsed) return date;
  try {
    return new Intl.DateTimeFormat(locale(), {
      weekday: "long",
      day: "numeric",
      month: "long",
    }).format(parsed);
  } catch {
    return date;
  }
}

export function formatBadgeProgress(badge: BadgeState): string {
  const { progress, target, unit } = badge;
  switch (unit) {
    case "seconds":
      return `${formatDuration(progress)} / ${formatDuration(target)}`;
    case "days":
      return `${progress} / ${target} ${target > 1 ? t("jours") : t("jour")}`;
    case "mods":
      return `${progress} / ${target} ${target > 1 ? t("mods") : t("mod")}`;
    case "versions":
      return `${progress} / ${target} ${target > 1 ? t("versions") : t("version")}`;
    case "worlds":
      return `${progress} / ${target} ${target > 1 ? t("mondes") : t("monde")}`;
    case "loaders":
      return `${progress} / ${target} ${target > 1 ? t("moteurs") : t("moteur")}`;
    default:
      return `${progress} / ${target}`;
  }
}
