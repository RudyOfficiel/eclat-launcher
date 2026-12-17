import { useEffect, useMemo, useRef } from "react";
import type { ReactNode } from "react";
import { Sparkles } from "lucide-react";
import { motion } from "motion/react";
import { Badge } from "../../components/ui/Badge";
import { Card } from "../../components/ui/Card";
import { cn } from "../../lib/cn";
import { changelogReleases, latestChangelogVersion } from "../../lib/changelog";
import { getLanguage, useT } from "../../lib/i18n";
import { useAppStore } from "../../stores/app";

/** Renders the simple inline markdown used in release notes: **bold** and `code`. */
function renderInline(text: string): ReactNode[] {
  const nodes: ReactNode[] = [];
  const pattern = /(\*\*[^*]+\*\*|`[^`]+`)/g;
  let lastIndex = 0;
  let key = 0;
  let match: RegExpExecArray | null;
  while ((match = pattern.exec(text)) !== null) {
    if (match.index > lastIndex) {
      nodes.push(text.slice(lastIndex, match.index));
    }
    const token = match[0];
    if (token.startsWith("**")) {
      nodes.push(
        <strong key={`b-${key++}`} className="font-semibold text-text">
          {token.slice(2, -2)}
        </strong>,
      );
    } else {
      nodes.push(
        <code
          key={`c-${key++}`}
          className="rounded-md border border-line bg-bg/60 px-1.5 py-0.5 font-mono text-[11px] text-accent"
        >
          {token.slice(1, -1)}
        </code>,
      );
    }
    lastIndex = match.index + token.length;
  }
  if (lastIndex < text.length) {
    nodes.push(text.slice(lastIndex));
  }
  return nodes;
}

export function ChangelogPage() {
  const t = useT();
  const language = getLanguage();
  const settings = useAppStore((state) => state.settings);
  const updateSettings = useAppStore((state) => state.updateSettings);
  const appVersion = useAppStore((state) => state.appVersion);
  const markedSeen = useRef<string | null>(null);

  const releases = useMemo(() => changelogReleases(language), [language]);
  const latest = latestChangelogVersion();

  useEffect(() => {
    if (!latest) return;
    if (settings.seenChangelogVersion === latest) return;
    if (markedSeen.current === latest) return;
    markedSeen.current = latest;
    void updateSettings({ seenChangelogVersion: latest }).catch(() => {
      // Le repère « non lu » reviendra au prochain démarrage si l'écriture échoue.
    });
  }, [latest, settings.seenChangelogVersion, updateSettings]);

  const currentVersion = appVersion ?? releases[0]?.version ?? null;

  return (
    <motion.div
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
      className="mx-auto w-full max-w-4xl space-y-6"
    >
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="font-display text-2xl font-semibold tracking-tight">
              {t("Nouveautés")}
            </h1>
            {appVersion && (
              <Badge variant="accent">
                <span className="font-mono">v{appVersion}</span>
              </Badge>
            )}
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            {t(
              "Les notes de version d'Éclat Launcher, de la plus récente à la plus ancienne.",
            )}
          </p>
        </div>
        <Badge variant="neutral" className="mt-1">
          <Sparkles className="h-3 w-3 text-accent" aria-hidden />
          {t("Notes de version")}
        </Badge>
      </header>

      {releases.length === 0 ? (
        <Card className="flex flex-col items-center justify-center border-dashed px-4 py-12 text-center">
          <div className="grid h-11 w-11 place-items-center rounded-2xl border border-line bg-panel-strong text-subtle">
            <Sparkles className="h-5 w-5" aria-hidden />
          </div>
          <p className="mt-3 text-sm font-medium text-text">
            {t("Aucune note de version n'est disponible pour le moment.")}
          </p>
        </Card>
      ) : (
        <div className="space-y-4">
          {releases.map((release, index) => {
            const isCurrent =
              currentVersion !== null && release.version === currentVersion;
            return (
              <Card
                key={release.version}
                className={cn("p-5 sm:p-6", isCurrent && "border-accent/30")}
              >
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div className="flex items-center gap-2.5">
                    <div
                      className={cn(
                        "grid h-9 w-9 place-items-center rounded-xl border",
                        isCurrent
                          ? "border-accent/25 bg-accent-soft text-accent"
                          : "border-line bg-panel-strong text-muted",
                      )}
                    >
                      <Sparkles className="h-4 w-4" aria-hidden />
                    </div>
                    <h2 className="font-display text-lg font-semibold tracking-tight">
                      v{release.version}
                    </h2>
                  </div>
                  <div className="flex flex-wrap items-center gap-2">
                    {isCurrent && (
                      <Badge variant="accent">{t("Version actuelle")}</Badge>
                    )}
                    {index === 0 && !isCurrent && (
                      <Badge variant="outline">{t("Dernière version")}</Badge>
                    )}
                  </div>
                </div>

                <div className="mt-4 space-y-4">
                  {release.groups.map((group, groupIndex) => (
                    <section key={`${release.version}-group-${groupIndex}`}>
                      {group.title && (
                        <h3 className="text-[11px] font-semibold uppercase tracking-[0.15em] text-accent/90">
                          {group.title}
                        </h3>
                      )}
                      <ul className="mt-2 space-y-1.5">
                        {group.items.map((item, itemIndex) => (
                          <li
                            key={`${release.version}-${groupIndex}-${itemIndex}`}
                            className="flex gap-2.5 text-[12.5px] leading-relaxed text-muted"
                          >
                            <span
                              aria-hidden
                              className="mt-[7px] h-1.5 w-1.5 shrink-0 rounded-full bg-accent/70"
                            />
                            <span className="min-w-0">{renderInline(item)}</span>
                          </li>
                        ))}
                      </ul>
                    </section>
                  ))}
                </div>
              </Card>
            );
          })}
        </div>
      )}
    </motion.div>
  );
}
