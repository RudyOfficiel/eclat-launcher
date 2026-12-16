import { useEffect, useState } from "react";
import type { LucideIcon } from "lucide-react";
import {
  BarChart3,
  CalendarDays,
  Clock3,
  Flame,
  Gamepad2,
  Hourglass,
  Layers3,
  Puzzle,
  RefreshCw,
  Rocket,
  Trophy,
} from "lucide-react";
import { useNavigate } from "react-router-dom";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { cn } from "../../lib/cn";
import {
  formatDate,
  formatDuration,
  formatLongDay,
  formatShortDay,
} from "../../lib/format";
import { errorMessage, ipc } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useJobsStore } from "../../stores/jobs";
import type { LoaderKind, PlayerStats } from "../../types";
import { loaderLabels } from "../../types";

function StatCard({
  icon: Icon,
  label,
  value,
  hint,
  accent = false,
}: {
  icon: LucideIcon;
  label: string;
  value: string;
  hint: string;
  accent?: boolean;
}) {
  return (
    <Card className="card-hover p-4 sm:p-5">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <p className="text-[10.5px] font-semibold uppercase tracking-[0.16em] text-subtle">
            {label}
          </p>
          <p
            className="mt-2 truncate font-display text-2xl font-semibold text-text"
            title={value}
          >
            {value}
          </p>
          <p className="mt-1 truncate text-[11.5px] text-muted" title={hint}>
            {hint}
          </p>
        </div>
        <div
          className={cn(
            "grid h-10 w-10 shrink-0 place-items-center rounded-xl border",
            accent
              ? "border-accent/25 bg-accent-soft text-accent"
              : "border-line bg-panel-strong text-muted",
          )}
        >
          <Icon className="h-[18px] w-[18px]" />
        </div>
      </div>
    </Card>
  );
}

function StatsSkeleton() {
  return (
    <div className="space-y-5" aria-label="Chargement des statistiques">
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        {Array.from({ length: 8 }, (_, index) => (
          <Card key={index} className="animate-pulse p-5">
            <div className="h-3 w-24 rounded bg-panel-strong" />
            <div className="mt-4 h-7 w-28 rounded bg-panel-strong" />
            <div className="mt-2 h-3 w-32 rounded bg-panel-strong" />
          </Card>
        ))}
      </div>
      <div className="grid gap-5 xl:grid-cols-[1.35fr_1fr]">
        <Card className="h-72 animate-pulse" />
        <Card className="h-72 animate-pulse" />
      </div>
    </div>
  );
}

export function StatsPage() {
  const profile = useAppStore((state) => state.activeProfile);
  const settings = useAppStore((state) => state.settings);
  const playerName = profile?.playerName ?? settings.localUsername;
  const finishedCount = useJobsStore((state) => state.finished.length);
  const navigate = useNavigate();
  const [stats, setStats] = useState<PlayerStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reloadKey, setReloadKey] = useState(0);

  useEffect(() => {
    let cancelled = false;
    if (!profile) {
      setStats(null);
      setLoading(false);
      return;
    }
    setLoading(true);
    setError(null);
    void ipc
      .getPlayerStats(profile.id)
      .then((next) => {
        if (!cancelled) setStats(next);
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
  }, [profile, finishedCount, reloadKey]);

  const maxSeconds = stats
    ? Math.max(1, ...stats.daily.map((day) => day.seconds))
    : 1;
  const periodTotal = stats
    ? stats.daily.reduce((sum, day) => sum + day.seconds, 0)
    : 0;
  const favoriteLoaderLabel = stats?.favoriteLoader
    ? (loaderLabels[stats.favoriteLoader as LoaderKind] ?? stats.favoriteLoader)
    : null;

  return (
    <div className="space-y-6">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-[0.2em] text-accent">
            <BarChart3 className="h-3.5 w-3.5" />
            Progression locale
          </p>
          <h1 className="mt-1.5 font-display text-2xl font-semibold">
            Statistiques
          </h1>
          <p className="mt-1 text-sm text-muted">
            Les parties de{" "}
            <span className="font-medium text-text">{playerName}</span>,
            enregistrées uniquement sur ce PC.
          </p>
        </div>
        <Button
          variant="secondary"
          size="sm"
          onClick={() => setReloadKey((value) => value + 1)}
          disabled={loading || !profile}
        >
          <RefreshCw className={cn("h-3.5 w-3.5", loading && "animate-spin")} />
          Actualiser
        </Button>
      </header>

      {!profile ? (
        <Card className="p-8 text-center">
          <p className="text-sm text-muted">
            Aucune version sélectionnée. Choisis une version dans l'onglet
            Versions pour suivre tes statistiques.
          </p>
        </Card>
      ) : loading && !stats ? (
        <StatsSkeleton />
      ) : error && !stats ? (
        <Card className="border-danger/25 bg-danger/5 p-5">
          <p className="text-sm text-danger">{error}</p>
          <Button
            className="mt-4"
            variant="secondary"
            size="sm"
            onClick={() => setReloadKey((value) => value + 1)}
          >
            Réessayer
          </Button>
        </Card>
      ) : stats ? (
        <>
          {stats.totalSessions === 0 && (
            <Card className="relative overflow-hidden border-accent/20 p-6">
              <div
                aria-hidden
                className="pointer-events-none absolute -right-16 -top-16 h-48 w-48 rounded-full bg-accent/10 blur-3xl"
              />
              <div className="relative flex flex-col items-start gap-4 sm:flex-row sm:items-center">
                <div className="grid h-12 w-12 shrink-0 place-items-center rounded-2xl border border-accent/25 bg-accent-soft text-accent">
                  <Rocket className="h-5 w-5" />
                </div>
                <div className="min-w-0 flex-1">
                  <h2 className="font-display text-base font-semibold">
                    Aucune partie enregistrée pour l'instant
                  </h2>
                  <p className="mt-1 text-[12.5px] leading-relaxed text-muted">
                    Lance Minecraft depuis l'accueil : chaque partie terminée
                    est comptée ici avec sa durée réelle. Rien n'est envoyé sur
                    Internet.
                  </p>
                </div>
                <Button
                  variant="primary"
                  size="sm"
                  onClick={() => navigate("/")}
                >
                  Aller à l'accueil
                </Button>
              </div>
            </Card>
          )}

          <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
            <StatCard
              icon={Clock3}
              label="Temps de jeu total"
              value={formatDuration(stats.totalSeconds)}
              hint={`${stats.totalSessions} partie${stats.totalSessions > 1 ? "s" : ""} terminée${stats.totalSessions > 1 ? "s" : ""}`}
              accent
            />
            <StatCard
              icon={Gamepad2}
              label="Parties terminées"
              value={String(stats.totalSessions)}
              hint={`Moyenne : ${formatDuration(stats.averageSessionSeconds)}`}
            />
            <StatCard
              icon={Hourglass}
              label="Plus longue session"
              value={formatDuration(stats.longestSessionSeconds)}
              hint="Record personnel"
            />
            <StatCard
              icon={Flame}
              label="Série actuelle"
              value={`${stats.currentStreakDays} j`}
              hint={`Record : ${stats.bestStreakDays} jour${stats.bestStreakDays > 1 ? "s" : ""}`}
              accent={stats.currentStreakDays > 0}
            />
            <StatCard
              icon={CalendarDays}
              label="Jours joués"
              value={String(stats.daysPlayed)}
              hint={
                stats.firstPlayedAt
                  ? `Depuis le ${formatDate(stats.firstPlayedAt, { dateStyle: "short" })}`
                  : "Pas encore de partie"
              }
            />
            <StatCard
              icon={Trophy}
              label="Meilleur jour"
              value={formatDuration(stats.bestDaySeconds)}
              hint={
                stats.bestDayDate
                  ? formatLongDay(stats.bestDayDate)
                  : "Aucun record"
              }
            />
            <StatCard
              icon={Layers3}
              label="Version favorite"
              value={stats.favoriteVersion ?? "—"}
              hint={
                favoriteLoaderLabel
                  ? `Chargeur : ${favoriteLoaderLabel}`
                  : "Aucune partie"
              }
            />
            <StatCard
              icon={Puzzle}
              label="Mods installés"
              value={String(stats.modsInstalled)}
              hint={`${stats.worldsCount} monde${stats.worldsCount > 1 ? "s" : ""} détecté${stats.worldsCount > 1 ? "s" : ""}`}
            />
          </div>

          <div className="grid gap-5 xl:grid-cols-[1.35fr_1fr]">
            <Card className="p-5">
              <div className="flex flex-wrap items-start justify-between gap-2">
                <div>
                  <h2 className="font-display text-base font-semibold">
                    14 derniers jours
                  </h2>
                  <p className="mt-0.5 text-[11.5px] text-subtle">
                    Temps de jeu par jour, heure locale.
                  </p>
                </div>
                <span className="rounded-full border border-line bg-bg/35 px-2.5 py-1 text-[10.5px] font-medium text-muted">
                  {formatDuration(periodTotal)} sur la période
                </span>
              </div>

              <div className="mt-6 flex h-44 items-end gap-1.5 sm:gap-2">
                {stats.daily.map((day, index) => {
                  const height =
                    day.seconds > 0
                      ? Math.max(6, Math.round((day.seconds / maxSeconds) * 100))
                      : 0;
                  const isToday = index === stats.daily.length - 1;
                  return (
                    <div
                      key={day.date}
                      className="group flex h-full min-w-0 flex-1 flex-col items-center justify-end gap-2"
                      title={`${formatLongDay(day.date)} : ${formatDuration(day.seconds)}`}
                    >
                      <div className="flex w-full flex-1 items-end">
                        <div
                          className={cn(
                            "w-full rounded-t-md transition-[height,filter] duration-500 group-hover:brightness-110",
                            day.seconds > 0
                              ? "bg-gradient-to-t from-accent/40 to-accent"
                              : "bg-panel-strong",
                            isToday && "ring-1 ring-accent/40",
                          )}
                          style={{
                            height: day.seconds > 0 ? `${height}%` : "3px",
                          }}
                        />
                      </div>
                      <span
                        className={cn(
                          "text-[10px] tabular-nums",
                          isToday ? "font-semibold text-accent" : "text-subtle",
                        )}
                      >
                        {formatShortDay(day.date)}
                      </span>
                    </div>
                  );
                })}
              </div>
            </Card>

            <Card className="p-5">
              <div className="flex items-start justify-between gap-2">
                <div>
                  <h2 className="font-display text-base font-semibold">
                    Parties récentes
                  </h2>
                  <p className="mt-0.5 text-[11.5px] text-subtle">
                    Les 10 dernières sessions terminées.
                  </p>
                </div>
              </div>
              {stats.recentSessions.length === 0 ? (
                <div className="mt-5 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
                  <Gamepad2 className="h-6 w-6 text-subtle" />
                  <p className="mt-3 text-sm font-medium">
                    Aucune partie terminée
                  </p>
                  <p className="mt-1 text-xs leading-relaxed text-subtle">
                    Les sessions apparaissent ici dès que Minecraft se ferme.
                  </p>
                </div>
              ) : (
                <ul className="mt-4 space-y-2">
                  {stats.recentSessions.map((session) => (
                    <li
                      key={session.id}
                      className="flex items-center gap-3 rounded-xl border border-line bg-bg/35 px-3 py-2.5"
                    >
                      <span
                        className={cn(
                          "h-2 w-2 shrink-0 rounded-full",
                          session.ok ? "bg-success" : "bg-danger",
                        )}
                        title={
                          session.ok
                            ? "Fermeture normale"
                            : "Fermeture avec erreur ou annulation"
                        }
                      />
                      <div className="min-w-0 flex-1">
                        <p className="truncate text-[12px] font-medium text-text">
                          {session.versionId}{" "}
                          <span className="font-normal text-subtle">
                            ·{" "}
                            {loaderLabels[session.loader as LoaderKind] ??
                              session.loader}
                          </span>
                        </p>
                        <p className="mt-0.5 text-[10.5px] text-subtle">
                          {formatDate(session.startedAt, {
                            dateStyle: "short",
                            timeStyle: "short",
                          })}
                        </p>
                      </div>
                      <span className="shrink-0 font-display text-sm font-semibold text-text">
                        {formatDuration(session.durationSeconds)}
                      </span>
                    </li>
                  ))}
                </ul>
              )}
            </Card>
          </div>
        </>
      ) : null}
    </div>
  );
}
