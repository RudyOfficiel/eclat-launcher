import { useEffect, useMemo, useState } from "react";
import {
  Award,
  CalendarDays,
  Check,
  Clock3,
  Hourglass,
  Lock,
  Package,
  RefreshCw,
  Sparkles,
  Target,
  Trophy,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { localizeBadge } from "../../lib/badgeCatalog";
import { badgeIcon } from "../../lib/badgeIcons";
import {
  BADGE_TIER_ORDER,
  badgeTierLabel,
  badgeTierRank,
} from "../../lib/badgeTiers";
import { cn } from "../../lib/cn";
import { formatBadgeProgress, formatDate } from "../../lib/format";
import { useT } from "../../lib/i18n";
import { errorMessage, ipc } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useBadgesStore } from "../../stores/badges";
import type { BadgeState, BadgeSummary } from "../../types";

type BadgeFilter = "all" | "unlocked" | "locked";

const CATEGORY_ORDER = [
  "playtime",
  "regularity",
  "endurance",
  "collection",
  "special",
] as const;

interface CategoryMeta {
  label: string;
  description: string;
  icon: LucideIcon;
}

const CATEGORY_META: Record<string, CategoryMeta> = {
  playtime: {
    label: "Temps de jeu",
    description: "Heures cumulées et records sur une journée.",
    icon: Clock3,
  },
  regularity: {
    label: "Régularité",
    description: "Séries de jours et jours joués au fil du temps.",
    icon: CalendarDays,
  },
  endurance: {
    label: "Endurance",
    description: "Durée d'une partie et durée moyenne.",
    icon: Hourglass,
  },
  collection: {
    label: "Collection",
    description: "Mods, versions, mondes et moteurs découverts.",
    icon: Package,
  },
  special: {
    label: "Spéciaux",
    description: "Défis surprises liés à l'heure et au calendrier.",
    icon: Sparkles,
  },
};

function ProgressRing({ percent, label }: { percent: number; label: string }) {
  const radius = 44;
  const circumference = 2 * Math.PI * radius;
  const clamped = Math.max(0, Math.min(100, percent));
  const offset = circumference * (1 - clamped / 100);
  return (
    <div
      className="relative grid h-24 w-24 shrink-0 place-items-center"
      role="img"
      aria-label={label}
    >
      <svg viewBox="0 0 104 104" className="h-24 w-24 -rotate-90" aria-hidden="true">
        <defs>
          <linearGradient id="badge-ring-gradient" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0%" stopColor="var(--accent)" />
            <stop offset="100%" stopColor="#ffca63" />
          </linearGradient>
        </defs>
        <circle
          cx="52"
          cy="52"
          r={radius}
          fill="none"
          stroke="var(--panel-strong)"
          strokeWidth="9"
        />
        <circle
          cx="52"
          cy="52"
          r={radius}
          fill="none"
          stroke="url(#badge-ring-gradient)"
          strokeWidth="9"
          strokeLinecap="round"
          strokeDasharray={circumference}
          strokeDashoffset={offset}
          className="transition-[stroke-dashoffset] duration-700"
        />
      </svg>
      <div className="absolute inset-0 flex flex-col items-center justify-center">
        <Trophy className="h-4 w-4 text-accent" />
        <span className="mt-0.5 text-[13px] font-semibold tabular-nums">
          {clamped} %
        </span>
      </div>
    </div>
  );
}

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
        shown.unlocked ? "border-accent/25 bg-panel/85" : "bg-panel/45",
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
                "min-w-0 font-display text-sm font-semibold",
                shown.unlocked ? "text-text" : "text-muted",
              )}
            >
              {shown.title}
            </h3>
            <span
              className={cn(
                "badge-tier-pill inline-flex shrink-0 items-center rounded-full border px-2 py-0.5 text-[9.5px] font-semibold uppercase tracking-wider",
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
    <div className="space-y-4">
      <Card className="animate-pulse p-5">
        <div className="flex items-center gap-4">
          <div className="h-24 w-24 rounded-full bg-panel-strong" />
          <div className="flex-1 space-y-2">
            <div className="h-4 w-40 rounded bg-panel-strong" />
            <div className="h-3 w-56 rounded bg-panel-strong" />
            <div className="h-2 w-full rounded-full bg-panel-strong" />
          </div>
        </div>
        <div className="mt-5 grid grid-cols-2 gap-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-7">
          {Array.from({ length: 7 }, (_, index) => (
            <div key={index} className="h-16 rounded-2xl bg-panel-strong" />
          ))}
        </div>
      </Card>
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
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
  const [categoryFilter, setCategoryFilter] = useState<string>("all");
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
  const totalCount = summary?.totalCount ?? 70;
  const lockedCount = Math.max(0, totalCount - unlockedCount);
  const overallPercent =
    totalCount > 0 ? Math.round((unlockedCount / totalCount) * 100) : 0;

  const filters: Array<{ key: BadgeFilter; label: string; count: number }> = [
    { key: "all", label: t("Tous"), count: totalCount },
    { key: "unlocked", label: t("Débloqués"), count: unlockedCount },
    { key: "locked", label: t("À débloquer"), count: lockedCount },
  ];

  const categoryFilters = useMemo(() => {
    if (!summary) return [];
    return CATEGORY_ORDER.map((category) => ({
      key: category,
      label: CATEGORY_META[category].label,
      count: summary.badges.filter((badge) => badge.category === category)
        .length,
    })).filter((item) => item.count > 0);
  }, [summary]);

  const tierStats = useMemo(() => {
    if (!summary) return [];
    return BADGE_TIER_ORDER.map((tier) => {
      const list = summary.badges.filter((badge) => badge.tier === tier);
      return {
        tier,
        unlocked: list.filter((badge) => badge.unlocked).length,
        total: list.length,
      };
    }).filter((item) => item.total > 0);
  }, [summary]);

  const sections = useMemo(() => {
    if (!summary) return [];
    return CATEGORY_ORDER.filter(
      (category) =>
        categoryFilter === "all" || categoryFilter === category,
    ).flatMap((category) => {
      const meta = CATEGORY_META[category];
      const all = summary.badges.filter(
        (badge) => badge.category === category,
      );
      const visible = filteredBadges.filter(
        (badge) => badge.category === category,
      );
      if (!meta || all.length === 0 || visible.length === 0) return [];
      const seriesMap = new Map<string, BadgeState[]>();
      for (const badge of visible) {
        const list = seriesMap.get(badge.series) ?? [];
        list.push(badge);
        seriesMap.set(badge.series, list);
      }
      const series = [...seriesMap.entries()].map(([name, badges]) => {
        const sorted = [...badges].sort(
          (left, right) =>
            badgeTierRank(left.tier) - badgeTierRank(right.tier) ||
            left.target - right.target,
        );
        return {
          name,
          badges: sorted,
          unlocked: sorted.filter((badge) => badge.unlocked).length,
        };
      });
      return [
        {
          category,
          meta,
          total: all.length,
          unlocked: all.filter((badge) => badge.unlocked).length,
          series,
        },
      ];
    });
  }, [summary, filteredBadges, categoryFilter]);

  const shownNext = nextBadge ? localizeBadge(nextBadge) : null;

  return (
    <div className="space-y-6">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-[0.2em] text-accent">
            <Sparkles className="h-3.5 w-3.5" />
            {t("Récompenses optionnelles")}
          </p>
          <h1 className="mt-1.5 font-display text-2xl font-semibold">
            {t("Badges")}
          </h1>
          <p className="mt-1 text-sm text-muted">
            {t(
              "{count} défis locaux à débloquer en jouant. Aucune donnée ne quitte ton PC.",
              { count: totalCount },
            )}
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
                {t(
                  "L'onglet Badges est masqué et aucun son ni animation de déblocage n'est déclenché. Tes statistiques restent enregistrées localement.",
                )}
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
            {t(
              "Aucune version sélectionnée. Choisis une version dans l'onglet Versions pour débloquer des badges.",
            )}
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
            <div className="relative flex flex-col gap-5 xl:flex-row xl:items-center">
              <div className="flex min-w-0 flex-1 items-center gap-4">
                <ProgressRing
                  percent={overallPercent}
                  label={t("Progression globale")}
                />
                <div className="min-w-0 flex-1">
                  <p className="font-display text-lg font-semibold">
                    {unlockedCount > 1
                      ? t("{count} badges débloqués", { count: unlockedCount })
                      : t("{count} badge débloqué", { count: unlockedCount })}
                  </p>
                  <p className="mt-0.5 text-[12px] text-muted">
                    {unlockedCount === totalCount
                      ? t("Tous les badges sont débloqués. Bravo !")
                      : lockedCount > 1
                        ? t("Encore {count} badges à découvrir.", {
                            count: lockedCount,
                          })
                        : t("Encore {count} badge à découvrir.", {
                            count: lockedCount,
                          })}
                  </p>
                  <div className="mt-3">
                    <div className="flex items-center justify-between text-[10.5px] text-subtle">
                      <span>{t("Progression globale")}</span>
                      <span className="font-semibold tabular-nums text-muted">
                        {unlockedCount} / {totalCount}
                      </span>
                    </div>
                    <div className="mt-1.5 h-2 overflow-hidden rounded-full bg-panel-strong">
                      <div
                        className="h-full rounded-full bg-gradient-to-r from-accent to-[#ffca63] transition-[width] duration-700"
                        style={{ width: `${overallPercent}%` }}
                      />
                    </div>
                  </div>
                </div>
              </div>

              {shownNext ? (
                <div className="flex min-w-0 items-center gap-3 rounded-xl border border-line bg-bg/35 px-3.5 py-3 xl:max-w-xs">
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

            <div className="relative mt-5 border-t border-line pt-4">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <p className="text-[10px] font-semibold uppercase tracking-[0.16em] text-subtle">
                  {t("Paliers")}
                </p>
                <p className="text-[10.5px] text-subtle">
                  {t("Débloqués par palier")}
                </p>
              </div>
              <div className="mt-3 grid grid-cols-2 gap-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-7">
                {tierStats.map((item) => {
                  const percent =
                    item.total > 0
                      ? Math.round((item.unlocked / item.total) * 100)
                      : 0;
                  return (
                    <div
                      key={item.tier}
                      className={cn(
                        "rounded-2xl border border-line bg-bg/35 p-3",
                        `badge-tier-${item.tier}`,
                      )}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="badge-tier-pill inline-flex items-center rounded-full border px-2 py-0.5 text-[9.5px] font-semibold uppercase tracking-wider">
                          {badgeTierLabel(item.tier)}
                        </span>
                        <span className="text-[10px] font-semibold tabular-nums text-muted">
                          {item.unlocked}/{item.total}
                        </span>
                      </div>
                      <div className="mt-2.5 h-1.5 overflow-hidden rounded-full bg-panel-strong">
                        <div
                          className="h-full rounded-full transition-[width] duration-700"
                          style={{
                            width: `${percent}%`,
                            background: "var(--tier-ink)",
                          }}
                        />
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>
          </Card>

          <div className="space-y-3">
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
            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                aria-pressed={categoryFilter === "all"}
                onClick={() => setCategoryFilter("all")}
                className={cn(
                  "inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-[11.5px] font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
                  categoryFilter === "all"
                    ? "border-accent/35 bg-accent-soft text-accent"
                    : "border-line bg-panel/50 text-muted hover:border-line-strong hover:text-text",
                )}
              >
                {t("Toutes les familles")}
                <span
                  className={cn(
                    "rounded-full px-1.5 py-0.5 text-[9.5px] tabular-nums",
                    categoryFilter === "all"
                      ? "bg-accent/15 text-accent"
                      : "bg-panel-strong text-subtle",
                  )}
                >
                  {totalCount}
                </span>
              </button>
              {categoryFilters.map((item) => (
                <button
                  key={item.key}
                  type="button"
                  aria-pressed={categoryFilter === item.key}
                  onClick={() => setCategoryFilter(item.key)}
                  className={cn(
                    "inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-[11.5px] font-medium transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
                    categoryFilter === item.key
                      ? "border-accent/35 bg-accent-soft text-accent"
                      : "border-line bg-panel/50 text-muted hover:border-line-strong hover:text-text",
                  )}
                >
                  {t(item.label)}
                  <span
                    className={cn(
                      "rounded-full px-1.5 py-0.5 text-[9.5px] tabular-nums",
                      categoryFilter === item.key
                        ? "bg-accent/15 text-accent"
                        : "bg-panel-strong text-subtle",
                    )}
                  >
                    {item.count}
                  </span>
                </button>
              ))}
            </div>
          </div>

          {sections.length === 0 ? (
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
            <div className="space-y-8">
              {sections.map((section) => {
                const CategoryIcon = section.meta.icon;
                const percent =
                  section.total > 0
                    ? Math.round((section.unlocked / section.total) * 100)
                    : 0;
                return (
                  <section key={section.category} className="space-y-4">
                    <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                      <div className="flex min-w-0 items-center gap-3">
                        <div className="grid h-10 w-10 shrink-0 place-items-center rounded-xl border border-accent/20 bg-accent-soft text-accent">
                          <CategoryIcon className="h-5 w-5" />
                        </div>
                        <div className="min-w-0">
                          <h2 className="font-display text-base font-semibold">
                            {t(section.meta.label)}
                          </h2>
                          <p className="text-[11.5px] leading-relaxed text-muted">
                            {t(section.meta.description)}
                          </p>
                        </div>
                      </div>
                      <div className="flex items-center gap-3 sm:w-52 sm:shrink-0">
                        <span className="shrink-0 text-[11px] font-medium tabular-nums text-muted">
                          {section.unlocked}/{section.total}
                        </span>
                        <div className="h-1.5 min-w-0 flex-1 overflow-hidden rounded-full bg-panel-strong">
                          <div
                            className="h-full rounded-full bg-accent/70 transition-[width] duration-700"
                            style={{ width: `${percent}%` }}
                          />
                        </div>
                      </div>
                    </div>

                    <div className="space-y-5">
                      {section.series.map((series) => (
                        <div key={series.name} className="space-y-2.5">
                          {section.series.length > 1 && (
                            <div className="flex items-center gap-2">
                              <h3 className="text-[10.5px] font-semibold uppercase tracking-[0.16em] text-subtle">
                                {t(series.name)}
                              </h3>
                              <span
                                aria-hidden="true"
                                className="h-px min-w-4 flex-1 bg-line"
                              />
                              <span className="text-[10px] tabular-nums text-subtle">
                                {series.unlocked}/{series.badges.length}
                              </span>
                            </div>
                          )}
                          <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
                            {series.badges.map((badge) => (
                              <BadgeCard key={badge.id} badge={badge} />
                            ))}
                          </div>
                        </div>
                      ))}
                    </div>
                  </section>
                );
              })}
            </div>
          )}
        </>
      ) : null}
    </div>
  );
}
