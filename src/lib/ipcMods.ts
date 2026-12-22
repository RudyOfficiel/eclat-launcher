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
  versionNumber?: string | null;
  name: string;
  filename: string;
  sha1: string;
  installedAt: string;
  gameVersion: string;
  loader: string;
  dependencies: string[];
  sizeBytes: number;
  present: boolean;
  disabled: boolean;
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

export type ModUpdateStatus = "update" | "latest" | "incompatible" | "unavailable";

export interface ModUpdateInfo {
  projectId: string;
  name: string;
  currentVersionId: string;
  currentVersionNumber: string | null;
  latestVersionId: string | null;
  latestVersionNumber: string | null;
  latestFileName: string | null;
  status: ModUpdateStatus;
  error: string | null;
}

export interface ModUpdatesReport {
  checked: number;
  updates: ModUpdateInfo[];
  updateCount: number;
  incompatibleCount: number;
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

/* --------------------------------------------------------------------------
 * Mode démo de l'aperçu navigateur pour les mises à jour de mods.
 * Activé uniquement si localStorage["eclat.preview.mods"] === "1". Par défaut
 * l'aperçu navigateur ne simule aucun mod installé.
 * ------------------------------------------------------------------------ */
const PREVIEW_MODS_FLAG = "eclat.preview.mods";
const PREVIEW_MODS_KEY = "eclat.preview.mods.state.v1";

function previewModsEnabled(): boolean {
  try {
    return localStorage.getItem(PREVIEW_MODS_FLAG) === "1";
  } catch {
    return false;
  }
}

function demoBaseMods(): InstalledMod[] {
  const now = new Date().toISOString();
  return [
    {
      projectId: "sodium",
      versionId: "sodium-demo-v1",
      versionNumber: "0.5.11",
      name: "Sodium",
      filename: "sodium-fabric-0.5.11+mc26.4.jar",
      sha1: "a".repeat(40),
      installedAt: now,
      gameVersion: "26.4",
      loader: "fabric",
      dependencies: [],
      sizeBytes: 1_234_567,
      present: true,
      disabled: false,
    },
    {
      projectId: "lithium",
      versionId: "lithium-demo-v2",
      versionNumber: "0.14.3",
      name: "Lithium",
      filename: "lithium-fabric-0.14.3+mc26.4.jar",
      sha1: "b".repeat(40),
      installedAt: now,
      gameVersion: "26.4",
      loader: "fabric",
      dependencies: [],
      sizeBytes: 812_345,
      present: true,
      disabled: false,
    },
    {
      projectId: "iris-demo-old",
      versionId: "iris-demo-v1",
      versionNumber: "1.8.0",
      name: "Iris Shaders",
      filename: "iris-mc1.20.1-1.8.0.jar",
      sha1: "c".repeat(40),
      installedAt: now,
      gameVersion: "1.20.1",
      loader: "fabric",
      dependencies: [],
      sizeBytes: 2_345_678,
      present: true,
      disabled: false,
    },
  ];
}

function readDemoUpdated(): string[] {
  try {
    const raw = localStorage.getItem(PREVIEW_MODS_KEY);
    const parsed = raw ? (JSON.parse(raw) as unknown) : [];
    return Array.isArray(parsed)
      ? parsed.filter((value): value is string => typeof value === "string")
      : [];
  } catch {
    return [];
  }
}

function writeDemoUpdated(ids: string[]): void {
  try {
    localStorage.setItem(PREVIEW_MODS_KEY, JSON.stringify(ids));
  } catch {
    // Stockage indisponible : la démo reste en mémoire de la page.
  }
}

const PREVIEW_DISABLED_KEY = "eclat.preview.mods.disabled.v1";

function readDemoDisabled(): string[] {
  try {
    const raw = localStorage.getItem(PREVIEW_DISABLED_KEY);
    const parsed = raw ? (JSON.parse(raw) as unknown) : [];
    return Array.isArray(parsed)
      ? parsed.filter((value): value is string => typeof value === "string")
      : [];
  } catch {
    return [];
  }
}

function writeDemoDisabled(ids: string[]): void {
  try {
    localStorage.setItem(PREVIEW_DISABLED_KEY, JSON.stringify(ids));
  } catch {
    // Stockage indisponible : la démo reste en mémoire de la page.
  }
}

function demoInstalledMods(): InstalledMod[] {
  const updated = new Set(readDemoUpdated());
  const disabled = new Set(readDemoDisabled());
  return demoBaseMods().map((mod) => {
    const next: InstalledMod = disabled.has(mod.projectId)
      ? { ...mod, disabled: true }
      : mod;
    if (next.projectId === "sodium" && updated.has("sodium")) {
      return {
        ...next,
        versionId: "sodium-demo-v2",
        versionNumber: "0.6.0",
        filename: "sodium-fabric-0.6.0+mc26.4.jar",
      };
    }
    return next;
  });
}

function demoCheckUpdates(): ModUpdatesReport {
  const updated = new Set(readDemoUpdated());
  const sodiumUpToDate = updated.has("sodium");
  const updates: ModUpdateInfo[] = [
    {
      projectId: "sodium",
      name: "Sodium",
      currentVersionId: sodiumUpToDate ? "sodium-demo-v2" : "sodium-demo-v1",
      currentVersionNumber: sodiumUpToDate ? "0.6.0" : "0.5.11",
      latestVersionId: "sodium-demo-v2",
      latestVersionNumber: "0.6.0",
      latestFileName: "sodium-fabric-0.6.0+mc26.4.jar",
      status: sodiumUpToDate ? "latest" : "update",
      error: null,
    },
    {
      projectId: "iris-demo-old",
      name: "Iris Shaders",
      currentVersionId: "iris-demo-v1",
      currentVersionNumber: "1.8.0",
      latestVersionId: null,
      latestVersionNumber: null,
      latestFileName: null,
      status: "incompatible",
      error: null,
    },
    {
      projectId: "lithium",
      name: "Lithium",
      currentVersionId: "lithium-demo-v2",
      currentVersionNumber: "0.14.3",
      latestVersionId: "lithium-demo-v2",
      latestVersionNumber: "0.14.3",
      latestFileName: "lithium-fabric-0.14.3+mc26.4.jar",
      status: "latest",
      error: null,
    },
  ];
  return {
    checked: updates.length,
    updates,
    updateCount: updates.filter((entry) => entry.status === "update").length,
    incompatibleCount: updates.filter((entry) => entry.status === "incompatible").length,
  };
}

function demoUpdateMod(projectId: string): InstallReport {
  if (projectId !== "sodium") {
    throw new Error("Aucune mise à jour n'est disponible pour ce mod.");
  }
  const updated = readDemoUpdated();
  if (!updated.includes("sodium")) {
    writeDemoUpdated([...updated, "sodium"]);
  }
  const installed = demoInstalledMods().find((mod) => mod.projectId === "sodium");
  if (!installed) {
    throw new Error("Ce mod n'est pas installé dans cette version.");
  }
  return { installed, dependencies: [], unresolved: [] };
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
    if (!isTauri) return previewModsEnabled() ? demoInstalledMods() : [];
    return invoke<InstalledMod[]>("list_installed_mods", { profileId });
  },

  async remove(profileId: string, projectId: string): Promise<boolean> {
    if (!isTauri) throw new Error(browserInstallError);
    return invoke<boolean>("remove_mod", { profileId, projectId });
  },

  async setEnabled(
    profileId: string,
    projectId: string,
    enabled: boolean,
  ): Promise<InstalledMod> {
    if (!isTauri) {
      if (!previewModsEnabled()) throw new Error(browserInstallError);
      const disabled = readDemoDisabled().filter((id) => id !== projectId);
      if (!enabled) disabled.push(projectId);
      writeDemoDisabled(disabled);
      const mod = demoInstalledMods().find((entry) => entry.projectId === projectId);
      if (!mod) throw new Error("Ce mod n'est pas installé dans cette version.");
      return mod;
    }
    return invoke<InstalledMod>("set_mod_enabled", {
      profileId,
      projectId,
      enabled,
    });
  },

  async checkUpdates(profileId: string): Promise<ModUpdatesReport> {
    if (!isTauri) {
      if (previewModsEnabled()) return demoCheckUpdates();
      return { checked: 0, updates: [], updateCount: 0, incompatibleCount: 0 };
    }
    return invoke<ModUpdatesReport>("check_mod_updates", { profileId });
  },

  async update(profileId: string, projectId: string): Promise<InstallReport> {
    if (!isTauri) {
      if (previewModsEnabled()) return demoUpdateMod(projectId);
      throw new Error(browserInstallError);
    }
    return invoke<InstallReport>("update_mod", { profileId, projectId });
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
