import { cn } from "../../lib/cn";

export function ProgressBar({
  value,
  className,
  tone = "accent",
  label = "Progression",
}: {
  value: number;
  className?: string;
  tone?: "accent" | "success" | "danger";
  label?: string;
}) {
  const toneClass =
    tone === "success"
      ? "bg-success"
      : tone === "danger"
        ? "bg-danger"
        : "bg-gradient-to-r from-accent to-[#ffca63]";
  return (
    <div
      className={cn(
        "h-2 overflow-hidden rounded-full bg-panel-strong",
        className,
      )}
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(value)}
    >
      <div
        className={cn(
          "progress-shimmer h-full rounded-full transition-[width] duration-300 ease-out",
          toneClass,
        )}
        style={{ width: `${Math.max(0, Math.min(100, value))}%` }}
      />
    </div>
  );
}
