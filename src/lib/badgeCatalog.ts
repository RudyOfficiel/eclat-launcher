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

type MockBadgeRow = [
  id: string,
  title: string,
  description: string,
  tier: string,
  icon: string,
  unit: string,
  target: number,
  category: string,
  series: string,
];

/**
 * Catalogue de secours pour l'aperçu navigateur uniquement. L'application
 * Windows reçoit toujours les badges réels du moteur Rust.
 */
const MOCK_ROWS: MockBadgeRow[] = [
  ["quarter-hour", "Échauffement", "Jouer 15 minutes au total.", "bronze", "footprints", "seconds", 900, "playtime", "Heures jouées"],
  ["half-hour", "Demi-heure", "Jouer 30 minutes au total.", "bronze", "alarm-clock", "seconds", 1800, "playtime", "Heures jouées"],
  ["first-hour", "Première heure", "Jouer 1 heure au total.", "silver", "clock", "seconds", 3600, "playtime", "Heures jouées"],
  ["two-hours", "Deux heures", "Jouer 2 heures au total.", "silver", "timer", "seconds", 7200, "playtime", "Heures jouées"],
  ["five-hours", "Cinq heures", "Jouer 5 heures au total.", "gold", "flame", "seconds", 18000, "playtime", "Heures jouées"],
  ["ten-hours", "Dix heures", "Jouer 10 heures au total.", "gold", "calendar", "seconds", 36000, "playtime", "Heures jouées"],
  ["twenty-five-hours", "Vingt-cinq heures", "Jouer 25 heures au total.", "platinum", "medal", "seconds", 90000, "playtime", "Heures jouées"],
  ["fifty-hours", "Cinquante heures", "Jouer 50 heures au total.", "platinum", "trophy", "seconds", 180000, "playtime", "Heures jouées"],
  ["hundred-hours", "Cent heures", "Jouer 100 heures au total.", "diamond", "crown", "seconds", 360000, "playtime", "Heures jouées"],
  ["two-fifty-hours", "Deux cent cinquante heures", "Jouer 250 heures au total.", "diamond", "gem", "seconds", 900000, "playtime", "Heures jouées"],
  ["five-hundred-hours", "Cinq cents heures", "Jouer 500 heures au total.", "legend", "star", "seconds", 1800000, "playtime", "Heures jouées"],
  ["thousand-hours", "Mille heures", "Jouer 1 000 heures au total.", "legend", "sparkles", "seconds", 3600000, "playtime", "Heures jouées"],
  ["day-1h", "Journée active", "Jouer 1 heure sur une même journée.", "bronze", "sun", "seconds", 3600, "playtime", "Meilleure journée"],
  ["day-2h", "Journée chargée", "Jouer 2 heures sur une même journée.", "bronze", "zap", "seconds", 7200, "playtime", "Meilleure journée"],
  ["day-3h", "Journée intense", "Jouer 3 heures sur une même journée.", "silver", "activity", "seconds", 10800, "playtime", "Meilleure journée"],
  ["day-4h", "Journée de folie", "Jouer 4 heures sur une même journée.", "gold", "rocket", "seconds", 14400, "playtime", "Meilleure journée"],
  ["day-6h", "Journée légendaire", "Jouer 6 heures sur une même journée.", "platinum", "award", "seconds", 21600, "playtime", "Meilleure journée"],
  ["day-8h", "Journée mythique", "Jouer 8 heures sur une même journée.", "diamond", "sunrise", "seconds", 28800, "playtime", "Meilleure journée"],
  ["streak-2", "Deux jours de suite", "Jouer 2 jours d'affilée.", "bronze", "calendar-check", "days", 2, "regularity", "Série de jours"],
  ["streak-3", "Trois jours de suite", "Jouer 3 jours d'affilée.", "bronze", "calendar-check", "days", 3, "regularity", "Série de jours"],
  ["streak-7", "Une semaine de jeu", "Jouer 7 jours d'affilée.", "silver", "calendar-days", "days", 7, "regularity", "Série de jours"],
  ["streak-14", "Deux semaines de suite", "Jouer 14 jours d'affilée.", "silver", "calendar-range", "days", 14, "regularity", "Série de jours"],
  ["streak-30", "Un mois de suite", "Jouer 30 jours d'affilée.", "gold", "gem", "days", 30, "regularity", "Série de jours"],
  ["streak-60", "Deux mois de suite", "Jouer 60 jours d'affilée.", "platinum", "calendar-clock", "days", 60, "regularity", "Série de jours"],
  ["streak-100", "Cent jours de suite", "Jouer 100 jours d'affilée.", "diamond", "calendar", "days", 100, "regularity", "Série de jours"],
  ["streak-365", "Un an de suite", "Jouer 365 jours d'affilée.", "legend", "crown", "days", 365, "regularity", "Série de jours"],
  ["days-1", "Premier jour", "Jouer un premier jour.", "bronze", "calendar-plus", "days", 1, "regularity", "Jours joués"],
  ["days-5", "Cinq jours de jeu", "Jouer sur 5 jours différents.", "bronze", "calendar", "days", 5, "regularity", "Jours joués"],
  ["days-10", "Dix jours de jeu", "Jouer sur 10 jours différents.", "silver", "calendar-check", "days", 10, "regularity", "Jours joués"],
  ["days-25", "Vingt-cinq jours de jeu", "Jouer sur 25 jours différents.", "silver", "calendar-range", "days", 25, "regularity", "Jours joués"],
  ["days-50", "Cinquante jours de jeu", "Jouer sur 50 jours différents.", "gold", "calendar-clock", "days", 50, "regularity", "Jours joués"],
  ["days-100", "Cent jours de jeu", "Jouer sur 100 jours différents.", "platinum", "layers", "days", 100, "regularity", "Jours joués"],
  ["days-200", "Deux cents jours de jeu", "Jouer sur 200 jours différents.", "diamond", "mountain", "days", 200, "regularity", "Jours joués"],
  ["days-365", "Un an de jeu", "Jouer sur 365 jours différents.", "legend", "trophy", "days", 365, "regularity", "Jours joués"],
  ["session-30min", "Demi-heure d'affilée", "Rester 30 minutes dans une même partie.", "bronze", "hourglass", "seconds", 1800, "endurance", "Durée d'une partie"],
  ["session-1h", "Une heure d'affilée", "Rester 1 heure dans une même partie.", "silver", "clock", "seconds", 3600, "endurance", "Durée d'une partie"],
  ["marathon", "Marathon", "Rester 2 heures dans une même partie.", "silver", "hourglass", "seconds", 7200, "endurance", "Durée d'une partie"],
  ["session-3h", "Semi-marathon", "Rester 3 heures dans une même partie.", "gold", "timer", "seconds", 10800, "endurance", "Durée d'une partie"],
  ["session-4h", "Ultra-marathon", "Rester 4 heures dans une même partie.", "gold", "zap", "seconds", 14400, "endurance", "Durée d'une partie"],
  ["session-6h", "Épreuve d'endurance", "Rester 6 heures dans une même partie.", "platinum", "shield", "seconds", 21600, "endurance", "Durée d'une partie"],
  ["session-8h", "Légende de l'endurance", "Rester 8 heures dans une même partie.", "diamond", "award", "seconds", 28800, "endurance", "Durée d'une partie"],
  ["average-15min", "Bon rythme", "Garder une moyenne de 15 minutes par partie.", "bronze", "activity", "seconds", 900, "endurance", "Durée moyenne"],
  ["average-30min", "Rythme régulier", "Garder une moyenne de 30 minutes par partie.", "silver", "trending-up", "seconds", 1800, "endurance", "Durée moyenne"],
  ["average-45min", "Belle moyenne", "Garder une moyenne de 45 minutes par partie.", "gold", "target", "seconds", 2700, "endurance", "Durée moyenne"],
  ["average-1h", "Moyenne d'élite", "Garder une moyenne de 1 heure par partie.", "platinum", "medal", "seconds", 3600, "endurance", "Durée moyenne"],
  ["first-mod", "Bricoleur", "Installer un premier mod.", "bronze", "puzzle", "mods", 1, "collection", "Mods"],
  ["mods-3", "Amateur de mods", "Installer 3 mods.", "bronze", "hammer", "mods", 3, "collection", "Mods"],
  ["mods-5", "Moddeur en herbe", "Installer 5 mods.", "silver", "blocks", "mods", 5, "collection", "Mods"],
  ["mod-collector", "Collectionneur", "Installer 10 mods.", "gold", "package", "mods", 10, "collection", "Mods"],
  ["mods-25", "Archiviste", "Installer 25 mods.", "platinum", "library", "mods", 25, "collection", "Mods"],
  ["mods-50", "Grand collectionneur", "Installer 50 mods.", "diamond", "boxes", "mods", 50, "collection", "Mods"],
  ["mods-100", "Légende des mods", "Installer 100 mods.", "legend", "trophy", "mods", 100, "collection", "Mods"],
  ["versions-2", "Curieux", "Jouer sur 2 versions différentes.", "bronze", "layers", "versions", 2, "collection", "Versions"],
  ["explorer", "Explorateur", "Jouer sur 3 versions différentes.", "silver", "compass", "versions", 3, "collection", "Versions"],
  ["versions-5", "Voyageur", "Jouer sur 5 versions différentes.", "gold", "map", "versions", 5, "collection", "Versions"],
  ["versions-10", "Globe-trotteur", "Jouer sur 10 versions différentes.", "platinum", "globe", "versions", 10, "collection", "Versions"],
  ["versions-15", "Connaisseur", "Jouer sur 15 versions différentes.", "diamond", "book-open", "versions", 15, "collection", "Versions"],
  ["versions-20", "Encyclopédie vivante", "Jouer sur 20 versions différentes.", "legend", "graduation-cap", "versions", 20, "collection", "Versions"],
  ["worlds-1", "Premier monde", "Avoir au moins 1 monde.", "bronze", "box", "worlds", 1, "collection", "Mondes"],
  ["worlds-3", "Bâtisseur de mondes", "Avoir au moins 3 mondes.", "silver", "hammer", "worlds", 3, "collection", "Mondes"],
  ["worlds-5", "Géographe", "Avoir au moins 5 mondes.", "gold", "map", "worlds", 5, "collection", "Mondes"],
  ["worlds-10", "Cartographe", "Avoir au moins 10 mondes.", "platinum", "compass", "worlds", 10, "collection", "Mondes"],
  ["worlds-20", "Maître des mondes", "Avoir au moins 20 mondes.", "diamond", "mountain", "worlds", 20, "collection", "Mondes"],
  ["loaders-2", "Deux moteurs", "Jouer avec 2 moteurs différents.", "bronze", "cpu", "loaders", 2, "collection", "Moteurs"],
  ["loaders-3", "Touche-à-tout", "Jouer avec 3 moteurs différents.", "silver", "settings", "loaders", 3, "collection", "Moteurs"],
  ["loaders-5", "Maître des moteurs", "Jouer avec les 5 moteurs.", "gold", "crown", "loaders", 5, "collection", "Moteurs"],
  ["first-step", "Premier pas", "Lancer une première partie.", "special", "rocket", "count", 1, "special", "Spéciaux"],
  ["night-owl", "Oiseau de nuit", "Lancer une partie entre minuit et 5 h.", "special", "moon", "count", 1, "special", "Spéciaux"],
  ["early-bird", "Lève-tôt", "Lancer une partie entre 5 h et 7 h.", "special", "sunrise", "count", 1, "special", "Spéciaux"],
  ["weekend-1", "Week-end de jeu", "Jouer un samedi ou un dimanche.", "special", "sun", "days", 1, "special", "Spéciaux"],
];

// État de démonstration de l'aperçu navigateur : quelques badges débloqués
// et des progressions partielles pour montrer les paliers et les barres.
const DEMO_UNLOCKED = new Set([
  "quarter-hour",
  "half-hour",
  "first-hour",
  "two-hours",
  "day-1h",
  "day-2h",
  "day-3h",
  "streak-2",
  "streak-3",
  "days-1",
  "days-5",
  "session-30min",
  "session-1h",
  "marathon",
  "average-15min",
  "average-30min",
  "first-mod",
  "versions-2",
  "worlds-1",
  "loaders-2",
  "first-step",
  "night-owl",
]);

const DEMO_PROGRESS: Record<string, number> = {
  "five-hours": 12600,
  "ten-hours": 12600,
  "twenty-five-hours": 12600,
  "day-4h": 10800,
  "streak-7": 4,
  "days-10": 6,
  "session-3h": 7200,
  "session-4h": 7200,
  "average-45min": 2100,
  "average-1h": 2100,
  "mods-3": 2,
  "mods-5": 2,
  explorer: 2,
  "worlds-3": 2,
  "worlds-5": 2,
  "loaders-3": 2,
};

export const MOCK_BADGE_CATALOG: BadgeState[] = MOCK_ROWS.map(
  ([id, title, description, tier, icon, unit, target, category, series]) => {
    const unlocked = DEMO_UNLOCKED.has(id);
    const progress = unlocked
      ? target
      : Math.min(target, DEMO_PROGRESS[id] ?? 0);
    return {
      id,
      title,
      description,
      category,
      series,
      tier,
      icon,
      unit,
      unlocked,
      unlockedAt: unlocked ? "2026-12-10T18:30:00Z" : null,
      progress,
      target,
      progressPercent:
        target > 0 ? Math.round((progress / target) * 1000) / 10 : 0,
    };
  },
);
