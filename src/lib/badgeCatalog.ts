import type { BadgeState } from "../types";
import { getLanguage, t } from "./i18n";

/**
 * Returns the badge with its title and description in the active language.
 * The Rust engine sends French text; English comes from the translation
 * dictionary keyed by that same text, so unknown badges fall back cleanly.
 */
export function localizeBadge(badge: BadgeState): BadgeState {
  if (getLanguage() === "fr") return badge;
  return {
    ...badge,
    title: t(badge.title),
    description: t(badge.description),
  };
}

/**
 * Catalogue de secours pour l'aperçu navigateur uniquement. L'application
 * Windows reçoit toujours les badges réels du moteur Rust.
 */
export const MOCK_BADGE_CATALOG: BadgeState[] = [
  { id: "first-step", title: "Premier pas", description: "Lancer une première partie.", tier: "bronze", icon: "rocket", unit: "sessions", unlocked: false, unlockedAt: null, progress: 0, target: 1, progressPercent: 0 },
  { id: "first-hour", title: "Première heure", description: "Jouer 1 heure au total.", tier: "bronze", icon: "clock", unit: "seconds", unlocked: false, unlockedAt: null, progress: 0, target: 3600, progressPercent: 0 },
  { id: "two-hours", title: "Deux heures", description: "Jouer 2 heures au total.", tier: "bronze", icon: "timer", unit: "seconds", unlocked: false, unlockedAt: null, progress: 0, target: 7200, progressPercent: 0 },
  { id: "five-hours", title: "Cinq heures", description: "Jouer 5 heures au total.", tier: "silver", icon: "flame", unit: "seconds", unlocked: false, unlockedAt: null, progress: 0, target: 18000, progressPercent: 0 },
  { id: "ten-hours", title: "Dix heures", description: "Jouer 10 heures au total.", tier: "silver", icon: "calendar", unit: "seconds", unlocked: false, unlockedAt: null, progress: 0, target: 36000, progressPercent: 0 },
  { id: "twenty-five-hours", title: "Vingt-cinq heures", description: "Jouer 25 heures au total.", tier: "gold", icon: "medal", unit: "seconds", unlocked: false, unlockedAt: null, progress: 0, target: 90000, progressPercent: 0 },
  { id: "fifty-hours", title: "Cinquante heures", description: "Jouer 50 heures au total.", tier: "gold", icon: "trophy", unit: "seconds", unlocked: false, unlockedAt: null, progress: 0, target: 180000, progressPercent: 0 },
  { id: "hundred-hours", title: "Cent heures", description: "Jouer 100 heures au total.", tier: "platinum", icon: "crown", unit: "seconds", unlocked: false, unlockedAt: null, progress: 0, target: 360000, progressPercent: 0 },
  { id: "ten-sessions", title: "Habitué", description: "Terminer 10 parties.", tier: "bronze", icon: "gamepad", unit: "sessions", unlocked: false, unlockedAt: null, progress: 0, target: 10, progressPercent: 0 },
  { id: "fifty-sessions", title: "Vétéran", description: "Terminer 50 parties.", tier: "silver", icon: "swords", unit: "sessions", unlocked: false, unlockedAt: null, progress: 0, target: 50, progressPercent: 0 },
  { id: "hundred-sessions", title: "Légende du lancement", description: "Terminer 100 parties.", tier: "gold", icon: "shield", unit: "sessions", unlocked: false, unlockedAt: null, progress: 0, target: 100, progressPercent: 0 },
  { id: "streak-3", title: "Trois jours de suite", description: "Jouer 3 jours d'affilée.", tier: "bronze", icon: "calendar-check", unit: "days", unlocked: false, unlockedAt: null, progress: 0, target: 3, progressPercent: 0 },
  { id: "streak-7", title: "Une semaine de jeu", description: "Jouer 7 jours d'affilée.", tier: "silver", icon: "calendar-days", unit: "days", unlocked: false, unlockedAt: null, progress: 0, target: 7, progressPercent: 0 },
  { id: "streak-14", title: "Deux semaines de suite", description: "Jouer 14 jours d'affilée.", tier: "gold", icon: "calendar-range", unit: "days", unlocked: false, unlockedAt: null, progress: 0, target: 14, progressPercent: 0 },
  { id: "streak-30", title: "Un mois de suite", description: "Jouer 30 jours d'affilée.", tier: "platinum", icon: "gem", unit: "days", unlocked: false, unlockedAt: null, progress: 0, target: 30, progressPercent: 0 },
  { id: "marathon", title: "Marathon", description: "Rester 2 heures dans une même partie.", tier: "silver", icon: "hourglass", unit: "seconds", unlocked: false, unlockedAt: null, progress: 0, target: 7200, progressPercent: 0 },
  { id: "first-mod", title: "Bricoleur", description: "Installer un premier mod.", tier: "bronze", icon: "puzzle", unit: "mods", unlocked: false, unlockedAt: null, progress: 0, target: 1, progressPercent: 0 },
  { id: "mod-collector", title: "Collectionneur", description: "Installer 10 mods.", tier: "gold", icon: "package", unit: "mods", unlocked: false, unlockedAt: null, progress: 0, target: 10, progressPercent: 0 },
  { id: "explorer", title: "Explorateur", description: "Jouer sur 3 versions différentes.", tier: "silver", icon: "compass", unit: "versions", unlocked: false, unlockedAt: null, progress: 0, target: 3, progressPercent: 0 },
  { id: "night-owl", title: "Oiseau de nuit", description: "Lancer une partie entre minuit et 5 h.", tier: "special", icon: "moon", unit: "count", unlocked: false, unlockedAt: null, progress: 0, target: 1, progressPercent: 0 },
];
