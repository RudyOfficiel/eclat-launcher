import { isTauri } from "./ipc";

const browserDialogError =
  "Les fenêtres de choix de fichier nécessitent l'application Windows.";

function todayStamp(): string {
  const date = new Date();
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** Ouvre la fenêtre Windows « Enregistrer sous » pour l'export complet. */
export async function pickExportDestination(): Promise<string | null> {
  if (!isTauri) throw new Error(browserDialogError);
  const { save } = await import("@tauri-apps/plugin-dialog");
  const result = await save({
    title: "Enregistrer la sauvegarde complète",
    defaultPath: `eclat-sauvegarde-${todayStamp()}.zip`,
    filters: [{ name: "Sauvegarde Éclat", extensions: ["zip"] }],
  });
  if (!result) return null;
  return result.toLowerCase().endsWith(".zip") ? result : `${result}.zip`;
}

/** Ouvre la fenêtre Windows « Ouvrir » pour choisir une archive à importer. */
export async function pickImportArchive(): Promise<string | null> {
  if (!isTauri) throw new Error(browserDialogError);
  const { open } = await import("@tauri-apps/plugin-dialog");
  const result = await open({
    title: "Choisir une sauvegarde Éclat",
    multiple: false,
    directory: false,
    filters: [{ name: "Sauvegarde Éclat", extensions: ["zip"] }],
  });
  return typeof result === "string" ? result : null;
}
