import type { BadgeState } from "../types";

/** Formate une durée en secondes pour l'affichage (français, compact). */
export function formatDuration(totalSeconds: number): string {
  const seconds = Math.max(
    0,
    Math.floor(Number.isFinite(totalSeconds) ? totalSeconds : 0),
  );
  if (seconds < 60) return `${seconds} s`;
  if (seconds < 3600) {
    const minutes = Math.floor(seconds / 60);
    const rest = seconds % 60;
    return rest > 0 && minutes < 10
      ? `${minutes} min ${rest} s`
      : `${minutes} min`;
  }
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  return minutes > 0 ? `${hours} h ${String(minutes).padStart(2, "0")}` : `${hours} h`;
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
    return new Intl.DateTimeFormat("fr-FR", {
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
    return new Intl.DateTimeFormat("fr-FR", { day: "numeric" }).format(parsed);
  } catch {
    return "";
  }
}

export function formatLongDay(date: string): string {
  const parsed = parseDate(date);
  if (!parsed) return date;
  try {
    return new Intl.DateTimeFormat("fr-FR", {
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
    case "sessions":
      return `${progress} / ${target} partie${target > 1 ? "s" : ""}`;
    case "days":
      return `${progress} / ${target} jour${target > 1 ? "s" : ""}`;
    case "mods":
      return `${progress} / ${target} mod${target > 1 ? "s" : ""}`;
    case "versions":
      return `${progress} / ${target} version${target > 1 ? "s" : ""}`;
    default:
      return `${progress} / ${target}`;
  }
}
