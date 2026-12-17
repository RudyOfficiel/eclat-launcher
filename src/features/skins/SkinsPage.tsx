import { useState } from "react";
import { Check, Info, RotateCcw, Sparkles } from "lucide-react";
import { motion } from "motion/react";
import { SkinPreview } from "../../components/skins/SkinPreview";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { cn } from "../../lib/cn";
import { useT } from "../../lib/i18n";
import { errorMessage } from "../../lib/ipc";
import {
  SKINS,
  SKIN_CATEGORIES,
  SKIN_CATEGORY_LABELS,
  findSkin,
  skinDescription,
  skinName,
} from "../../lib/skins";
import type { Skin, SkinCategory } from "../../lib/skins";
import { useAppStore } from "../../stores/app";
import { useToastStore } from "../../stores/toasts";

type Filter = SkinCategory | "all";

function FilterChip({
  active,
  label,
  count,
  onClick,
}: {
  active: boolean;
  label: string;
  count: number;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      className={cn(
        "inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-[12px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60",
        active
          ? "border-accent/35 bg-accent-soft text-accent"
          : "border-line bg-panel/60 text-muted hover:border-line-strong hover:text-text",
      )}
    >
      {label}
      <span
        className={cn(
          "rounded-full px-1.5 py-0.5 text-[10px] font-semibold tabular-nums",
          active ? "bg-accent/15 text-accent" : "bg-panel-strong text-subtle",
        )}
      >
        {count}
      </span>
    </button>
  );
}

function SkinCard({
  image,
  label,
  sublabel,
  selected,
  busy,
  disabled,
  onSelect,
}: {
  image: string | null;
  label: string;
  sublabel: string;
  selected: boolean;
  busy: boolean;
  disabled: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={selected}
      aria-label={label}
      title={label}
      onClick={onSelect}
      disabled={disabled}
      className={cn(
        "group relative flex flex-col overflow-hidden rounded-2xl border p-3 text-left transition-[transform,border-color,background-color,box-shadow] duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60 disabled:cursor-wait",
        selected
          ? "border-accent/60 bg-accent-soft/40 shadow-[0_18px_45px_-24px_rgba(245,165,36,0.75)]"
          : "border-line bg-panel/70 hover:-translate-y-0.5 hover:border-line-strong hover:bg-panel",
        busy && "opacity-70",
      )}
    >
      <div className="relative grid h-[148px] place-items-center rounded-xl bg-[radial-gradient(circle_at_50%_20%,rgba(255,255,255,0.06),transparent_62%),linear-gradient(180deg,rgba(255,255,255,0.02),rgba(0,0,0,0.16))]">
        <div
          aria-hidden
          className="absolute bottom-3 h-3 w-14 rounded-full bg-black/30 blur-[3px]"
        />
        <SkinPreview
          image={image}
          className={cn(
            "relative h-[126px] w-auto transition-transform duration-300",
            !selected && "group-hover:scale-[1.05]",
          )}
        />
        {selected && (
          <span className="absolute right-1.5 top-1.5 grid h-6 w-6 place-items-center rounded-full bg-accent text-accent-contrast shadow-lg">
            <Check className="h-3.5 w-3.5" aria-hidden />
          </span>
        )}
      </div>
      <div className="mt-2.5 px-0.5">
        <p className="truncate font-display text-[12.5px] font-semibold text-text">
          {label}
        </p>
        <p className="mt-0.5 truncate text-[10.5px] text-subtle">{sublabel}</p>
      </div>
    </button>
  );
}

export function SkinsPage() {
  const t = useT();
  const settings = useAppStore((state) => state.settings);
  const updateSettings = useAppStore((state) => state.updateSettings);
  const push = useToastStore((state) => state.push);
  const [filter, setFilter] = useState<Filter>("all");
  const [busy, setBusy] = useState<string | null>(null);

  const language = settings.language;
  const selected = findSkin(settings.selectedSkinId);
  const visible =
    filter === "all" ? SKINS : SKINS.filter((skin) => skin.category === filter);

  async function choose(id: string | null) {
    if (busy) return;
    if ((settings.selectedSkinId ?? null) === id) return;
    setBusy(id ?? "default");
    try {
      await updateSettings({ selectedSkinId: id });
      const saveError = useAppStore.getState().saveError;
      const skin = findSkin(id);
      if (saveError) {
        push({
          tone: "error",
          title: t("Impossible d'enregistrer le skin."),
          message: saveError,
        });
        return;
      }
      push({
        tone: "success",
        title: id ? t("Skin sélectionné") : t("Skin par défaut rétabli"),
        message:
          id && skin
            ? t(
                "Le skin {name} sera appliqué au prochain lancement de Minecraft.",
                { name: skinName(skin, language) },
              )
            : t("Minecraft affiche Steve ou Alex."),
      });
    } catch (error) {
      push({
        tone: "error",
        title: t("Impossible d'enregistrer le skin."),
        message: errorMessage(error),
      });
    } finally {
      setBusy(null);
    }
  }

  const countFor = (category: SkinCategory) =>
    SKINS.filter((skin) => skin.category === category).length;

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
              {t("Skins")}
            </h1>
            <Badge variant="accent">
              <Sparkles className="h-3 w-3" aria-hidden />
              {t("{count} skins inclus", { count: SKINS.length })}
            </Badge>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            {t(
              "Choisis l'apparence de ton joueur parmi la galerie intégrée. Aucun fichier à importer.",
            )}
          </p>
        </div>
      </header>

      <Card className="relative overflow-hidden p-5">
        <div
          aria-hidden
          className="pointer-events-none absolute -right-16 -top-20 h-56 w-56 rounded-full bg-accent/10 blur-3xl"
        />
        <div className="relative flex flex-col gap-5 sm:flex-row sm:items-center">
          <div className="relative mx-auto grid h-[196px] w-[168px] shrink-0 place-items-center overflow-hidden rounded-2xl border border-line bg-[radial-gradient(circle_at_50%_25%,rgba(245,165,36,0.22),transparent_62%),linear-gradient(180deg,rgba(255,255,255,0.03),rgba(0,0,0,0.18))] sm:mx-0">
            <div
              aria-hidden
              className="absolute bottom-4 h-5 w-20 rounded-full bg-black/35 blur-md"
            />
            <SkinPreview
              image={selected?.image ?? null}
              className="relative h-[168px] w-auto drop-shadow-[0_14px_18px_rgba(0,0,0,0.35)]"
            />
          </div>
          <div className="min-w-0 flex-1">
            <div className="flex flex-wrap items-center gap-2">
              <span className="text-[10px] font-semibold uppercase tracking-[0.18em] text-accent">
                {selected ? t("Skin sélectionné") : t("Skin par défaut")}
              </span>
              {selected && (
                <Badge variant="accent">
                  {t(SKIN_CATEGORY_LABELS[selected.category])}
                </Badge>
              )}
            </div>
            <h2 className="mt-1.5 font-display text-xl font-semibold tracking-tight">
              {selected
                ? skinName(selected, language)
                : t("Skin par défaut de Minecraft")}
            </h2>
            <p className="mt-1.5 max-w-xl text-sm leading-relaxed text-muted">
              {selected
                ? skinDescription(selected, language)
                : t(
                    "Minecraft affiche Steve ou Alex tant qu'aucun skin n'est choisi.",
                  )}
            </p>
            {selected && (
              <p className="mt-1.5 text-[11px] text-subtle">
                {t("Auteur du skin : {credit} · Licence {license}", {
                  credit: selected.credit,
                  license: selected.license,
                })}
              </p>
            )}
            <div className="mt-3 flex items-start gap-2 rounded-xl border border-line bg-bg/35 px-3 py-2 text-[11.5px] leading-relaxed text-muted">
              <Info className="mt-0.5 h-3.5 w-3.5 shrink-0 text-accent" aria-hidden />
              <p>
                {t(
                  "Le skin s'applique au prochain lancement de Minecraft. Il reste visible uniquement par toi : les autres joueurs ne le voient pas.",
                )}
              </p>
            </div>
            {selected && (
              <Button
                variant="ghost"
                size="sm"
                className="mt-3 -ml-2"
                onClick={() => void choose(null)}
                disabled={busy !== null}
              >
                <RotateCcw
                  className={cn(
                    "h-3.5 w-3.5",
                    busy === "default" && "animate-spin",
                  )}
                  aria-hidden
                />
                {t("Revenir au skin par défaut")}
              </Button>
            )}
          </div>
        </div>
      </Card>

      <div className="space-y-4">
        <div
          className="flex flex-wrap items-center gap-2"
          role="group"
          aria-label={t("Catégories")}
        >
          <FilterChip
            active={filter === "all"}
            label={t("Tous")}
            count={SKINS.length}
            onClick={() => setFilter("all")}
          />
          {SKIN_CATEGORIES.map((category) => (
            <FilterChip
              key={category}
              active={filter === category}
              label={t(SKIN_CATEGORY_LABELS[category])}
              count={countFor(category)}
              onClick={() => setFilter(category)}
            />
          ))}
        </div>

        <div className="grid gap-3 [grid-template-columns:repeat(auto-fill,minmax(150px,1fr))]">
          {filter === "all" && (
            <SkinCard
              image={null}
              label={t("Skin par défaut")}
              sublabel={t("Minecraft")}
              selected={!selected}
              busy={busy === "default"}
              disabled={busy !== null}
              onSelect={() => void choose(null)}
            />
          )}
          {visible.map((skin) => (
            <SkinRow
              key={skin.id}
              skin={skin}
              language={language}
              selected={selected?.id === skin.id}
              busy={busy === skin.id}
              disabled={busy !== null}
              onSelect={() => void choose(skin.id)}
              t={t}
            />
          ))}
        </div>
        {visible.length === 0 && (
          <p className="text-sm text-muted">{t("Aucun skin dans cette catégorie.")}</p>
        )}
        <p className="text-[11px] leading-relaxed text-subtle">
          {t(
            "Skins de créateurs : supercat765 (Youtubers+ Mod, licence zlib) et Janne_MC (Youtubers Ingame, licence MIT).",
          )}
        </p>
      </div>
    </motion.div>
  );
}

function SkinRow({
  skin,
  language,
  selected,
  busy,
  disabled,
  onSelect,
  t,
}: {
  skin: Skin;
  language: string;
  selected: boolean;
  busy: boolean;
  disabled: boolean;
  onSelect: () => void;
  t: (source: string, vars?: Record<string, string | number>) => string;
}) {
  return (
    <SkinCard
      image={skin.image}
      label={skinName(skin, language)}
      sublabel={t(SKIN_CATEGORY_LABELS[skin.category])}
      selected={selected}
      busy={busy}
      disabled={disabled}
      onSelect={onSelect}
    />
  );
}
