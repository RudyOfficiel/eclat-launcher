import { useEffect, useMemo, useRef } from "react";
import { ArrowRight, Sparkles, Trophy, X } from "lucide-react";
import { localizeBadge } from "../../lib/badgeCatalog";
import { badgeIcon } from "../../lib/badgeIcons";
import { badgeTierLabel } from "../../lib/badgeTiers";
import { cn } from "../../lib/cn";
import { useT } from "../../lib/i18n";
import { useAppStore } from "../../stores/app";
import { useBadgesStore } from "../../stores/badges";

const confettiColors = [
  "#f5a524",
  "#ffca63",
  "#a78bfa",
  "#38bdf8",
  "#34d399",
  "#fb7185",
  "#fde68a",
];

export function BadgeCelebration() {
  const t = useT();
  const current = useBadgesStore((state) => state.current);
  const queue = useBadgesStore((state) => state.queue);
  const dismiss = useBadgesStore((state) => state.dismiss);
  const badgesEnabled = useAppStore((state) => state.settings.badgesEnabled);
  const buttonRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!current || !badgesEnabled) return;
    const timer = window.setTimeout(() => dismiss(), 7000);
    return () => window.clearTimeout(timer);
  }, [current, badgesEnabled, dismiss]);

  useEffect(() => {
    if (!current || !badgesEnabled) return;
    buttonRef.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") dismiss();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [current, badgesEnabled, dismiss]);

  const pieces = useMemo(
    () =>
      Array.from({ length: 36 }, (_, index) => ({
        left: `${(index * 37 + 11) % 100}%`,
        delay: `${((index * 13) % 20) / 10}s`,
        duration: `${2.8 + ((index * 7) % 18) / 10}s`,
        drift: `${((index * 29) % 160) - 80}px`,
        spin: `${360 + ((index * 53) % 540)}deg`,
        color: confettiColors[index % confettiColors.length],
        size: 6 + (index % 4) * 2,
        round: index % 3 === 0,
      })),
    [],
  );

  if (!current || !badgesEnabled) return null;
  const shown = localizeBadge(current);
  const Icon = badgeIcon(shown.icon);
  const tierClass = `badge-tier-${shown.tier}`;
  const tierLabel = badgeTierLabel(shown.tier);

  return (
    <div
      className="fixed inset-0 z-[200] flex items-center justify-center p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="badge-celebration-title"
    >
      <div
        aria-hidden
        className="animate-eclat-overlay absolute inset-0 bg-black/65 backdrop-blur-md"
        onClick={dismiss}
      />
      <div
        aria-hidden
        className="pointer-events-none absolute inset-0 overflow-hidden"
      >
        {pieces.map((piece, index) => (
          <span
            key={index}
            className="badge-confetti absolute top-0 block"
            style={{
              left: piece.left,
              width: piece.size,
              height: piece.round ? piece.size : piece.size * 1.8,
              backgroundColor: piece.color,
              borderRadius: piece.round ? "9999px" : "2px",
              ["--delay" as string]: piece.delay,
              ["--duration" as string]: piece.duration,
              ["--drift" as string]: piece.drift,
              ["--spin" as string]: piece.spin,
            }}
          />
        ))}
      </div>

      <div className="badge-rise badge-glow relative w-full max-w-md overflow-hidden rounded-[28px] border border-accent/30 bg-panel/95 p-7 text-center shadow-2xl backdrop-blur-2xl">
        <div
          aria-hidden
          className="pointer-events-none absolute -top-24 left-1/2 h-56 w-56 -translate-x-1/2 rounded-full bg-accent/25 blur-3xl"
        />
        <button
          type="button"
          aria-label={t("Fermer")}
          onClick={dismiss}
          className="absolute right-4 top-4 grid h-8 w-8 place-items-center rounded-lg text-subtle transition hover:bg-white/5 hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
        >
          <X className="h-4 w-4" />
        </button>

        <div className="relative mx-auto grid h-24 w-24 place-items-center">
          <span
            aria-hidden
            className="badge-halo absolute inset-0 rounded-[28px] opacity-80 blur-[2px]"
          />
          <span className="absolute inset-[3px] rounded-[25px] bg-panel" />
          <span
            className={cn(
              "badge-pop badge-tier-icon relative grid h-[72px] w-[72px] place-items-center rounded-[22px] border shadow-xl",
              tierClass,
            )}
          >
            <Icon className="h-9 w-9" />
          </span>
        </div>

        <p className="mt-5 flex items-center justify-center gap-1.5 text-[11px] font-semibold uppercase tracking-[0.24em] text-accent">
          <Sparkles className="h-3.5 w-3.5" />
          {t("Nouveau badge débloqué")}
        </p>
        <h2
          id="badge-celebration-title"
          className="mt-2 font-display text-2xl font-bold text-text"
        >
          {shown.title}
        </h2>
        <p className="mt-2 text-sm leading-relaxed text-muted">
          {shown.description}
        </p>

        <div className="mt-4 flex flex-wrap items-center justify-center gap-2">
          <span
            className={cn(
              "badge-tier-pill inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-[10.5px] font-semibold uppercase tracking-wider",
              tierClass,
            )}
          >
            <Trophy className="h-3 w-3" />
            {tierLabel}
          </span>
          {queue.length > 0 && (
            <span className="text-[11px] text-subtle">
              {queue.length > 1
                ? t("+{count} autres badges à découvrir", { count: queue.length })
                : t("+{count} autre badge à découvrir", { count: queue.length })}
            </span>
          )}
        </div>

        <button
          ref={buttonRef}
          type="button"
          onClick={dismiss}
          className="mt-6 inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-gradient-to-b from-[#ffca63] to-[#f5a524] text-sm font-semibold text-accent-contrast shadow-[0_14px_40px_-16px_rgba(245,165,36,0.75)] transition hover:brightness-105 active:scale-[0.98] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-panel"
        >
          {queue.length > 0 ? t("Badge suivant") : t("Continuer")}
          <ArrowRight className="h-4 w-4" />
        </button>
      </div>
    </div>
  );
}
