import { Fragment, useEffect, useRef, useState } from "react";
import type { CSSProperties, PointerEvent as ReactPointerEvent } from "react";
import type { LucideIcon } from "lucide-react";
import {
  BarChart3,
  Clock3,
  Flame,
  Gamepad2,
  Hourglass,
  Puzzle,
  RefreshCw,
  Rocket,
  Sparkles,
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
import { getLanguage, useT } from "../../lib/i18n";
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

interface StreakSpark {
  id: string;
  x: number;
  y: number;
  dx: number;
  dy: number;
  size: number;
  delay: number;
  duration: number;
  color: string;
}

interface StreakBurst {
  id: string;
  x: number;
  y: number;
  sparks: StreakSpark[];
}

const SPARK_COLORS = ["#ffe9b0", "#ffd166", "#ff9f1c", "#ff6b1a"];

const AMBIENT_EMBERS = [
  { left: "48%", delay: "0s", duration: "3.6s", drift: "-14px", size: 4 },
  { left: "61%", delay: "0.7s", duration: "4.2s", drift: "10px", size: 3 },
  { left: "70%", delay: "1.5s", duration: "3.4s", drift: "-6px", size: 5 },
  { left: "78%", delay: "0.3s", duration: "4.6s", drift: "14px", size: 3 },
  { left: "84%", delay: "1.1s", duration: "3.8s", drift: "-10px", size: 4 },
  { left: "90%", delay: "2s", duration: "4.3s", drift: "8px", size: 3 },
  { left: "55%", delay: "2.4s", duration: "3.2s", drift: "6px", size: 3 },
] as const;

function StreakCard({ current, best }: { current: number; best: number }) {
  const t = useT();
  const cardRef = useRef<HTMLDivElement>(null);
  const burstId = useRef(0);
  const timers = useRef<number[]>([]);
  const [bursts, setBursts] = useState<StreakBurst[]>([]);

  useEffect(() => {
    return () => {
      for (const timer of timers.current) window.clearTimeout(timer);
    };
  }, []);

  const active = current > 0;
  const record = Math.max(best, current);
  const atRecord = active && record > 0 && current >= record;
  const remaining = Math.max(0, record - current);
  const percent = record > 0 ? Math.min(100, Math.round((current / record) * 100)) : 0;
  const daysLabel = (value: number) =>
    getLanguage() === "en"
      ? value === 1
        ? t("jour")
        : t("jours")
      : value > 1
        ? t("jours")
        : t("jour");
  const message = active
    ? atRecord
      ? record > 1
        ? t("Tu es au niveau de ta série max. Continue demain pour battre le record.")
        : t("Première journée de feu. Reviens demain pour lancer la série.")
      : t("Encore {remaining} {unit} pour égaler ta série max.", {
          remaining,
          unit: daysLabel(remaining),
        })
    : record > 0
      ? t("La flamme est en veille. Joue aujourd'hui pour rallumer la série.")
      : t("Aucune série pour l'instant. Joue aujourd'hui pour allumer la flamme.");

  function handlePointerMove(event: ReactPointerEvent<HTMLDivElement>) {
    const node = cardRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) return;
    const ratioX = (event.clientX - rect.left) / rect.width;
    const ratioY = (event.clientY - rect.top) / rect.height;
    const shiftX = Math.max(-0.5, Math.min(0.5, ratioX - 0.5));
    const shiftY = Math.max(-0.5, Math.min(0.5, ratioY - 0.5));
    node.style.setProperty("--flame-x", shiftX.toFixed(3));
    node.style.setProperty("--flame-y", shiftY.toFixed(3));
    node.style.setProperty("--glow-x", `${(ratioX * 100).toFixed(1)}%`);
    node.style.setProperty("--glow-y", `${(ratioY * 100).toFixed(1)}%`);
  }

  function handlePointerLeave() {
    const node = cardRef.current;
    if (!node) return;
    node.style.setProperty("--flame-x", "0");
    node.style.setProperty("--flame-y", "0");
    node.style.removeProperty("--glow-x");
    node.style.removeProperty("--glow-y");
  }

  function handlePointerDown(event: ReactPointerEvent<HTMLDivElement>) {
    if (event.pointerType === "mouse" && event.button !== 0) return;
    const node = cardRef.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    const x = event.clientX - rect.left;
    const y = event.clientY - rect.top;
    const id = `burst-${burstId.current++}`;
    const count = 14;
    const sparks: StreakSpark[] = Array.from({ length: count }, (_, index) => {
      const angle = (
        -155 +
        (index / (count - 1)) * 130 +
        (Math.random() * 16 - 8)
      ) * (Math.PI / 180);
      const distance = 48 + Math.random() * 78;
      return {
        id: `${id}-spark-${index}`,
        x,
        y,
        dx: Math.cos(angle) * distance,
        dy: Math.sin(angle) * distance,
        size: 4 + Math.random() * 4.5,
        delay: Math.random() * 90,
        duration: 700 + Math.random() * 350,
        color: SPARK_COLORS[index % SPARK_COLORS.length],
      };
    });
    setBursts((previous) => [...previous.slice(-3), { id, x, y, sparks }]);
    const timer = window.setTimeout(() => {
      setBursts((previous) => previous.filter((burst) => burst.id !== id));
      timers.current = timers.current.filter((item) => item !== timer);
    }, 1350);
    timers.current.push(timer);
  }

  return (
    <Card
      ref={cardRef}
      className={cn(
        "streak-card group select-none",
        active ? "is-hot" : "is-cold",
      )}
      onPointerMove={handlePointerMove}
      onPointerLeave={handlePointerLeave}
      onPointerDown={handlePointerDown}
    >
      <div aria-hidden className="streak-aura" />
      <div aria-hidden className="streak-grid" />

      <div className="relative z-10 grid items-center gap-6 p-6 sm:p-7 lg:grid-cols-[minmax(0,1fr)_auto]">
        <div className="min-w-0">
          <p className="streak-eyebrow">
            <Flame className="h-3.5 w-3.5" />
            {t("Série actuelle")}
          </p>
          <div className="mt-3 flex flex-wrap items-end gap-x-3 gap-y-1">
            <span className="streak-count">{current}</span>
            <span className="streak-unit">
              {t("{count} {unit} d'affilée", {
                count: current,
                unit: daysLabel(current),
              })}
            </span>
          </div>
          <p className="streak-copy mt-2 max-w-xl">{message}</p>

          <div className="max-w-md">
            {record > 0 && (
              <>
                <div className="mt-5 flex items-center justify-between gap-3 text-[10.5px] font-medium uppercase tracking-[0.12em]">
                  <span className="streak-progress-label">
                    {t("Progression vers la série max")}
                  </span>
                  <span className="streak-progress-value tabular-nums">
                    {t("{current} / {record} {unit}", {
                      current,
                      record,
                      unit: daysLabel(record),
                    })}
                  </span>
                </div>
                <div
                  role="progressbar"
                  aria-label={t("Progression de la série actuelle vers la série max")}
                  aria-valuemin={0}
                  aria-valuemax={100}
                  aria-valuenow={percent}
                  className="streak-track mt-2 h-2 overflow-hidden rounded-full"
                >
                  <div
                    className="streak-track-fill h-full rounded-full"
                    style={{ width: `${percent}%` }}
                  />
                </div>
              </>
            )}
            <p
              className={cn(
                "streak-hint flex items-center gap-1.5",
                record > 0 ? "mt-3" : "mt-5",
              )}
            >
              <Sparkles className="h-3 w-3 shrink-0" />
              {t("Bouge la souris ou touche la carte pour attiser la flamme.")}
            </p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-4 sm:gap-5 lg:justify-end">
          <div className="streak-record">
            <div className="flex items-center gap-2">
              <span className="streak-record-icon">
                <Trophy className="h-3.5 w-3.5" />
              </span>
              <p className="streak-record-label">{t("Série max")}</p>
            </div>
            <p className="streak-record-value mt-2">
              {record} <span>{daysLabel(record)}</span>
            </p>
            {atRecord && (
              <span className="streak-record-tag mt-2 inline-flex items-center gap-1">
                <Sparkles className="h-3 w-3" />
                {t("Record actuel")}
              </span>
            )}
          </div>

          <div className="streak-visual" aria-hidden="true">
            <span className="streak-halo" />
            <svg className="streak-flames" viewBox="0 0 140 160">
              <defs>
                <linearGradient id="streak-flame-outer" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stopColor="#ffb347" />
                  <stop offset="52%" stopColor="#ff6a1a" />
                  <stop offset="100%" stopColor="#d92d0f" />
                </linearGradient>
                <linearGradient id="streak-flame-mid" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stopColor="#ffe08a" />
                  <stop offset="55%" stopColor="#ffa51f" />
                  <stop offset="100%" stopColor="#ff6a00" />
                </linearGradient>
                <linearGradient id="streak-flame-core" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stopColor="#fffbe6" />
                  <stop offset="58%" stopColor="#ffe08a" />
                  <stop offset="100%" stopColor="#ffc247" />
                </linearGradient>
              </defs>
              <g className="streak-flame streak-flame-back">
                <path
                  d="M42 68 C46 84 60 92 60 114 C60 132 46 144 31 140 C16 136 9 122 14 108 C18 96 28 90 32 76 C34 82 37 86 39 88 C39 80 40 74 42 68 Z"
                  fill="url(#streak-flame-outer)"
                  opacity="0.7"
                />
              </g>
              <g className="streak-flame streak-flame-outer">
                <path
                  d="M72 6 C76 34 108 46 114 84 C119 116 96 148 66 152 C36 156 14 132 18 100 C21 76 42 62 48 34 C56 50 60 62 62 70 C66 52 68 28 72 6 Z"
                  fill="url(#streak-flame-outer)"
                />
              </g>
              <g className="streak-flame streak-flame-mid">
                <path
                  d="M72 46 C76 68 96 78 100 102 C103 124 88 143 68 145 C46 147 30 128 34 107 C37 89 52 78 58 60 C61 68 64 74 67 78 C68 66 70 56 72 46 Z"
                  fill="url(#streak-flame-mid)"
                />
              </g>
              <g className="streak-flame streak-flame-core">
                <path
                  d="M72 88 C76 100 88 108 88 122 C88 136 79 145 68 145 C56 145 48 136 51 123 C53 112 63 104 64 94 C66 99 69 102 71 104 C71 98 71 93 72 88 Z"
                  fill="url(#streak-flame-core)"
                />
              </g>
            </svg>
            {AMBIENT_EMBERS.map((ember, index) => (
              <span
                key={index}
                className="streak-ember"
                style={
                  {
                    left: ember.left,
                    "--ember-delay": ember.delay,
                    "--ember-duration": ember.duration,
                    "--ember-drift": ember.drift,
                    "--ember-size": `${ember.size}px`,
                  } as CSSProperties
                }
              />
            ))}
          </div>
        </div>
      </div>

      <div aria-hidden="true" className="pointer-events-none absolute inset-0 z-20 overflow-hidden">
        {bursts.map((burst) => (
          <Fragment key={burst.id}>
            <span
              className="streak-ring"
              style={{ left: `${burst.x}px`, top: `${burst.y}px` }}
            />
            {burst.sparks.map((spark) => (
              <span
                key={spark.id}
                className="streak-spark"
                style={
                  {
                    left: `${spark.x}px`,
                    top: `${spark.y}px`,
                    "--spark-dx": `${spark.dx}px`,
                    "--spark-dy": `${spark.dy}px`,
                    "--spark-size": `${spark.size}px`,
                    "--spark-delay": `${spark.delay}ms`,
                    "--spark-duration": `${spark.duration}ms`,
                    "--spark-color": spark.color,
                  } as CSSProperties
                }
              />
            ))}
          </Fragment>
        ))}
      </div>
    </Card>
  );
}

function StatsSkeleton() {
  const t = useT();
  return (
    <div className="space-y-5" aria-label={t("Chargement des statistiques")}>
      <div className="grid gap-4 md:grid-cols-3">
        {Array.from({ length: 3 }, (_, index) => (
          <Card key={index} className="animate-pulse p-5">
            <div className="h-3 w-24 rounded bg-panel-strong" />
            <div className="mt-4 h-7 w-28 rounded bg-panel-strong" />
            <div className="mt-2 h-3 w-32 rounded bg-panel-strong" />
          </Card>
        ))}
      </div>
      <Card className="h-52 animate-pulse" />
      <div className="grid gap-5 xl:grid-cols-[1.35fr_1fr]">
        <Card className="h-72 animate-pulse" />
        <Card className="h-72 animate-pulse" />
      </div>
    </div>
  );
}

export function StatsPage() {
  const t = useT();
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
  const sessionsLabel = (count: number) =>
    count > 1
      ? t("{count} parties terminées", { count })
      : t("{count} partie terminée", { count });
  const worldsLabel = (count: number) =>
    count > 1
      ? t("{count} mondes détectés", { count })
      : t("{count} monde détecté", { count });

  return (
    <div className="space-y-6">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="flex items-center gap-2 text-[11px] font-semibold uppercase tracking-[0.2em] text-accent">
            <BarChart3 className="h-3.5 w-3.5" />
            {t("Progression locale")}
          </p>
          <h1 className="mt-1.5 font-display text-2xl font-semibold">
            {t("Statistiques")}
          </h1>
          <p className="mt-1 text-sm text-muted">
            {t("Les parties de")}{" "}
            <span className="font-medium text-text">{playerName}</span>
            {t(", enregistrées uniquement sur ce PC.")}
          </p>
        </div>
        <Button
          variant="secondary"
          size="sm"
          onClick={() => setReloadKey((value) => value + 1)}
          disabled={loading || !profile}
        >
          <RefreshCw className={cn("h-3.5 w-3.5", loading && "animate-spin")} />
          {t("Actualiser")}
        </Button>
      </header>

      {!profile ? (
        <Card className="p-8 text-center">
          <p className="text-sm text-muted">
            {t("Aucune version sélectionnée. Choisis une version dans l'onglet Versions pour suivre tes statistiques.")}
          </p>
        </Card>
      ) : loading && !stats ? (
        <StatsSkeleton />
      ) : error && !stats ? (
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
                    {t("Aucune partie enregistrée pour l'instant")}
                  </h2>
                  <p className="mt-1 text-[12.5px] leading-relaxed text-muted">
                    {t("Lance Minecraft depuis l'accueil : chaque partie terminée est comptée ici avec sa durée réelle. Rien n'est envoyé sur Internet.")}
                  </p>
                </div>
                <Button
                  variant="primary"
                  size="sm"
                  onClick={() => navigate("/")}
                >
                  {t("Aller à l'accueil")}
                </Button>
              </div>
            </Card>
          )}

          <div className="grid gap-4 md:grid-cols-3">
            <StatCard
              icon={Clock3}
              label={t("Temps de jeu total")}
              value={formatDuration(stats.totalSeconds)}
              hint={sessionsLabel(stats.totalSessions)}
              accent
            />
            <StatCard
              icon={Hourglass}
              label={t("Plus longue session")}
              value={formatDuration(stats.longestSessionSeconds)}
              hint={t("Record personnel")}
            />
            <StatCard
              icon={Puzzle}
              label={t("Mods installés")}
              value={String(stats.modsInstalled)}
              hint={worldsLabel(stats.worldsCount)}
            />
          </div>

          <StreakCard
            current={stats.currentStreakDays}
            best={stats.bestStreakDays}
          />

          <div className="grid gap-5 xl:grid-cols-[1.35fr_1fr]">
            <Card className="p-5">
              <div className="flex flex-wrap items-start justify-between gap-2">
                <div>
                  <h2 className="font-display text-base font-semibold">
                    {t("14 derniers jours")}
                  </h2>
                  <p className="mt-0.5 text-[11.5px] text-subtle">
                    {t("Temps de jeu par jour, heure locale.")}
                  </p>
                </div>
                <span className="rounded-full border border-line bg-bg/35 px-2.5 py-1 text-[10.5px] font-medium text-muted">
                  {t("{duration} sur la période", {
                    duration: formatDuration(periodTotal),
                  })}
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
                    {t("Parties récentes")}
                  </h2>
                  <p className="mt-0.5 text-[11.5px] text-subtle">
                    {t("Les 10 dernières sessions terminées.")}
                  </p>
                </div>
              </div>
              {stats.recentSessions.length === 0 ? (
                <div className="mt-5 flex flex-col items-center justify-center rounded-xl border border-dashed border-line px-4 py-8 text-center">
                  <Gamepad2 className="h-6 w-6 text-subtle" />
                  <p className="mt-3 text-sm font-medium">
                    {t("Aucune partie terminée")}
                  </p>
                  <p className="mt-1 text-xs leading-relaxed text-subtle">
                    {t("Les sessions apparaissent ici dès que Minecraft se ferme.")}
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
                            ? t("Fermeture normale")
                            : t("Fermeture avec erreur ou annulation")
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
