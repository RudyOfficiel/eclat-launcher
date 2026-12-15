import type { Profile } from "../types";

/**
 * Identifiant exact de la version installée pour un profil.
 *
 * Vanilla utilise l'identifiant Mojang. Un loader utilise le format officiel
 * `<loader>-loader-<version>-<mc>`, le même que le crate `core-loaders`.
 * Renvoie null tant que la version du loader n'est pas connue : aucune
 * installation ne peut exister dans ce cas.
 */
export function profileVersionId(profile: Profile): string | null {
  if (profile.loader === "vanilla") return profile.mcVersion;
  if (!profile.loaderVersion) return null;
  return `${profile.loader}-loader-${profile.loaderVersion}-${profile.mcVersion}`;
}
