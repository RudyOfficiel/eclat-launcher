import { useEffect, useState } from "react";
import {
  Cpu,
  Gauge,
  MemoryStick,
  Pause,
  Play,
  RefreshCw,
} from "lucide-react";
import { motion } from "motion/react";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { ProgressBar } from "../../components/ui/ProgressBar";
import { errorMessage, isTauri } from "../../lib/ipc";
import { systemIpc } from "../../lib/ipcSystem";
import type { UsageSnapshot } from "../../lib/ipcSystem";

const REFRESH_MS = 2000;

function formatMb(valueMb: number | null): string {
  if (valueMb === null) return "Indisponible";
  if (valueMb >= 1024) {
    const go = valueMb / 1024;
    return `${Number.isInteger(go) ? go.toFixed(0) : go.toFixed(1)} Go`;
  }
  return `${valueMb} Mo`;
}

function formatUptime(seconds: number | null): string {
  if (seconds === null) return "Indisponible";
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  if (hours > 0) return `${hours} h ${minutes.toString().padStart(2, "0")} min`;
  return `${minutes} min`;
}

export function HardwarePage() {
  const [snapshot, setSnapshot] = useState<UsageSnapshot | null>(null);
  const [paused, setPaused] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [cpuReady, setCpuReady] = useState(false);
  const [reloadKey, setReloadKey] = useState(0);

  useEffect(() => {
    if (paused) return;
    let cancelled = false;
    let timer: number | undefined;
    let samples = 0;
    setCpuReady(false);

    const tick = async () => {
      try {
        const data = await systemIpc.getUsage();
        if (cancelled) return;
        samples += 1;
        // La première mesure du processeur sert seulement de référence :
        // elle vaut souvent 0 et ne doit pas être présentée comme réelle.
        if (samples >= 2) setCpuReady(true);
        setSnapshot(data);
        setError(null);
      } catch (err) {
        if (!cancelled) setError(errorMessage(err));
      } finally {
        if (!cancelled) setLoading(false);
      }
      if (!cancelled) {
        timer = window.setTimeout(() => void tick(), REFRESH_MS);
      }
    };

    void tick();
    return () => {
      cancelled = true;
      if (timer !== undefined) window.clearTimeout(timer);
    };
  }, [paused, reloadKey]);

  const cpuRaw = snapshot?.cpuPercent ?? null;
  const cpu = cpuReady ? cpuRaw : null;
  const cpuPending = cpuRaw !== null && (!cpuReady || loading);
  const used = snapshot?.usedRamMb ?? null;
  const total = snapshot?.totalRamMb ?? null;
  const ramPercent = used !== null && total ? (used / total) * 100 : null;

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
              Matériel
            </h1>
            <Badge variant="accent">Temps réel</Badge>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Utilisation réelle du processeur et de la mémoire, lue toutes les
            deux secondes. Les valeurs indisponibles restent annoncées comme
            telles.
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Badge variant={paused ? "warning" : "success"}>
            {paused ? "En pause" : "En direct"}
          </Badge>
          <Button
            variant={paused ? "primary" : "secondary"}
            size="sm"
            onClick={() => setPaused((value) => !value)}
          >
            {paused ? (
              <Play className="h-3.5 w-3.5" />
            ) : (
              <Pause className="h-3.5 w-3.5" />
            )}
            {paused ? "Reprendre" : "Pause"}
          </Button>
        </div>
      </header>

      {!isTauri && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            L'aperçu navigateur ne peut pas lire l'utilisation réelle du système.
            Les champs restent vides au lieu d'afficher une valeur inventée.
          </p>
        </Card>
      )}

      {error && (
        <Card className="border-danger/25 bg-danger/5 p-4" role="alert">
          <p className="text-sm font-medium text-danger">La mesure a échoué.</p>
          <p className="mt-1 text-[12.5px] leading-relaxed text-muted">{error}</p>
          <Button
            className="mt-3"
            size="sm"
            onClick={() => {
              setError(null);
              setPaused(false);
              setLoading(true);
              setReloadKey((value) => value + 1);
            }}
          >
            <RefreshCw className="h-3.5 w-3.5" />
            Réessayer
          </Button>
        </Card>
      )}

      <div className="grid gap-5 lg:grid-cols-2">
        <Card className="p-5">
          <div className="flex items-start gap-3">
            <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl border border-accent/20 bg-accent-soft text-accent">
              <Cpu className="h-4 w-4" />
            </div>
            <div className="flex-1">
              <div className="flex items-center justify-between gap-2">
                <h2 className="font-display text-base font-semibold">
                  Processeur
                </h2>
                <span className="font-display text-2xl font-semibold tracking-tight">
                  {cpu !== null ? `${Math.round(cpu)} %` : "—"}
                </span>
              </div>
              <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                Charge globale de tous les cœurs.
              </p>
            </div>
          </div>
          <ProgressBar
            className="mt-4"
            value={cpu ?? 0}
            tone={(cpu ?? 0) >= 85 ? "danger" : "accent"}
            label="Utilisation du processeur"
          />
          {cpu === null && (
            <p className="mt-3 text-[11.5px] leading-relaxed text-subtle">
              {cpuPending
                ? "Première mesure en cours…"
                : paused
                  ? "Mesure en pause."
                  : "Mesure indisponible."}
            </p>
          )}
        </Card>

        <Card className="p-5">
          <div className="flex items-start gap-3">
            <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl border border-accent/20 bg-accent-soft text-accent">
              <MemoryStick className="h-4 w-4" />
            </div>
            <div className="flex-1">
              <div className="flex items-center justify-between gap-2">
                <h2 className="font-display text-base font-semibold">Mémoire</h2>
                <span className="font-display text-2xl font-semibold tracking-tight">
                  {ramPercent !== null ? `${Math.round(ramPercent)} %` : "—"}
                </span>
              </div>
              <p className="mt-0.5 text-[11.5px] leading-relaxed text-subtle">
                {used !== null && total !== null
                  ? `${formatMb(used)} utilisés sur ${formatMb(total)}`
                  : "Utilisation réelle indisponible."}
              </p>
            </div>
          </div>
          <ProgressBar
            className="mt-4"
            value={ramPercent ?? 0}
            tone={(ramPercent ?? 0) >= 85 ? "danger" : "accent"}
            label="Utilisation de la mémoire"
          />
        </Card>
      </div>

      <Card className="p-5">
        <div className="flex items-start gap-3">
          <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl border border-line bg-panel-strong text-subtle">
            <Gauge className="h-4 w-4" />
          </div>
          <div>
            <h2 className="font-display text-base font-semibold">GPU</h2>
            <p className="mt-0.5 text-[12.5px] leading-relaxed text-muted">
              {snapshot?.gpu ?? "Indisponible"}
            </p>
            <p className="mt-1 text-[11.5px] leading-relaxed text-subtle">
              {snapshot?.gpuNote ??
                "La détection du GPU n'est pas disponible dans cette version."}
            </p>
          </div>
        </div>
      </Card>

      <Card className="p-5">
        <div className="grid gap-4 sm:grid-cols-2">
          <div>
            <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-subtle">
              Temps de fonctionnement
            </p>
            <p className="mt-0.5 text-[12.5px] text-muted">
              {formatUptime(snapshot?.uptimeSecs ?? null)}
            </p>
          </div>
          <div>
            <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-subtle">
              Fréquence
            </p>
            <p className="mt-0.5 text-[12.5px] text-muted">
              {paused ? "Mesure en pause" : "Toutes les 2 secondes"}
            </p>
          </div>
        </div>
        <p className="mt-4 text-[11px] leading-relaxed text-subtle">
          Ces valeurs viennent du système d'exploitation. La première mesure du
          processeur peut être nulle : elle sert de référence à la suivante.
        </p>
      </Card>
    </motion.div>
  );
}
