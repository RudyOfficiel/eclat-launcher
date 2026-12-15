import { useEffect, useState } from "react";
import { FileText, RefreshCw, Trash2 } from "lucide-react";
import { motion } from "motion/react";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { errorMessage, ipc, isTauri } from "../../lib/ipc";
import { useJobsStore } from "../../stores/jobs";

export function LogsPage() {
  const liveLogs = useJobsStore((state) => state.logs);
  const clearLogs = useJobsStore((state) => state.clearLogs);
  const [fileLogs, setFileLogs] = useState<string[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reloadKey, setReloadKey] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    ipc
      .readLatestLog()
      .then((lines) => {
        if (!cancelled) setFileLogs(lines);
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

  const lines = liveLogs.length > 0 ? liveLogs : fileLogs;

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
              Journaux
            </h1>
            <Badge variant="accent">Phase 2</Badge>
            {liveLogs.length > 0 && <Badge variant="success">En direct</Badge>}
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Sortie de Minecraft et du lanceur. Le journal reste sur ce PC et
            n'est jamais envoyé automatiquement.
          </p>
        </div>
        <div className="flex gap-2">
          {liveLogs.length > 0 && (
            <Button variant="ghost" size="sm" onClick={clearLogs}>
              <Trash2 className="h-3.5 w-3.5" />
              Effacer l'affichage
            </Button>
          )}
          <Button
            variant="secondary"
            size="sm"
            onClick={() => setReloadKey((value) => value + 1)}
            disabled={loading}
          >
            <RefreshCw
              className={loading ? "h-3.5 w-3.5 animate-spin" : "h-3.5 w-3.5"}
            />
            Actualiser
          </Button>
        </div>
      </header>

      {!isTauri && (
        <Card className="border-warning/25 bg-warning/5 p-4">
          <p className="text-[12.5px] leading-relaxed text-warning">
            Aperçu navigateur : aucun journal réel n'est disponible ici. Lance
            le jeu dans l'application Windows pour créer un journal.
          </p>
        </Card>
      )}

      <Card className="overflow-hidden">
        <div className="flex items-center justify-between gap-3 border-b border-line px-4 py-3">
          <div className="flex items-center gap-2 text-[12px] text-muted">
            <FileText className="h-4 w-4 text-subtle" />
            latest.log
          </div>
          <span className="text-[11px] text-subtle">
            {lines.length} ligne{lines.length > 1 ? "s" : ""}
          </span>
        </div>

        {loading ? (
          <div className="space-y-2 p-4">
            {Array.from({ length: 8 }).map((_, index) => (
              <div
                key={index}
                className="h-3 animate-pulse rounded bg-panel-strong/60"
              />
            ))}
          </div>
        ) : error ? (
          <div className="p-6 text-center">
            <p className="text-sm font-medium text-danger">
              Le journal n'a pas pu être lu.
            </p>
            <p className="mt-1 text-xs text-muted">{error}</p>
          </div>
        ) : lines.length === 0 ? (
          <div className="flex flex-col items-center justify-center px-4 py-14 text-center">
            <FileText className="h-6 w-6 text-subtle" />
            <p className="mt-3 text-sm font-medium">Aucun journal</p>
            <p className="mt-1 max-w-sm text-xs leading-relaxed text-subtle">
              Lance Minecraft une première fois. La sortie du jeu apparaîtra ici
              et sera écrite dans latest.log.
            </p>
          </div>
        ) : (
          <pre className="max-h-[62vh] overflow-auto bg-black/35 p-4 font-mono text-[11.5px] leading-relaxed text-muted">
            {lines.map((line, index) => (
              <div
                key={`${index}-${line.slice(0, 24)}`}
                className="whitespace-pre-wrap break-words"
              >
                {line || " "}
              </div>
            ))}
          </pre>
        )}
      </Card>
    </motion.div>
  );
}
