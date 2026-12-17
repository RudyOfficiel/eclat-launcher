import { t } from "./i18n";

/** Localized label of a badge tier (bronze, silver, gold, platinum, special). */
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
    case "special":
      return t("Spécial");
    default:
      return t("Badge");
  }
}
