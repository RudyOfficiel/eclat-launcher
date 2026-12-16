import { useEffect, useRef, useState } from "react";
import type { ReactNode } from "react";
import type { LucideIcon } from "lucide-react";
import {
  Archive,
  Award,
  Check,
  Coffee,
  Download,
  FolderOpen,
  Gauge,
  HardDrive,
  Languages,
  Loader2,
  Palette,
  RefreshCw,
  Save,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  Terminal,
  Upload,
} from "lucide-react";
import { motion } from "motion/react";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import {
  Dialog,
  DialogActions,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "../../components/ui/Dialog";
import { Field, Input, Select, Textarea } from "../../components/ui/Input";
import { Toggle } from "../../components/ui/Toggle";
import { pickExportDestination, pickImportArchive } from "../../lib/dialogs";
import { errorMessage, ipc, isTauri } from "../../lib/ipc";
import { formatCheckDate } from "../../lib/updates";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import { useToastStore } from "../../stores/toasts";
import { useUpdatesStore } from "../../stores/updates";
import type { AppPathsInfo, JavaInstallation, Settings } from "../../types";

const accentPresets = [
  { name: "Ambre", value: "#f5a524" },
  { name: "Azur", value: "#38bdf8" },
  { name: "Violet", value: "#a78bfa" },
  { name: "Émeraude", value: "#34d399" },
  { name: "Rose", value: "#fb7185" },
];

const javaSourceLabels: Record<JavaInstallation["source"], string> = {
  managed: "Géré par Éclat",
  system: "Système",
  custom: "Personnalisé",
};

function Section({
  icon: Icon,
  title,
  description,
  children,
}: {
  icon: LucideIcon;
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <Card className="p-5">
      <div className="flex items-start gap-3">
        <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl border border-accent/20 bg-accent-soft text-accent">
          <Icon className="h-4 w-4" />
        </div>
        <div>
          <h2 className="font-display text-base font-semibold">{title}</h2>
          <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
            {description}
          </p>
        </div>
      </div>
      <div className="mt-5 space-y-4">{children}</div>
    </Card>
  );
}

function ToggleRow({
  title,
  description,
  checked,
  onChange,
  disabled = false,
}: {
  title: string;
  description: string;
  checked: boolean;
  onChange: (value: boolean) => void;
  disabled?: boolean;
}) {
  return (
    <div className="flex items-start justify-between gap-4 rounded-xl border border-line bg-bg/35 p-3.5">
      <div>
        <p className="text-[12.5px] font-medium">{title}</p>
        <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
          {description}
        </p>
      </div>
      <Toggle
        checked={checked}
        onChange={onChange}
        label={title}
        disabled={disabled}
      />
    </div>
  );
}

export function SettingsPage() {
  const settings = useAppStore((state) => state.settings);
  const updateSettings = useAppStore((state) => state.updateSettings);
  const saving = useAppStore((state) => state.saving);
  const saveError = useAppStore((state) => state.saveError);
  const clearSaveError = useAppStore((state) => state.clearSaveError);
  const reloadAfterImport = useAppStore((state) => state.reloadAfterImport);
  const syncActiveProfile = useAppStore((state) => state.syncActiveProfile);
  const push = useToastStore((state) => state.push);
  const updateInfo = useUpdatesStore((state) => state.info);
  const updateChecking = useUpdatesStore((state) => state.checking);
  const updateLastCheckedAt = useUpdatesStore((state) => state.lastCheckedAt);
  const updateLastError = useUpdatesStore((state) => state.lastError);
  const updateInstallPhase = useUpdatesStore((state) => state.installPhase);
  const checkUpdatesNow = useUpdatesStore((state) => state.check);
  const openUpdateDialog = useUpdatesStore((state) => state.openDialog);
  const runningJobs = useJobsStore((state) => Object.keys(state.jobs).length);

  const [form, setForm] = useState<Settings>(settings);
  const [widthText, setWidthText] = useState(String(settings.resolutionWidth));
  const [heightText, setHeightText] = useState(String(settings.resolutionHeight));
  const [dirty, setDirty] = useState(false);
  const dirtyRef = useRef(false);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [paths, setPaths] = useState<AppPathsInfo | null>(null);
  const [javaList, setJavaList] = useState<JavaInstallation[]>([]);
  const [detecting, setDetecting] = useState(false);
  const [javaError, setJavaError] = useState<string | null>(null);
  const [transferBusy, setTransferBusy] = useState<"export" | "import" | null>(
    null,
  );
  const [importCandidate, setImportCandidate] = useState<string | null>(null);
  const [lastExport, setLastExport] = useState<string | null>(null);
  const [appVersion, setAppVersion] = useState<string | null>(null);

  useEffect(() => {
    // Un changement externe (thème depuis la barre de titre, import, etc.) ne
    // doit pas écraser un brouillon en cours d'édition. Le thème est appliqué
    // tout de suite par la barre de titre : on le garde synchronisé.
    if (dirtyRef.current) {
      setForm((previous) =>
        previous.theme === settings.theme
          ? previous
          : { ...previous, theme: settings.theme },
      );
      return;
    }
    setForm(settings);
    setWidthText(String(settings.resolutionWidth));
    setHeightText(String(settings.resolutionHeight));
  }, [settings]);

  useEffect(() => {
    let cancelled = false;
    ipc
      .appInfo()
      .then((info) => {
        if (!cancelled) setAppVersion(info.version);
      })
      .catch(() => {
        if (!cancelled) setAppVersion(null);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    ipc
      .getAppPaths()
      .then((value) => {
        if (!cancelled) setPaths(value);
      })
      .catch(() => {
        if (!cancelled) setPaths(null);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  function markDirty() {
    dirtyRef.current = true;
    setDirty(true);
    setSaved(false);
    setError(null);
  }

  function patch(value: Partial<Settings>) {
    setForm((previous) => ({ ...previous, ...value }));
    markDirty();
  }

  function resetDraft(next: Settings) {
    dirtyRef.current = false;
    setDirty(false);
    setForm(next);
    setWidthText(String(next.resolutionWidth));
    setHeightText(String(next.resolutionHeight));
  }

  async function save() {
    setError(null);
    setSaved(false);
    clearSaveError();
    if (!/^[A-Za-z0-9_]{3,16}$/.test(form.localUsername.trim())) {
      setError(
        "Le pseudo du joueur doit contenir 3 à 16 lettres, chiffres ou tirets bas.",
      );
      return;
    }
    const widthRaw = widthText.trim();
    const heightRaw = heightText.trim();
    if (!/^\d+$/.test(widthRaw) || !/^\d+$/.test(heightRaw)) {
      setError(
        "La résolution doit être écrite en nombres entiers, par exemple 1280 × 720.",
      );
      return;
    }
    const resolutionWidth = Number(widthRaw);
    const resolutionHeight = Number(heightRaw);
    if (
      !Number.isSafeInteger(resolutionWidth) ||
      !Number.isSafeInteger(resolutionHeight) ||
      resolutionWidth < 320 ||
      resolutionWidth > 7680 ||
      resolutionHeight < 240 ||
      resolutionHeight > 4320
    ) {
      setError("La résolution doit rester entre 320×240 et 7680×4320.");
      return;
    }
    if (form.defaultRamMb < 1024 || form.defaultRamMb > 65536) {
      setError("La RAM par défaut doit rester entre 1 Go et 64 Go.");
      return;
    }
    if (form.maxConcurrentDownloads < 1 || form.maxConcurrentDownloads > 16) {
      setError("Le nombre de téléchargements simultanés doit rester entre 1 et 16.");
      return;
    }
    await updateSettings({
      ...form,
      localUsername: form.localUsername.trim(),
      resolutionWidth,
      resolutionHeight,
    });
    const currentError = useAppStore.getState().saveError;
    if (currentError) {
      // Le brouillon est conservé : l'utilisateur peut corriger et réessayer.
      setError(currentError);
      return;
    }
    try {
      // Le pseudo et la RAM sont aussi appliqués à la version sélectionnée.
      await syncActiveProfile({
        playerName: form.localUsername.trim(),
        ramMb: form.defaultRamMb,
      });
    } catch (err) {
      setError(errorMessage(err));
      return;
    }
    // En cas de succès, on repart des valeurs réellement enregistrées.
    resetDraft(useAppStore.getState().settings);
    setSaved(true);
    push({
      tone: "success",
      title: "Réglages enregistrés",
      message: "Les changements sont appliqués au launcher.",
    });
  }

  async function detectJava() {
    setDetecting(true);
    setJavaError(null);
    try {
      const installations = await ipc.getJavaInstallations();
      setJavaList(installations);
      if (installations.length === 0) {
        setJavaError(
          isTauri
            ? "Aucun Java compatible n'a été trouvé. Le launcher téléchargera le runtime Mojang au premier lancement."
            : "La détection Java est disponible dans l'application Windows.",
        );
      }
    } catch (err) {
      setJavaError(errorMessage(err));
    } finally {
      setDetecting(false);
    }
  }

  function plural(count: number, singular: string, pluralForm: string): string {
    return `${count} ${count > 1 ? pluralForm : singular}`;
  }

  async function exportAll() {
    if (!isTauri) {
      push({
        tone: "info",
        title: "Application Windows requise",
        message:
          "L'export complet nécessite l'application Windows. L'aperçu navigateur ne copie aucun fichier.",
      });
      return;
    }
    if (runningJobs > 0) {
      push({
        tone: "info",
        title: "Opération en cours",
        message:
          "Attends la fin de la partie ou de l'installation en cours avant d'exporter tes données.",
      });
      return;
    }
    setTransferBusy("export");
    try {
      const destination = await pickExportDestination();
      if (!destination) return;
      const report = await ipc.exportAll(destination);
      setLastExport(report.path);
      push({
        tone: "success",
        title: "Sauvegarde complète exportée",
        message: `${plural(report.backups, "sauvegarde de monde", "sauvegardes de mondes")} et les réglages. Fichier : ${report.path}`,
      });
    } catch (err) {
      push({
        tone: "error",
        title: "Export impossible",
        message: errorMessage(err),
      });
    } finally {
      setTransferBusy(null);
    }
  }

  async function chooseImport() {
    if (!isTauri) {
      push({
        tone: "info",
        title: "Application Windows requise",
        message:
          "L'import d'une sauvegarde complète nécessite l'application Windows. L'aperçu navigateur ne copie aucun fichier.",
      });
      return;
    }
    if (runningJobs > 0) {
      push({
        tone: "info",
        title: "Opération en cours",
        message:
          "Attends la fin de la partie ou de l'installation en cours avant d'importer une sauvegarde.",
      });
      return;
    }
    try {
      const archive = await pickImportArchive();
      if (archive) setImportCandidate(archive);
    } catch (err) {
      push({
        tone: "error",
        title: "Choix du fichier impossible",
        message: errorMessage(err),
      });
    }
  }

  async function confirmImport() {
    if (!importCandidate) return;
    if (runningJobs > 0) {
      push({
        tone: "info",
        title: "Opération en cours",
        message:
          "Attends la fin de la partie ou de l'installation en cours avant d'importer une sauvegarde.",
      });
      return;
    }
    setTransferBusy("import");
    try {
      let report;
      try {
        report = await ipc.importAll(importCandidate);
      } catch (err) {
        push({
          tone: "error",
          title: "Import impossible",
          message: errorMessage(err),
        });
        return;
      }
      try {
        await reloadAfterImport();
        resetDraft(useAppStore.getState().settings);
      } catch (err) {
        setImportCandidate(null);
        push({
          tone: "error",
          title: "Import terminé, rechargement impossible",
          message: `${errorMessage(err)} Redémarre le launcher pour voir les données importées.`,
        });
        return;
      }
      const parts: string[] = [];
      if (report.profilesAdded > 0) {
        parts.push("données du joueur importées");
      }
      if (report.profilesRenamed > 0) {
        parts.push(
          plural(report.profilesRenamed, "doublon renommé", "doublons renommés"),
        );
      }
      if (report.backupsRestored > 0) {
        parts.push(
          plural(
            report.backupsRestored,
            "sauvegarde de monde restaurée",
            "sauvegardes de mondes restaurées",
          ),
        );
      }
      if (report.backupsSkipped > 0) {
        parts.push(
          plural(report.backupsSkipped, "sauvegarde ignorée", "sauvegardes ignorées"),
        );
      }
      if (report.settingsApplied) parts.push("réglages appliqués");
      push({
        tone: report.backupsSkipped > 0 ? "info" : "success",
        title: "Sauvegarde importée",
        message: parts.length > 0 ? `${parts.join(", ")}.` : "Import terminé.",
      });
      setImportCandidate(null);
    } finally {
      setTransferBusy(null);
    }
  }

  const importFileName = importCandidate
    ? importCandidate.split(/[\\/]/).pop()
    : null;
  const updateBusy =
    updateInstallPhase === "downloading" ||
    updateInstallPhase === "verifying" ||
    updateInstallPhase === "installing";
  const checkedLabel = formatCheckDate(updateLastCheckedAt);
  const updateStatus = updateChecking
    ? "Vérification auprès de GitHub…"
    : updateInfo
      ? `Version ${updateInfo.version} disponible : télécharge et installe-la en un clic.`
      : updateLastError
        ? "La dernière vérification a échoué."
        : checkedLabel
          ? `À jour · dernière vérification : ${checkedLabel}`
          : form.checkUpdates
            ? "Vérification automatique au démarrage, une fois toutes les 24 h."
            : "Vérification automatique désactivée. Clique sur « Vérifier les mises à jour » quand tu veux.";

  return (
    <motion.div
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
      className="space-y-6"
    >
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="font-display text-2xl font-semibold tracking-tight">
              Paramètres
            </h1>
            {saved && (
              <Badge variant="success">
                <Check className="h-3 w-3" />
                Enregistré
              </Badge>
            )}
            {dirty && !saved && (
              <Badge variant="warning">Modifications non enregistrées</Badge>
            )}
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Apparence, identité locale, Java, performances et stockage. Les
            changements s'appliquent après enregistrement.
          </p>
        </div>
        <Button
          variant="primary"
          onClick={() => void save()}
          disabled={saving}
        >
          <Save className="h-4 w-4" />
          {saving ? "Enregistrement…" : "Enregistrer"}
        </Button>
      </header>

      {(error || saveError) && (
        <Card className="border-danger/25 bg-danger/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-danger">
            {error ?? saveError}
          </p>
        </Card>
      )}

      <div className="grid gap-5 xl:grid-cols-2">
        <Section
          icon={Palette}
          title="Apparence"
          description="Thème sombre par défaut, thème clair, couleur d'accent, animations et sons."
        >
          <div className="grid grid-cols-2 gap-2">
            {(["dark", "light"] as const).map((theme) => (
              <button
                key={theme}
                type="button"
                aria-pressed={form.theme === theme}
                onClick={() => patch({ theme })}
                className={
                  form.theme === theme
                    ? "rounded-xl border border-accent/40 bg-accent-soft px-3 py-3 text-left text-[12.5px] font-medium text-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
                    : "rounded-xl border border-line bg-bg/35 px-3 py-3 text-left text-[12.5px] font-medium text-muted hover:border-line-strong hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
                }
              >
                {theme === "dark" ? "Sombre" : "Clair"}
                <span className="mt-1 block text-[10.5px] font-normal text-subtle">
                  {theme === "dark" ? "Par défaut" : "Repos visuel"}
                </span>
              </button>
            ))}
          </div>

          <div>
            <span className="mb-1.5 block text-[12px] font-medium text-muted">
              Couleur d'accent
            </span>
            <div
              role="group"
              aria-label="Couleur d'accent"
              className="flex flex-wrap items-center gap-2"
            >
              {accentPresets.map((preset) => (
                <button
                  key={preset.value}
                  type="button"
                  aria-label={preset.name}
                  aria-pressed={form.accent.toLowerCase() === preset.value}
                  onClick={() => patch({ accent: preset.value })}
                  className={
                    form.accent.toLowerCase() === preset.value
                      ? "h-8 w-8 rounded-full border-2 border-text ring-2 ring-accent/30 focus-visible:outline-none focus-visible:ring-4 focus-visible:ring-accent/60"
                      : "h-8 w-8 rounded-full border border-white/15 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
                  }
                  style={{ backgroundColor: preset.value }}
                />
              ))}
              <input
                type="color"
                value={form.accent}
                onChange={(event) => patch({ accent: event.target.value })}
                aria-label="Couleur personnalisée"
                className="h-9 w-12 cursor-pointer rounded-lg border border-line bg-transparent p-1 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
              />
              <span className="text-[11px] text-subtle">{form.accent}</span>
            </div>
          </div>

          <ToggleRow
            title="Animations"
            description="Transitions et effets visuels de l'interface. Désactive-les si tu préfères une interface immédiate."
            checked={form.animations}
            onChange={(value) => patch({ animations: value })}
          />

          <ToggleRow
            title="Effets sonores"
            description="Petits sons discrets au clic, à la navigation et aux notifications. Désactive-les pour un launcher silencieux."
            checked={form.sounds}
            onChange={(value) => patch({ sounds: value })}
          />
        </Section>

        <Section
          icon={Languages}
          title="Général et identité"
          description="Langue de l'interface et pseudo utilisé dans Minecraft."
        >
          <Field label="Langue">
            <Select
              value={form.language}
              onChange={(event) => patch({ language: event.target.value })}
            >
              <option value="fr">Français</option>
              <option value="en" disabled>
                English (bientôt)
              </option>
            </Select>
          </Field>

          <Field
            label="Pseudo du joueur"
            hint="3 à 16 lettres, chiffres ou tirets bas. Ce pseudo est utilisé dans Minecraft et affiché en haut à gauche. Modifiable aussi depuis la barre latérale."
          >
            <Input
              value={form.localUsername}
              onChange={(event) => patch({ localUsername: event.target.value })}
              maxLength={16}
              placeholder="Joueur"
            />
          </Field>

          <div className="rounded-xl border border-warning/20 bg-warning/5 p-3.5">
            <p className="text-[11.5px] leading-relaxed text-warning">
              Mode local : les serveurs en ligne qui exigent une authentification
              Mojang sont refusés. La connexion Microsoft n'est pas encore
              disponible.
            </p>
          </div>
        </Section>

        <Section
          icon={Coffee}
          title="Java"
          description="Le Java requis par la version est téléchargé depuis Mojang si aucun Java compatible n'est trouvé."
        >
          <Field
            label="Chemin de Java"
            hint="Laisse vide pour utiliser le runtime Mojang ou un Java détecté automatiquement."
          >
            <div className="flex gap-2">
              <Input
                value={form.javaPath ?? ""}
                onChange={(event) =>
                  patch({ javaPath: event.target.value.trim() || null })
                }
                aria-label="Chemin de Java"
                placeholder="C:\Program Files\Java\jdk-25\bin\java.exe"
              />
              <Button
                variant="secondary"
                size="sm"
                onClick={() => void detectJava()}
                disabled={detecting}
                className="shrink-0"
              >
                {detecting ? "Détection…" : "Détecter"}
              </Button>
            </div>
          </Field>

          {javaError && (
            <p className="text-[11.5px] leading-relaxed text-subtle">
              {javaError}
            </p>
          )}

          {javaList.length > 0 && (
            <div className="space-y-1.5">
              {javaList.map((java) => (
                <button
                  key={java.path}
                  type="button"
                  onClick={() => patch({ javaPath: java.path })}
                  className="flex w-full items-center justify-between gap-3 rounded-xl border border-line bg-bg/35 px-3 py-2.5 text-left hover:border-line-strong"
                >
                  <span className="min-w-0">
                    <span className="block truncate text-[11.5px] text-text">
                      {java.path}
                    </span>
                    <span className="mt-0.5 block text-[10.5px] text-subtle">
                      Java {java.major} · {java.version} ·{" "}
                      {javaSourceLabels[java.source] ?? java.source}
                    </span>
                  </span>
                  {form.javaPath === java.path && (
                    <Check className="h-4 w-4 shrink-0 text-success" />
                  )}
                </button>
              ))}
            </div>
          )}

          {form.advancedMode && (
            <Field
              label="Arguments JVM supplémentaires"
              hint="Ajoutés après les arguments de Mojang. Exemple : -XX:+UseG1GC"
            >
              <Textarea
                value={form.jvmArgs}
                onChange={(event) => patch({ jvmArgs: event.target.value })}
                placeholder="-XX:+UseG1GC"
                className="font-mono text-[12px]"
              />
            </Field>
          )}
        </Section>

        <Section
          icon={Gauge}
          title="Performances"
          description="RAM allouée à Minecraft et résolution de la fenêtre de jeu."
        >
          <Field
            label={`RAM allouée · ${(form.defaultRamMb / 1024).toLocaleString("fr-FR", { maximumFractionDigits: 1 })} Go (${form.defaultRamMb} Mo)`}
            hint="Entre 1 Go et 64 Go. Cette valeur est appliquée à la version sélectionnée."
          >
            <input
              type="range"
              min={1024}
              max={65536}
              step={512}
              value={form.defaultRamMb}
              onChange={(event) =>
                patch({ defaultRamMb: Number(event.target.value) })
              }
              aria-label={`RAM allouée : ${form.defaultRamMb} Mo`}
              className="h-2 w-full cursor-pointer accent-accent"
            />
          </Field>

          <div className="grid grid-cols-2 gap-3">
            <Field label="Largeur" hint="Nombre entier entre 320 et 7680 pixels.">
              <Input
                type="number"
                inputMode="numeric"
                min={320}
                max={7680}
                step={1}
                value={widthText}
                onChange={(event) => {
                  setWidthText(event.target.value);
                  markDirty();
                }}
              />
            </Field>
            <Field label="Hauteur" hint="Nombre entier entre 240 et 4320 pixels.">
              <Input
                type="number"
                inputMode="numeric"
                min={240}
                max={4320}
                step={1}
                value={heightText}
                onChange={(event) => {
                  setHeightText(event.target.value);
                  markDirty();
                }}
              />
            </Field>
          </div>

          <ToggleRow
            title="Plein écran"
            description="Minecraft démarre en plein écran. La résolution ci-dessus reste utilisée en fenêtré."
            checked={form.fullscreen}
            onChange={(value) => patch({ fullscreen: value })}
          />
        </Section>

        <Section
          icon={SlidersHorizontal}
          title="Téléchargements"
          description="Parallélisme réel du moteur de téléchargement."
        >
          <Field
            label={`Téléchargements simultanés · ${form.maxConcurrentDownloads}`}
            hint="Entre 1 et 16. Une valeur plus basse réduit la charge réseau."
          >
            <input
              type="range"
              min={1}
              max={16}
              step={1}
              value={form.maxConcurrentDownloads}
              onChange={(event) =>
                patch({ maxConcurrentDownloads: Number(event.target.value) })
              }
              className="h-2 w-full cursor-pointer accent-accent"
            />
          </Field>

          <div className="rounded-xl border border-line bg-bg/35 p-3.5">
            <p className="text-[11.5px] leading-relaxed text-subtle">
              La limite de vitesse n'est pas encore implémentée. Aucun réglage
              fictif n'est affiché.
            </p>
          </div>
        </Section>

        <Section
          icon={RefreshCw}
          title="Mises à jour"
          description="Garde Éclat Launcher à jour sans chercher de fichier sur GitHub."
        >
          <div className="rounded-xl border border-line bg-bg/35 p-3.5">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex min-w-0 items-center gap-3">
                <div className="grid h-10 w-10 shrink-0 place-items-center rounded-xl bg-gradient-to-br from-[#ffca63] to-[#e5761a] text-accent-contrast shadow-[0_10px_28px_-14px_var(--accent)]">
                  <Sparkles className="h-4 w-4" />
                </div>
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="text-[12.5px] font-medium">
                      Éclat Launcher{" "}
                      {appVersion && (
                        <span className="font-mono text-[11px] text-subtle">
                          v{appVersion}
                        </span>
                      )}
                    </p>
                    {updateInfo ? (
                      <Badge variant="accent">
                        Mise à jour {updateInfo.version}
                      </Badge>
                    ) : checkedLabel && !updateChecking && !updateLastError ? (
                      <Badge variant="success">
                        <Check className="h-3 w-3" />
                        À jour
                      </Badge>
                    ) : null}
                  </div>
                  <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                    {updateStatus}
                  </p>
                </div>
              </div>
              <div className="flex flex-wrap items-center gap-2">
                {updateInfo && (
                  <Button
                    variant="primary"
                    size="sm"
                    onClick={openUpdateDialog}
                    disabled={updateBusy}
                  >
                    {updateBusy ? (
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    ) : (
                      <Download className="h-3.5 w-3.5" />
                    )}
                    {updateBusy ? "Mise à jour en cours…" : "Installer la mise à jour"}
                  </Button>
                )}
                <Button
                  variant="secondary"
                  size="sm"
                  onClick={() => void checkUpdatesNow(true)}
                  disabled={updateChecking || updateBusy}
                >
                  {updateChecking ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  ) : (
                    <RefreshCw className="h-3.5 w-3.5" />
                  )}
                  {updateChecking ? "Vérification…" : "Vérifier les mises à jour"}
                </Button>
              </div>
            </div>
            {updateLastError && (
              <p className="mt-2.5 rounded-lg border border-danger/20 bg-danger/5 px-2.5 py-2 text-[11px] leading-relaxed text-danger">
                {updateLastError}
              </p>
            )}
            {!isTauri && (
              <p className="mt-2.5 text-[11px] leading-relaxed text-subtle">
                Aperçu navigateur : la version 0.8.0 et son téléchargement sont
                simulés pour montrer l'interface. La vraie mise à jour demande
                l'application Windows.
              </p>
            )}
          </div>
          <ToggleRow
            title="Vérifier au démarrage"
            description="Une vérification silencieuse est faite au lancement, au plus une fois toutes les 24 h. Seul GitHub est contacté ; aucune donnée n'est envoyée."
            checked={form.checkUpdates}
            onChange={(value) => patch({ checkUpdates: value })}
          />
        </Section>

        <Section
          icon={ShieldCheck}
          title="Confidentialité et avancé"
          description="Aucune télémétrie. Les options non implémentées restent désactivées."
        >
          <ToggleRow
            title="Télémétrie"
            description="Aucune télémétrie n'est implémentée dans Éclat Launcher."
            checked={false}
            onChange={() => undefined}
            disabled
          />

          <ToggleRow
            title="Mode avancé"
            description="Affiche les arguments JVM et les options techniques."
            checked={form.advancedMode}
            onChange={(value) => patch({ advancedMode: value })}
          />
        </Section>

        <Section
          icon={Award}
          title="Badges et récompenses"
          description="Des badges locaux facultatifs, avec animations et sons au déblocage."
        >
          <ToggleRow
            title="Activer les badges"
            description="Affiche l'onglet Badges et déclenche les animations et les sons de déblocage. Les statistiques restent enregistrées localement même si les badges sont désactivés."
            checked={form.badgesEnabled}
            onChange={(value) => patch({ badgesEnabled: value })}
          />
        </Section>

        <Section
          icon={Archive}
          title="Sauvegarde complète"
          description="Emporte tes réglages et tes sauvegardes de mondes sur un autre PC."
        >
          <p className="rounded-xl border border-line bg-bg/35 px-3 py-2.5 text-[11.5px] leading-relaxed text-muted">
            « Exporter tout » crée une seule archive <span className="font-mono">.zip</span>{" "}
            avec tes réglages et tes sauvegardes de mondes. Dépose-la dans
            OneDrive ou Google Drive pour la retrouver sur un autre PC.
            « Importer » ajoute les sauvegardes de l'archive et applique ses
            réglages (thème, pseudo, résolution…), sans supprimer tes
            sauvegardes déjà présentes. Par sécurité, le chemin Java et les
            arguments JVM de l'archive sont ignorés : tes réglages Java restent
            inchangés.
          </p>
          <div className="flex flex-wrap gap-2">
            <Button
              variant="secondary"
              size="sm"
              onClick={() => void exportAll()}
              disabled={transferBusy !== null || runningJobs > 0}
            >
              {transferBusy === "export" ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <Download className="h-3.5 w-3.5" />
              )}
              {transferBusy === "export" ? "Export en cours…" : "Exporter tout"}
            </Button>
            <Button
              variant="secondary"
              size="sm"
              onClick={() => void chooseImport()}
              disabled={transferBusy !== null || runningJobs > 0}
            >
              {transferBusy === "import" ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <Upload className="h-3.5 w-3.5" />
              )}
              Importer une sauvegarde
            </Button>
          </div>
          {lastExport && (
            <p className="break-all rounded-xl border border-success/20 bg-success/5 px-3 py-2.5 text-[11px] leading-relaxed text-success">
              Dernier export : {lastExport}
            </p>
          )}
          {!isTauri && (
            <p className="text-[11px] leading-relaxed text-subtle">
              Aperçu navigateur : l'export et l'import réels demandent
              l'application Windows.
            </p>
          )}
        </Section>

        <Section
          icon={HardDrive}
          title="Stockage"
          description="Chemins utilisés par le launcher et les installations."
        >
          {paths ? (
            <div className="space-y-1.5">
              {[
                ["Racine", paths.root],
                ["Instances", paths.instances],
                ["Partagé", paths.shared],
                ["Journaux", paths.logs],
                ["Sauvegardes", paths.backups],
              ].map(([label, value]) => (
                <div
                  key={label}
                  className="flex items-start gap-2.5 rounded-xl border border-line bg-bg/35 px-3 py-2.5"
                >
                  <FolderOpen className="mt-0.5 h-3.5 w-3.5 shrink-0 text-subtle" />
                  <div className="min-w-0">
                    <p className="text-[10.5px] font-medium uppercase tracking-wider text-subtle">
                      {label}
                    </p>
                    <p className="mt-0.5 break-all font-mono text-[11px] text-muted">
                      {value}
                    </p>
                  </div>
                </div>
              ))}
            </div>
          ) : (
            <p className="text-[11.5px] text-subtle">
              Les chemins n'ont pas pu être lus pour le moment.
            </p>
          )}
          {!isTauri && (
            <p className="text-[11px] leading-relaxed text-subtle">
              Aperçu navigateur : ces chemins sont indicatifs. L'application
              Windows utilise %APPDATA%\EclatLauncher.
            </p>
          )}
        </Section>
      </div>

      <Card className="flex flex-wrap items-center justify-between gap-3 p-4">
        <div className="flex items-center gap-2 text-[11.5px] text-subtle">
          <Terminal className="h-4 w-4" />
          Les réglages sont stockés localement dans SQLite.
        </div>
        <div className="flex items-center gap-2">
          {saved && (
            <span className="flex items-center gap-1 text-[11.5px] text-success">
              <Sparkles className="h-3.5 w-3.5" />
              Enregistré
            </span>
          )}
          <Button
            variant="primary"
            size="sm"
            onClick={() => void save()}
            disabled={saving}
          >
            <Save className="h-3.5 w-3.5" />
            {saving ? "Enregistrement…" : "Enregistrer"}
          </Button>
        </div>
      </Card>

      <Dialog
        open={importCandidate !== null}
        onOpenChange={(open) => {
          if (!open && transferBusy !== "import") setImportCandidate(null);
        }}
      >
        <DialogContent>
          <DialogTitle className="font-display text-xl font-semibold">
            Importer cette sauvegarde ?
          </DialogTitle>
          <DialogDescription className="mt-2 text-sm leading-relaxed">
            {importFileName ? `Le fichier « ${importFileName} » va être importé. ` : ""}
            Les réglages de l'archive (thème, pseudo, résolution…) remplacent
            tes réglages actuels. Par sécurité, le chemin Java et les arguments
            JVM de l'archive sont ignorés : tes réglages Java restent inchangés.
            Les sauvegardes de mondes sont recopiées. Aucune sauvegarde
            existante n'est supprimée.
          </DialogDescription>
          <DialogActions>
            <DialogClose asChild>
              <Button
                variant="secondary"
                size="sm"
                disabled={transferBusy === "import"}
              >
                Annuler
              </Button>
            </DialogClose>
            <Button
              variant="primary"
              size="sm"
              disabled={transferBusy === "import"}
              onClick={() => void confirmImport()}
            >
              {transferBusy === "import" ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <Upload className="h-3.5 w-3.5" />
              )}
              {transferBusy === "import" ? "Import en cours…" : "Importer"}
            </Button>
          </DialogActions>
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
