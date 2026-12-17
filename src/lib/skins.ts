import catalog from "../../crates/core-skin/assets/skins.json";

export type SkinCategory =
  | "classic"
  | "adventure"
  | "fantasy"
  | "winter"
  | "neon"
  | "mystery"
  | "creators";

export interface Skin {
  id: string;
  nameFr: string;
  nameEn: string;
  category: SkinCategory;
  descFr: string;
  descEn: string;
  credit: string;
  license: string;
  image: string;
}

interface CatalogEntry {
  id: string;
  nameFr: string;
  nameEn: string;
  category: SkinCategory;
  descFr: string;
  descEn: string;
  credit: string;
  license: string;
}

const files = import.meta.glob(
  "../../crates/core-skin/assets/skins/*.png",
  { eager: true, query: "?url", import: "default" },
) as Record<string, string>;

const imageById: Record<string, string> = {};
for (const [path, url] of Object.entries(files)) {
  const id = path.split("/").pop()?.replace(/\.png$/, "") ?? "";
  if (id) imageById[id] = url;
}

export const SKINS: Skin[] = (catalog as CatalogEntry[]).map((entry) => ({
  ...entry,
  image: imageById[entry.id] ?? "",
}));

export const SKIN_CATEGORIES: SkinCategory[] = [
  "classic",
  "adventure",
  "fantasy",
  "winter",
  "neon",
  "mystery",
  "creators",
];

export const SKIN_CATEGORY_LABELS: Record<SkinCategory, string> = {
  classic: "Classiques",
  adventure: "Aventure",
  fantasy: "Fantastique",
  winter: "Hiver",
  neon: "Néon",
  mystery: "Mystère",
  creators: "Créateurs",
};

export function findSkin(id: string | null | undefined): Skin | null {
  if (!id) return null;
  return SKINS.find((skin) => skin.id === id) ?? null;
}

export function skinName(skin: Skin, language: string): string {
  return language === "en" ? skin.nameEn : skin.nameFr;
}

export function skinDescription(skin: Skin, language: string): string {
  return language === "en" ? skin.descEn : skin.descFr;
}
