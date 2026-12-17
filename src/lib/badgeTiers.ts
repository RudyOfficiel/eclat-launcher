import { t } from "./i18n";

export const BADGE_TIER_ORDER = [
  "bronze",
  "silver",
  "gold",
  "platinum",
  "diamond",
  "legend",
  "special",
] as const;

/** Localized label of a badge tier. */
export function badgeTierLabel(tier: string): string {
  switch (tier) {
    case "bronze":
      return t("Bronze");
    case "silver":
      return t("Argent");
    case "gold":
      return t("Or");
    case "platinum":
      return t("Platine");
    case "diamond":
      return t("Diamant");
    case "legend":
      return t("Légende");
    case "special":
      return t("Spécial");
    default:
      return t("Badge");
  }
}

/** Order of tiers, from the easiest to the most prestigious. */
export function badgeTierRank(tier: string): number {
  const order: readonly string[] = BADGE_TIER_ORDER;
  const index = order.indexOf(tier);
  return index === -1 ? order.length : index;
}
