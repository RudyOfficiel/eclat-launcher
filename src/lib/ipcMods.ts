import { invoke } from "@tauri-apps/api/core";
import type { LoaderKind } from "../types";
import { isTauri } from "./ipc";

const API = "https://api.modrinth.com/v2";
const PAGE_SIZE = 20;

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

const browserInstallError =
  "L'installation réelle des mods nécessite l'application Windows. L'aperçu navigateur ne copie aucun fichier.";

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
