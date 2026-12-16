import { useCallback, useEffect, useState } from "react";
import {
  AlertTriangle,
  Check,
  ClipboardCopy,
  Cpu,
  Gauge,
  HardDrive,
  Info,
  Loader2,
  MemoryStick,
  RefreshCw,
  Sparkles,
} from "lucide-react";
import { motion } from "motion/react";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { errorMessage, isTauri } from "../../lib/ipc";
import { systemIpc } from "../../lib/ipcSystem";
import type { HardwareReport, Preset } from "../../lib/ipcSystem";
import { useAppStore } from "../../stores/app";
import { useToastStore } from "../../stores/toasts";

function formatMb(valueMb: number): string {
  if (valueMb <= 0) return "Indisponible";
  if (valueMb >= 1024) {
    const go = valueMb / 1024;
    return `${Number.isInteger(go) ? go.toFixed(0) : go.toFixed(1)} Go`;
  }
  return `${valueMb} Mo`;
}

function Row({
  icon: Icon,
  label,
  value,
  hint,
  muted = false,
}: {
  icon: typeof Cpu;
  label: string;
  value: string;
  hint?: string;
  muted?: boolean;
}) {
  return (
    <div className="flex items-start gap-3 rounded-xl border border-line bg-bg/35 p-3">
      <Icon className="mt-0.5 h-4 w-4 shrink-0 text-subtle" />
      <div className="min-w-0">
        <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-subtle">
          {label}
        </p>
        <p
          className={
            muted
              ? "mt-0.5 text-[12.5px] text-muted"
              : "mt-0.5 break-words text-[12.5px] font-medium"
          }
        >
          {value}
        </p>
        {hint && (
          <p className="mt-1 text-[11px] leading-relaxed text-subtle">{hint}</p>
        )}
      </div>
    </div>
  );
}

export function OptimizePage() {
  const activeProfile = useAppStore((state) => state.activeProfile);
  const updateProfile = useAppStore((state) => state.updateProfile);
  const push = useToastStore((state) => state.push);

  const [report, setReport] = useState<HardwareReport | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reloadKey, setReloadKey] = useState(0);
  const [selected, setSelected] = useState<Preset | null>(null);
  const [applying, setApplying] = useState(false);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    systemIpc
      .getHardware()
      .then((data) => {
        if (cancelled) return;
        setReport(data);
        const recommended = data.recommendation?.presets.find(
          (preset) => preset.id === data.recommendation?.preset,
        );
        setSelected(recommended ?? data.recommendation?.presets[0] ?? null);
      })
      .catch((err: unknown) => {
        if (!cancelled) setError(errorMessage(err));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [reloadKey]);

  const hardware = report?.hardware ?? null;
  const recommendation = report?.recommendation ?? null;

  const apply = useCallback(async () => {
    if (!selected) return;
    if (!activeProfile) {
      push({
        tone: "error",
        title: "Aucun profil actif",
        message: "Crée ou active un profil avant d'appliquer une valeur de RAM.",
      });
      return;
    }
    setApplying(true);
    try {
      await updateProfile(activeProfile.id, {
        name: activeProfile.name,
        playerName: activeProfile.playerName,
        description: activeProfile.description,
        mcVersion: activeProfile.mcVersion,
        loader: activeProfile.loader,
        loaderVersion: activeProfile.loaderVersion,
        ramMb: selected.ramMb,
      });
      push({
        tone: "success",
        title: "RAM du profil mise à jour",
        message: `${activeProfile.name} utilisera ${formatMb(selected.ramMb)} au prochain lancement.`,
      });
    } catch (err) {
      push({
        tone: "error",
        title: "Impossible d'appliquer le preset",
        message: errorMessage(err),
      });
    } finally {
      setApplying(false);
    }
  }, [activeProfile, push, selected, updateProfile]);

  const copyArgs = useCallback(async () => {
    if (!selected) return;
    if (!selected.jvmArgs) {
      push({
        tone: "info",
        title: "Aucun argument à copier",
        message: "Ce preset garde les réglages Java par défaut.",
      });
      return;
    }
    try {
      await navigator.clipboard.writeText(selected.jvmArgs);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
      push({
        tone: "success",
        title: "Arguments copiés",
        message:
          "Colle-les dans Paramètres → Java (active le mode avancé) → Arguments JVM.",
      });
    } catch (err) {
      push({
        tone: "error",
        title: "Copie impossible",
        message: errorMessage(err),
      });
    }
  }, [push, selected]);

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
              Optimisation
            </h1>
            <Badge variant="accent">
              {isTauri ? "Mesures réelles" : "Aperçu navigateur"}
            </Badge>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Analyse du matériel et choix de la mémoire allouée à Minecraft. Les
            presets ne changent que la RAM et les arguments Java, jamais les
            réglages graphiques du jeu.
          </p>
        </div>
        <Button
          variant="secondary"
          size="sm"
          onClick={() => setReloadKey((value) => value + 1)}
          disabled={loading}
        >
          <RefreshCw className={loading ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"} />
          Actualiser
        </Button>
      </header>

      {!isTauri && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Aperçu navigateur : seuls le nombre de cœurs et une RAM approximative
            sont disponibles. Le disque et le GPU sont marqués indisponibles.
            L'application Windows mesure le matériel réel.
          </p>
        </Card>
      )}

      {loading && (
        <Card className="flex items-center gap-3 p-5 text-sm text-muted">
          <Loader2 className="h-4 w-4 animate-spin" />
          Détection du matériel…
        </Card>
      )}

      {error && !loading && (
        <Card className="border-danger/25 bg-danger/5 p-5" role="alert">
          <p className="text-sm font-medium text-danger">
            La détection du matériel a échoué.
          </p>
          <p className="mt-1 text-[12.5px] leading-relaxed text-muted">{error}</p>
          <Button className="mt-3" size="sm" onClick={() => setReloadKey((v) => v + 1)}>
            Réessayer
          </Button>
        </Card>
      )}

      {hardware && !loading && (
        <div className="grid gap-5 xl:grid-cols-[1.1fr_0.9fr]">
          <Card className="p-5">
            <div className="flex items-start gap-3">
              <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl border border-accent/20 bg-accent-soft text-accent">
                <Cpu className="h-4 w-4" />
              </div>
              <div>
                <h2 className="font-display text-base font-semibold">
                  Matériel détecté
                </h2>
                <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                  Valeurs lues sur cette machine, sans estimation.
                </p>
              </div>
            </div>

            <div className="mt-5 grid gap-2.5 sm:grid-cols-2">
              <Row icon={Cpu} label="Processeur" value={hardware.cpuBrand} />
              <Row
                icon={Gauge}
                label="Cœurs"
                value={
                  hardware.cpuPhysicalCores
                    ? `${hardware.cpuPhysicalCores} physiques · ${hardware.cpuLogicalCores} logiques`
                    : `${hardware.cpuLogicalCores} logiques`
                }
              />
              <Row
                icon={MemoryStick}
                label="Mémoire vive"
                value={formatMb(hardware.totalRamMb)}
              />
              <Row
                icon={HardDrive}
                label="Disque du lanceur"
                value={
                  hardware.diskFreeMb > 0
                    ? `${formatMb(hardware.diskFreeMb)} libres sur ${formatMb(hardware.diskTotalMb)}`
                    : "Indisponible"
                }
                hint={hardware.diskMount ?? undefined}
                muted={hardware.diskFreeMb <= 0}
              />
              <Row
                icon={Sparkles}
                label="GPU"
                value={hardware.gpu ?? "Indisponible"}
                hint={hardware.gpuNote}
                muted={!hardware.gpu}
              />
              <Row
                icon={Info}
                label="Système"
                value={`${hardware.osName} ${hardware.osVersion}`.trim()}
                hint={`Architecture ${hardware.architecture}`}
              />
            </div>
          </Card>

          <Card className="border-accent/20 bg-accent-soft/20 p-5">
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-start gap-3">
                <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl border border-accent/25 bg-accent-soft text-accent">
                  <Gauge className="h-4 w-4" />
                </div>
                <div>
                  <h2 className="font-display text-base font-semibold">
                    Recommandation
                  </h2>
                  <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                    Calculée à partir des mesures, pas d'un profil type.
                  </p>
                </div>
              </div>
              {recommendation && (
                <Badge variant="accent">
                  {recommendation.presets.find((p) => p.id === recommendation.preset)
                    ?.label ?? recommendation.preset}
                </Badge>
              )}
            </div>

            {recommendation ? (
              <>
                <div className="mt-5 flex items-end gap-2">
                  <p className="font-display text-4xl font-semibold tracking-tight text-accent">
                    {recommendation.recommendedRamMb}
                  </p>
                  <p className="pb-1 text-sm text-muted">Mo de RAM</p>
                </div>
                <p className="mt-2 text-[12px] leading-relaxed text-muted">
                  {recommendation.ramReason}
                </p>
                <p className="mt-3 rounded-xl border border-line bg-bg/40 px-3 py-2.5 text-[11.5px] leading-relaxed text-muted">
                  {recommendation.presetReason}
                </p>
                <p className="mt-3 text-[11.5px] leading-relaxed text-subtle">
                  {recommendation.jvmReason}
                </p>
                {recommendation.warnings.length > 0 && (
                  <ul className="mt-3 space-y-1.5">
                    {recommendation.warnings.map((warning) => (
                      <li
                        key={warning}
                        className="flex items-start gap-2 rounded-lg border border-warning/20 bg-warning/10 px-3 py-2 text-[11.5px] leading-relaxed text-warning"
                      >
                        <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
                        {warning}
                      </li>
                    ))}
                  </ul>
                )}
              </>
            ) : (
              <p className="mt-5 rounded-xl border border-line bg-bg/40 p-3 text-[12px] leading-relaxed text-muted">
                La RAM totale n'est pas disponible dans cet aperçu. La
                recommandation réelle est calculée par l'application Windows.
              </p>
            )}
          </Card>
        </div>
      )}

      {recommendation && !loading && (
        <Card className="p-5">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="font-display text-base font-semibold">Presets</h2>
              <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                Choisis une valeur de RAM. Le preset règle aussi les arguments
                Java proposés.
              </p>
            </div>
            <div className="flex flex-wrap gap-2">
              <Button
                variant="secondary"
                size="sm"
                onClick={() => void copyArgs()}
                disabled={!selected}
              >
                {copied ? <Check className="h-3.5 w-3.5" /> : <ClipboardCopy className="h-3.5 w-3.5" />}
                Copier les arguments
              </Button>
              <Button
                size="sm"
                onClick={() => void apply()}
                disabled={!selected || applying || !activeProfile}
              >
                {applying && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
                Appliquer au profil
              </Button>
            </div>
          </div>

          <div className="mt-4 grid gap-3 md:grid-cols-3">
            {recommendation.presets.map((preset) => {
              const active = selected?.id === preset.id;
              return (
                <button
                  key={preset.id}
                  type="button"
                  aria-pressed={active}
                  aria-label={`Preset ${preset.label}, ${preset.ramMb} Mo de RAM`}
                  onClick={() => setSelected(preset)}
                  className={
                    active
                      ? "rounded-2xl border border-accent/40 bg-accent-soft p-4 text-left transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
                      : "rounded-2xl border border-line bg-bg/35 p-4 text-left transition-colors hover:border-line-strong hover:bg-panel-strong focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
                  }
                >
                  <div className="flex items-center justify-between gap-2">
                    <p className="font-display text-sm font-semibold">{preset.label}</p>
                    {active && <Check className="h-4 w-4 text-accent" />}
                  </div>
                  <p className="mt-2 font-display text-2xl font-semibold tracking-tight">
                    {preset.ramMb}
                    <span className="ml-1 text-xs font-medium text-muted">Mo</span>
                  </p>
                  <p className="mt-2 text-[11.5px] leading-relaxed text-muted">
                    {preset.description}
                  </p>
                  <p className="mt-2 break-words rounded-lg border border-line/70 bg-bg/50 px-2 py-1.5 font-mono text-[10px] leading-relaxed text-subtle">
                    {preset.jvmArgs || "Aucun argument Java"}
                  </p>
                </button>
              );
            })}
          </div>

          {!activeProfile && (
            <p className="mt-4 rounded-xl border border-warning/20 bg-warning/10 px-3 py-2.5 text-[11.5px] leading-relaxed text-warning">
              Aucun profil actif. Active un profil dans l'onglet Profils pour
              appliquer une valeur de RAM.
            </p>
          )}
          <p className="mt-3 text-[11px] leading-relaxed text-subtle">
            « Appliquer au profil » modifie seulement la RAM du profil actif
            {activeProfile ? ` « ${activeProfile.name} »` : ""}. Les arguments
            Java se copient vers Paramètres → Java (mode avancé).
          </p>
        </Card>
      )}
    </motion.div>
  );
}
