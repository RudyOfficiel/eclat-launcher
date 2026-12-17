import { useEffect, useMemo, useState } from "react";
import {
  Award,
  Check,
  Lock,
  RefreshCw,
  Sparkles,
  Target,
  Trophy,
} from "lucide-react";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { localizeBadge } from "../../lib/badgeCatalog";
import { badgeIcon } from "../../lib/badgeIcons";
import { badgeTierLabel } from "../../lib/badgeTiers";
import { cn } from "../../lib/cn";
import {
  formatBadgeProgress,
  formatDate,
} from "../../lib/format";
import { useT } from "../../lib/i18n";
import { errorMessage, ipc } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useBadgesStore } from "../../stores/badges";
import type { BadgeState, BadgeSummary } from "../../types";

type BadgeFilter = "all" | "unlocked" | "locked";

function BadgeCard({ badge }: { badge: BadgeState }) {
  const t = useT();
  const shown = localizeBadge(badge);
  const Icon = badgeIcon(shown.icon);
  const tierClass = `badge-tier-${shown.tier}`;
  const tierLabel = badgeTierLabel(shown.tier);
  const percent = Math.max(
    0,
    Math.min(100, shown.unlocked ? 100 : shown.progressPercent),
  );

  return (
    <Card
      className={cn(
        "badge-card card-hover relative overflow-hidden p-4",
        shown.unlocked
          ? "border-accent/25 bg-panel/85"
          : "bg-panel/45",
      )}
    >
      {shown.unlocked && (
        <span
          aria-hidden
          className="pointer-events-none absolute -right-10 -top-10 h-28 w-28 rounded-full bg-accent/15 blur-2xl"
        />
      )}
      <div className="relative flex items-start gap-3">
        <div
          className={cn(
            "badge-tier-icon grid h-12 w-12 shrink-0 place-items-center rounded-2xl border",
            tierClass,
            !shown.unlocked && "opacity-55 saturate-50",
          )}
        >
          <Icon className="h-6 w-6" />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-start justify-between gap-2">
            <h3
              className={cn(
                "font-display text-sm font-semibold",
                shown.unlocked ? "text-text" : "text-muted",
              )}
            >
              {shown.title}
            </h3>
            <span
              className={cn(
                "badge-tier-pill inline-flex shrink-0 items-center gap-1 rounded-full border px-2 py-0.5 text-[9.5px] font-semibold uppercase tracking-wider",
                tierClass,
                !shown.unlocked && "opacity-70",
              )}
            >
              {tierLabel}
            </span>
          </div>
          <p className="mt-1 text-[11.5px] leading-relaxed text-subtle">
            {shown.description}
          </p>
        </div>
      </div>

      <div className="relative mt-4">
        <div className="flex items-center justify-between gap-2 text-[10.5px]">
          <span
            className={cn(
              "flex min-w-0 items-center gap-1 truncate font-medium",
              shown.unlocked ? "text-success" : "text-muted",
            )}
          >
            {shown.unlocked ? (
              <>
                <Check className="h-3 w-3 shrink-0" />
                {t("Débloqué")}
              </>
            ) : (
              <>
                <Lock className="h-3 w-3 shrink-0" />
                {formatBadgeProgress(shown)}
              </>
            )}
          </span>
          <span className="shrink-0 text-subtle">
            {shown.unlocked
              ? formatDate(shown.unlockedAt, { dateStyle: "short" })
              : `${Math.round(shown.progressPercent)} %`}
          </span>
        </div>
        <div className="mt-1.5 h-1.5 overflow-hidden rounded-full bg-panel-strong">
          <div
            className={cn(
              "h-full rounded-full transition-[width] duration-700",
              shown.unlocked
                ? "bg-gradient-to-r from-accent to-[#ffca63]"
                : "bg-accent/55",
            )}
            style={{ width: `${percent}%` }}
          />
        </div>
      </div>
    </Card>
  );
}

function BadgesSkeleton() {
  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
      {Array.from({ length: 6 }, (_, index) => (
        <Card key={index} className="animate-pulse p-4">
          <div className="flex gap-3">
            <div className="h-12 w-12 rounded-2xl bg-panel-strong" />
            <div className="flex-1 space-y-2">
              <div className="h-3.5 w-32 rounded bg-panel-strong" />
              <div className="h-3 w-full rounded bg-panel-strong" />
            </div>
          </div>
          <div className="mt-5 h-1.5 w-full rounded-full bg-panel-strong" />
        </Card>
      ))}
    </div>
  );
}

export function BadgesPage() {
  const t = useT();
  const profile = useAppStore((state) => state.activeProfile);
  const settings = useAppStore((state) => state.settings);
  const updateSettings = useAppStore((state) => state.updateSettings);
  const revision = useBadgesStore((state) => state.revision);
  const [summary, setSummary] = useState<BadgeSummary | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState<BadgeFilter>("all");
  const [reloadKey, setReloadKey] = useState(0);

  useEffect(() => {
    let cancelled = false;
    if (!profile || !settings.badgesEnabled) {
      setSummary(null);
      setLoading(false);
      return;
    }
    setLoading(true);
    setError(null);
    void ipc
      .getBadges(profile.id)
      .then((next) => {
        if (cancelled) return;
        setSummary(next);
        // L'événement badge://unlocked peut arriver avant ou après cette
        // réponse : le store ignore les doublons par identifiant.
        if (next.newlyUnlocked.length > 0) {
          useBadgesStore.getState().enqueue(next.newlyUnlocked);
        }
      })
      .catch((reason) => {
        if (!cancelled) setError(errorMessage(reason));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [profile, settings.badgesEnabled, revision, reloadKey]);

  const nextBadge = useMemo(() => {
    if (!summary) return null;
    return (
      summary.badges
        .filter((badge) => !badge.unlocked)
        .sort((left, right) => right.progressPercent - left.progressPercent)[0] ??
      null
    );
  }, [summary]);

  const filteredBadges = useMemo(() => {
    if (!summary) return [];
    if (filter === "unlocked") {
      return summary.badges.filter((badge) => badge.unlocked);
    }
    if (filter === "locked") {
      return summary.badges.filter((badge) => !badge.unlocked);
    }
    return summary.badges;
  }, [summary, filter]);

  const unlockedCount = summary?.unlockedCount ?? 0;
  const totalCount = summary?.totalCount ?? 20;
  const lockedCount = Math.max(0, totalCount - unlockedCount);
  const overallPercent =
    totalCount > 0 ? Math.round((unlockedCount / totalCount) * 100) : 0;

  const filters: Array<{ key: BadgeFilter; label: string; count: number }> = [
    { key: "all", label: t("Tous"), count: totalCount },
    { key: "unlocked", label: t("Débloqués"), count: unlockedCount },
    { key: "locked", label: t("À débloquer"), count: lockedCount },
  ];

  const shownNext = nextBadge ? localizeBadge(nextBadge) : null;

  return (
    <div className="space-y-6">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-[0.2em] text-accent">
            <Sparkles className="h-3.5 w-3.5" />
            {t("Récompenses optionnelles")}
          </p>
          <h1 className="mt-1.5 font-display text-2xl font-semibold">{t("Badges")}</h1>
          <p className="mt-1 text-sm text-muted">
            {t("{count} défis locaux à débloquer en jouant. Aucune donnée ne quitte ton PC.", {
              count: totalCount,
            })}
          </p>
        </div>
        {settings.badgesEnabled && (
          <Button
            variant="secondary"
            size="sm"
            onClick={() => setReloadKey((value) => value + 1)}
            disabled={loading || !profile}
          >
            <RefreshCw
              className={cn("h-3.5 w-3.5", loading && "animate-spin")}
            />
            {t("Actualiser")}
          </Button>
        )}
      </header>

      {!settings.badgesEnabled ? (
        <Card className="p-6">
          <div className="flex flex-col items-start gap-4 sm:flex-row sm:items-center">
            <div className="grid h-12 w-12 shrink-0 place-items-center rounded-2xl border border-line bg-panel-strong text-muted">
              <Award className="h-5 w-5" />
            </div>
            <div className="min-w-0 flex-1">
              <h2 className="font-display text-base font-semibold">
                {t("Les badges sont désactivés")}
              </h2>
              <p className="mt-1 text-[12.5px] leading-relaxed text-muted">
                {t("L'onglet Badges est masqué et aucun son ni animation de déblocage n'est déclenché. Tes statistiques restent enregistrées localement.")}
              </p>
            </div>
            <Button
              variant="primary"
              size="sm"
              onClick={() => void updateSettings({ badgesEnabled: true })}
            >
              {t("Activer les badges")}
            </Button>
          </div>
        </Card>
      ) : !profile ? (
        <Card className="p-8 text-center">
          <p className="text-sm text-muted">
            {t("Aucune version sélectionnée. Choisis une version dans l'onglet Versions pour débloquer des badges.")}
          </p>
        </Card>
      ) : loading && !summary ? (
        <BadgesSkeleton />
      ) : error && !summary ? (
        <Card className="border-danger/25 bg-danger/5 p-5">
          <p className="text-sm text-danger">{t(error)}</p>
          <Button
            className="mt-4"
            variant="secondary"
            size="sm"
            onClick={() => setReloadKey((value) => value + 1)}
          >
            {t("Réessayer")}
          </Button>
        </Card>
      ) : summary ? (
        <>
          <Card className="relative overflow-hidden p-5">
            <div
              aria-hidden
              className="pointer-events-none absolute -left-16 -top-20 h-52 w-52 rounded-full bg-accent/10 blur-3xl"
            />
            <div className="relative flex flex-col gap-5 lg:flex-row lg:items-center">
              <div className="flex items-center gap-4">
                <div className="relative grid h-16 w-16 shrink-0 place-items-center rounded-2xl border border-accent/25 bg-accent-soft text-accent">
                  <Trophy className="h-7 w-7" />
                  <span className="absolute -bottom-1.5 -right-1.5 rounded-full border border-line bg-panel px-1.5 py-0.5 text-[9.5px] font-semibold text-muted">
                    {unlockedCount}/{totalCount}
                  </span>
                </div>
                <div>
                  <p className="font-display text-lg font-semibold">
                    {unlockedCount > 1
                      ? t("{count} badges débloqués", { count: unlockedCount })
                      : t("{count} badge débloqué", { count: unlockedCount })}
                  </p>
                  <p className="mt-0.5 text-[12px] text-muted">
                    {unlockedCount === totalCount
                      ? t("Tous les badges sont débloqués. Bravo !")
                      : lockedCount > 1
                        ? t("Encore {count} badges à découvrir.", { count: lockedCount })
                        : t("Encore {count} badge à découvrir.", { count: lockedCount })}
                  </p>
                </div>
              </div>

              <div className="min-w-0 flex-1">
                <div className="flex items-center justify-between text-[10.5px] text-subtle">
                  <span>{t("Progression globale")}</span>
                  <span className="font-semibold text-muted">
                    {overallPercent} %
                  </span>
                </div>
                <div className="mt-1.5 h-2 overflow-hidden rounded-full bg-panel-strong">
                  <div
                    className="h-full rounded-full bg-gradient-to-r from-accent to-[#ffca63] transition-[width] duration-700"
                    style={{ width: `${overallPercent}%` }}
                  />
                </div>
              </div>

              {shownNext ? (
                <div className="flex min-w-0 items-center gap-3 rounded-xl border border-line bg-bg/35 px-3.5 py-3 lg:max-w-xs">
                  <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl border border-line bg-panel-strong text-accent">
                    <Target className="h-4 w-4" />
                  </div>
                  <div className="min-w-0">
                    <p className="text-[10px] font-semibold uppercase tracking-[0.14em] text-subtle">
                      {t("Prochain objectif")}
                    </p>
                    <p className="truncate text-[12.5px] font-medium text-text">
                      {shownNext.title}
                    </p>
                    <p className="mt-0.5 truncate text-[10.5px] text-subtle">
                      {formatBadgeProgress(shownNext)}
                    </p>
                  </div>
                </div>
              ) : (
                <div className="flex items-center gap-2 rounded-xl border border-success/20 bg-success/10 px-3.5 py-3 text-[12px] font-medium text-success">
                  <Check className="h-4 w-4" />
                  {t("Collection complète")}
                </div>
              )}
            </div>
          </Card>

          <div className="flex flex-wrap items-center gap-2">
            {filters.map((item) => (
              <button
                key={item.key}
                type="button"
                aria-pressed={filter === item.key}
                onClick={() => setFilter(item.key)}
                className={cn(
                  "inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-[11.5px] font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
                  filter === item.key
                    ? "border-accent/35 bg-accent-soft text-accent"
                    : "border-line bg-panel/50 text-muted hover:border-line-strong hover:text-text",
                )}
              >
                {item.label}
                <span
                  className={cn(
                    "rounded-full px-1.5 py-0.5 text-[9.5px] tabular-nums",
                    filter === item.key
                      ? "bg-accent/15 text-accent"
                      : "bg-panel-strong text-subtle",
                  )}
                >
                  {item.count}
                </span>
              </button>
            ))}
          </div>

          {filteredBadges.length === 0 ? (
            <Card className="flex flex-col items-center justify-center p-10 text-center">
              <Award className="h-7 w-7 text-subtle" />
              <p className="mt-3 text-sm font-medium">
                {t("Aucun badge dans ce filtre")}
              </p>
              <p className="mt-1 text-xs text-subtle">
                {t("Change de filtre ou lance une partie pour progresser.")}
              </p>
            </Card>
          ) : (
            <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
              {filteredBadges.map((badge) => (
                <BadgeCard key={badge.id} badge={badge} />
              ))}
            </div>
          )}
        </>
      ) : null}
    </div>
  );
}
