import { invoke } from "@tauri-apps/api/core";
import type { LoaderKind } from "../types";
import { isTauri } from "./ipc";

const API = "https://api.modrinth.com/v2";
const PAGE_SIZE = 20;

export type AssetKind = "resourcepack" | "shader";

export interface ModSearchHit {
  projectId: string;
  slug: string;
  title: string;
  description: string;
  author: string;
  iconUrl: string | null;
  downloads: number;
  categories: string[];
  versions: string[];
}

export interface ModSearchResult {
  hits: ModSearchHit[];
  totalHits: number;
  offset: number;
  limit: number;
}

export interface InstalledMod {
  projectId: string;
  versionId: string;
  name: string;
  filename: string;
  sha1: string;
  installedAt: string;
  gameVersion: string;
  loader: string;
  dependencies: string[];
  sizeBytes: number;
  present: boolean;
}

export interface InstallReport {
  installed: InstalledMod;
  dependencies: InstalledMod[];
  unresolved: string[];
}

export interface InstalledModpackFile {
  path: string;
  sha1: string;
  sizeBytes: number;
  source: "download" | "override" | string;
}

export interface InstalledModpack {
  projectId: string;
  versionId: string;
  name: string;
  versionNumber: string;
  filename: string;
  sha1: string;
  installedAt: string;
  gameVersion: string;
  loader: string;
  loaderVersion: string | null;
  files: InstalledModpackFile[];
  sizeBytes: number;
}

export interface ModpackInstallReport {
  installed: InstalledModpack;
  downloadedFiles: number;
  skippedFiles: number;
  overrideFiles: number;
  warnings: string[];
}

export interface ModpackRemovalReport {
  removed: boolean;
  removedFiles: number;
  keptFiles: number;
}

interface RawHit {
  project_id?: string;
  slug?: string;
  title?: string;
  description?: string;
  author?: string;
  icon_url?: string | null;
  downloads?: number;
  categories?: string[];
  versions?: string[];
}

export function safeIconUrl(value: string | null | undefined): string | null {
  if (!value) return null;
  try {
    const url = new URL(value);
    if (
      url.protocol === "https:" &&
      (url.hostname === "cdn.modrinth.com" || url.hostname === "cdn-raw.modrinth.com")
    ) {
      return url.toString();
    }
  } catch {
    // URL invalide : l'icône de secours est utilisée.
  }
  return null;
}

function mapHit(hit: RawHit): ModSearchHit {
  return {
    projectId: hit.project_id ?? "",
    slug: hit.slug ?? "",
    title: hit.title ?? "Projet sans nom",
    description: hit.description ?? "",
    author: hit.author ?? "",
    iconUrl: safeIconUrl(hit.icon_url),
    downloads: hit.downloads ?? 0,
    categories: hit.categories ?? [],
    versions: hit.versions ?? [],
  };
}

function facets(mcVersion: string, loader: LoaderKind): string {
  return JSON.stringify([
    ["project_type:mod"],
    [`versions:${mcVersion}`],
    [`categories:${loader}`],
  ]);
}

/** The browser preview calls the real Modrinth API. Nothing is simulated:
 *  only the installation requires the Windows application. */
async function browserSearch(
  query: string,
  mcVersion: string,
  loader: LoaderKind,
  offset: number,
): Promise<ModSearchResult> {
  const params = new URLSearchParams({
    query: query.trim(),
    facets: facets(mcVersion, loader),
    limit: String(PAGE_SIZE),
    offset: String(offset),
    index: query.trim().length === 0 ? "downloads" : "relevance",
  });
  const response = await fetch(`${API}/search?${params.toString()}`, {
    headers: { Accept: "application/json" },
  });
  if (!response.ok) {
    throw new Error(`Modrinth a répondu ${response.status}.`);
  }
  const payload = (await response.json()) as {
    hits?: RawHit[];
    total_hits?: number;
  };
  return {
    hits: (payload.hits ?? []).map(mapHit),
    totalHits: payload.total_hits ?? 0,
    offset,
    limit: PAGE_SIZE,
  };
}

function assetFacets(kind: AssetKind, mcVersion: string): string {
  return JSON.stringify([
    [`project_type:${kind}`],
    [`versions:${mcVersion}`],
  ]);
}

/** Recherche réelle des packs de textures et shaders dans l'aperçu navigateur.
 *  Seule l'installation dépend de l'application Windows. */
async function browserAssetSearch(
  kind: AssetKind,
  query: string,
  mcVersion: string,
  offset: number,
): Promise<ModSearchResult> {
  const params = new URLSearchParams({
    query: query.trim(),
    facets: assetFacets(kind, mcVersion),
    limit: String(PAGE_SIZE),
    offset: String(offset),
    index: query.trim().length === 0 ? "downloads" : "relevance",
  });
  const response = await fetch(`${API}/search?${params.toString()}`, {
    headers: { Accept: "application/json" },
  });
  if (!response.ok) {
    throw new Error(`Modrinth a répondu ${response.status}.`);
  }
  const payload = (await response.json()) as {
    hits?: RawHit[];
    total_hits?: number;
  };
  return {
    hits: (payload.hits ?? []).map(mapHit),
    totalHits: payload.total_hits ?? 0,
    offset,
    limit: PAGE_SIZE,
  };
}

function modpackFacets(mcVersion: string, loader: LoaderKind): string {
  return JSON.stringify([
    ["project_type:modpack"],
    [`versions:${mcVersion}`],
    [`categories:${loader}`],
  ]);
}

/** Recherche réelle des modpacks dans l'aperçu navigateur.
 *  Seule l'installation dépend de l'application Windows. */
async function browserModpackSearch(
  query: string,
  mcVersion: string,
  loader: LoaderKind,
  offset: number,
): Promise<ModSearchResult> {
  const params = new URLSearchParams({
    query: query.trim(),
    facets: modpackFacets(mcVersion, loader),
    limit: String(PAGE_SIZE),
    offset: String(offset),
    index: query.trim().length === 0 ? "downloads" : "relevance",
  });
  const response = await fetch(`${API}/search?${params.toString()}`, {
    headers: { Accept: "application/json" },
  });
  if (!response.ok) {
    throw new Error(`Modrinth a répondu ${response.status}.`);
  }
  const payload = (await response.json()) as {
    hits?: RawHit[];
    total_hits?: number;
  };
  return {
    hits: (payload.hits ?? []).map(mapHit),
    totalHits: payload.total_hits ?? 0,
    offset,
    limit: PAGE_SIZE,
  };
}

const browserInstallError =
  "L'installation réelle des mods nécessite l'application Windows. L'aperçu navigateur ne copie aucun fichier.";

const browserAssetInstallError =
  "L'installation réelle des packs de textures et des shaders nécessite l'application Windows. L'aperçu navigateur ne copie aucun fichier.";

const browserModpackInstallError =
  "L'installation réelle des modpacks nécessite l'application Windows. L'aperçu navigateur ne copie aucun fichier.";

export const modsIpc = {
  async search(
    query: string,
    mcVersion: string,
    loader: LoaderKind,
    offset = 0,
  ): Promise<ModSearchResult> {
    if (!isTauri) return browserSearch(query, mcVersion, loader, offset);
    return invoke<ModSearchResult>("search_mods", {
      query,
      mcVersion,
      loader,
      offset,
      limit: PAGE_SIZE,
    });
  },

  async install(profileId: string, projectId: string): Promise<InstallReport> {
    if (!isTauri) throw new Error(browserInstallError);
    return invoke<InstallReport>("install_mod", { profileId, projectId });
  },

  async listInstalled(profileId: string): Promise<InstalledMod[]> {
    if (!isTauri) return [];
    return invoke<InstalledMod[]>("list_installed_mods", { profileId });
  },

  async remove(profileId: string, projectId: string): Promise<boolean> {
    if (!isTauri) throw new Error(browserInstallError);
    return invoke<boolean>("remove_mod", { profileId, projectId });
  },
};

export const assetsIpc = {
  async search(
    kind: AssetKind,
    query: string,
    mcVersion: string,
    offset = 0,
  ): Promise<ModSearchResult> {
    if (!isTauri) return browserAssetSearch(kind, query, mcVersion, offset);
    return invoke<ModSearchResult>("search_modrinth_assets", {
      kind,
      query,
      mcVersion,
      offset,
      limit: PAGE_SIZE,
    });
  },

  async install(
    kind: AssetKind,
    profileId: string,
    projectId: string,
  ): Promise<InstallReport> {
    if (!isTauri) throw new Error(browserAssetInstallError);
    return invoke<InstallReport>("install_modrinth_asset", {
      kind,
      profileId,
      projectId,
    });
  },

  async listInstalled(
    kind: AssetKind,
    profileId: string,
  ): Promise<InstalledMod[]> {
    if (!isTauri) return [];
    return invoke<InstalledMod[]>("list_installed_modrinth_assets", {
      kind,
      profileId,
    });
  },

  async remove(
    kind: AssetKind,
    profileId: string,
    projectId: string,
  ): Promise<boolean> {
    if (!isTauri) throw new Error(browserAssetInstallError);
    return invoke<boolean>("remove_modrinth_asset", {
      kind,
      profileId,
      projectId,
    });
  },
};

export const modpacksIpc = {
  async search(
    query: string,
    mcVersion: string,
    loader: LoaderKind,
    offset = 0,
  ): Promise<ModSearchResult> {
    if (!isTauri) return browserModpackSearch(query, mcVersion, loader, offset);
    return invoke<ModSearchResult>("search_modpacks", {
      query,
      mcVersion,
      loader,
      offset,
      limit: PAGE_SIZE,
    });
  },

  async install(profileId: string, projectId: string): Promise<ModpackInstallReport> {
    if (!isTauri) throw new Error(browserModpackInstallError);
    return invoke<ModpackInstallReport>("install_modpack", {
      profileId,
      projectId,
    });
  },

  async getInstalled(profileId: string): Promise<InstalledModpack | null> {
    if (!isTauri) return null;
    return invoke<InstalledModpack | null>("get_installed_modpack", {
      profileId,
    });
  },

  async remove(profileId: string): Promise<ModpackRemovalReport> {
    if (!isTauri) throw new Error(browserModpackInstallError);
    return invoke<ModpackRemovalReport>("remove_modpack", { profileId });
  },
};
