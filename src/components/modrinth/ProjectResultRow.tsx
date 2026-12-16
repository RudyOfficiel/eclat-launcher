import { useEffect, useState } from "react";
import { Download, Loader2 } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { safeIconUrl, type ModSearchHit } from "../../lib/ipcMods";
import { Badge } from "../ui/Badge";
import { Button } from "../ui/Button";

export function formatDownloads(value: number): string {
  return new Intl.NumberFormat("fr-FR", {
    notation: "compact",
    maximumFractionDigits: 1,
  }).format(value);
}

export function formatBytes(value: number): string {
  if (!Number.isFinite(value) || value <= 0) return "0 o";
  const units = ["o", "Ko", "Mo", "Go"];
  let size = value;
  let unit = 0;
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }
  return `${size.toFixed(unit === 0 ? 0 : 1)} ${units[unit]}`;
}

export function mergeHits(
  current: ModSearchHit[],
  incoming: ModSearchHit[],
): ModSearchHit[] {
  const seen = new Set(current.map((hit) => hit.projectId));
  const merged = [...current];
  for (const hit of incoming) {
    if (!hit.projectId || seen.has(hit.projectId)) continue;
    seen.add(hit.projectId);
    merged.push(hit);
  }
  return merged;
}

export function addToSet(set: Set<string>, value: string): Set<string> {
  const next = new Set(set);
  next.add(value);
  return next;
}

export function removeFromSet(set: Set<string>, value: string): Set<string> {
  const next = new Set(set);
  next.delete(value);
  return next;
}

function ProjectIcon({
  url,
  title,
  fallback: Fallback,
}: {
  url: string | null;
  title: string;
  fallback: LucideIcon;
}) {
  const [failed, setFailed] = useState(false);
  const safeUrl = safeIconUrl(url);
  useEffect(() => {
    setFailed(false);
  }, [safeUrl]);
  if (!safeUrl || failed) {
    return (
      <div className="grid h-11 w-11 shrink-0 place-items-center rounded-lg border border-line bg-panel text-subtle">
        <Fallback className="h-5 w-5" />
      </div>
    );
  }
  return (
    <img
      src={safeUrl}
      alt={`Icône de ${title}`}
      loading="lazy"
      referrerPolicy="no-referrer"
      onError={() => setFailed(true)}
      className="h-11 w-11 shrink-0 rounded-lg border border-line bg-panel-strong object-cover"
    />
  );
}

export function ProjectResultRow({
  hit,
  installed,
  busy,
  disabled,
  onInstall,
  fallbackIcon,
  disabledHint,
}: {
  hit: ModSearchHit;
  installed: boolean;
  busy: boolean;
  disabled: boolean;
  onInstall: () => void;
  fallbackIcon: LucideIcon;
  disabledHint?: string;
}) {
  return (
    <div className="flex flex-wrap items-start gap-3 rounded-xl border border-line bg-bg/35 p-3 transition-all duration-200 hover:-translate-y-0.5 hover:border-line-strong hover:bg-panel/60">
      <ProjectIcon
        url={hit.iconUrl}
        title={hit.title}
        fallback={fallbackIcon}
      />

      <div className="min-w-0 flex-1">
        <div className="flex flex-wrap items-center gap-2">
          <p className="truncate text-[13.5px] font-medium text-text">
            {hit.title}
          </p>
          {installed && <Badge variant="success">Installé</Badge>}
        </div>
        <p className="mt-0.5 text-[11.5px] text-subtle">
          {hit.author || "Auteur inconnu"}
          {hit.downloads > 0 && ` · ${formatDownloads(hit.downloads)} téléchargements`}
        </p>
        <p className="mt-1 line-clamp-2 text-[12px] leading-relaxed text-muted">
          {hit.description || "Aucune description fournie."}
        </p>
        {hit.categories.length > 0 && (
          <div className="mt-2 flex flex-wrap gap-1.5">
            {hit.categories.slice(0, 4).map((category) => (
              <Badge key={category} variant="outline">
                {category}
              </Badge>
            ))}
          </div>
        )}
      </div>

      <Button
        size="sm"
        variant={installed ? "secondary" : "primary"}
        disabled={disabled || busy}
        title={disabled && disabledHint ? disabledHint : undefined}
        onClick={onInstall}
        aria-label={installed ? `Réinstaller ${hit.title}` : `Installer ${hit.title}`}
        className="shrink-0"
      >
        {busy ? (
          <Loader2 className="h-3.5 w-3.5 animate-spin" />
        ) : (
          <Download className="h-3.5 w-3.5" />
        )}
        {busy ? "Installation" : installed ? "Réinstaller" : "Installer"}
      </Button>
    </div>
  );
}
