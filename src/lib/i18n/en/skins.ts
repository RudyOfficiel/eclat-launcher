import type { Pattern } from "../../i18n";

/** English translations for the skins page and local skin launch errors. */
export const messages: Record<string, string> = {
  "Skins": "Skins",
  "{count} skins inclus": "{count} skins included",
  "Choisis l'apparence de ton joueur parmi la galerie intégrée. Aucun fichier à importer.":
    "Choose your player's look from the built-in gallery. No file to import.",
  "Skin sélectionné": "Selected skin",
  "Skin par défaut": "Default skin",
  "Skin par défaut de Minecraft": "Minecraft default skin",
  "Minecraft affiche Steve ou Alex tant qu'aucun skin n'est choisi.":
    "Minecraft shows Steve or Alex until you choose a skin.",
  "Le skin s'applique au prochain lancement de Minecraft. Il reste visible uniquement par toi : les autres joueurs ne le voient pas.":
    "The skin is applied the next time Minecraft starts. Only you can see it: other players do not.",
  "Revenir au skin par défaut": "Use the default skin",
  "Classiques": "Classics",
  "Fantastique": "Fantasy",
  "Hiver": "Winter",
  "Néon": "Neon",
  "Mystère": "Mystery",
  "Créateurs": "Creators",
  "Auteur du skin : {credit} · Licence {license}":
    "Skin author: {credit} · License {license}",
  "Skins de créateurs : supercat765 (Youtubers+ Mod, licence zlib) et Janne_MC (Youtubers Ingame, licence MIT).":
    "Creator skins: supercat765 (Youtubers+ Mod, zlib license) and Janne_MC (Youtubers Ingame, MIT license).",
  "Impossible d'enregistrer le skin.": "Could not save the skin.",
  "Skin par défaut rétabli": "Default skin restored",
  "Le skin {name} sera appliqué au prochain lancement de Minecraft.":
    "The {name} skin will be applied the next time Minecraft starts.",
  "Minecraft affiche Steve ou Alex.": "Minecraft shows Steve or Alex.",
  "Aucun skin dans cette catégorie.": "No skins in this category.",
};

/** Dynamic backend messages (regex patterns) for skins. */
export const patterns: Pattern[] = [
  [/^Le skin sélectionné est introuvable\.$/i, "The selected skin could not be found."],
  [/^Le skin sélectionné est invalide\.$/i, "The selected skin is invalid."],
  [
    /^Le fichier d'application des skins est absent\. Réinstalle le launcher\.$/i,
    "The skin helper file is missing. Reinstall the launcher.",
  ],
  [
    /^Le fichier d'application des skins est illisible\. Réinstalle le launcher\.$/i,
    "The skin helper file cannot be read. Reinstall the launcher.",
  ],
  [
    /^Le fichier d'application des skins est invalide\. Réinstalle le launcher\.$/i,
    "The skin helper file is invalid. Reinstall the launcher.",
  ],
  [/^Impossible de préparer le skin : (.+)$/i, "Could not prepare the skin: $1"],
  [
    /^Le chemin du skin sélectionné est invalide\.$/i,
    "The selected skin path is invalid.",
  ],
];
