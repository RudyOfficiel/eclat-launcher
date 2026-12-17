import { Download, Sparkles, X } from "lucide-react";
import { useT } from "../../lib/i18n";
import { useUpdatesStore } from "../../stores/updates";
import { Button } from "../ui/Button";

/**
 * Bandeau doré affiché en haut des pages quand une version plus récente est
 * publiée. Il reste discret et se ferme pour la session en cours. La
 * vérification manuelle reste disponible dans Paramètres.
 */
export function UpdateBanner() {
  const t = useT();
  const info = useUpdatesStore((state) => state.info);
  const dismissed = useUpdatesStore((state) => state.dismissed);
  const dialogOpen = useUpdatesStore((state) => state.dialogOpen);
  const installPhase = useUpdatesStore((state) => state.installPhase);
  const openDialog = useUpdatesStore((state) => state.openDialog);
  const dismiss = useUpdatesStore((state) => state.dismiss);

  if (
    !info ||
    dismissed ||
    dialogOpen ||
    installPhase === "downloading" ||
    installPhase === "verifying" ||
    installPhase === "installing" ||
    installPhase === "ready"
  ) {
    return null;
  }

  return (
    <div className="sticky top-0 z-30 px-7 pt-5">
      <div
        role="status"
        className="update-banner animate-eclat-rise relative isolate mx-auto flex max-w-[1440px] flex-wrap items-center gap-x-4 gap-y-2 overflow-hidden rounded-2xl border py-3 pl-5 pr-3"
      >
        <span
          aria-hidden
          className="pointer-events-none absolute -right-12 -top-20 -z-10 h-44 w-44 rounded-full border border-accent/20"
        />
        <span
          aria-hidden
          className="pointer-events-none absolute -right-2 -top-12 -z-10 h-28 w-28 rounded-full border border-accent/15"
        />

        <div className="relative grid h-10 w-10 shrink-0 place-items-center">
          <span
            aria-hidden
            className="update-orbit absolute inset-0 rounded-full border border-dashed border-accent/50"
          />
          <span className="relative grid h-8 w-8 place-items-center rounded-full bg-gradient-to-br from-[#ffca63] to-[#e5761a] text-accent-contrast shadow-[0_0_26px_-6px_var(--accent)]">
            <Sparkles className="h-4 w-4" />
          </span>
        </div>

        <div className="min-w-0 flex-1 basis-48">
          <p className="text-[10px] font-semibold uppercase tracking-[0.24em] text-accent">
            {t("Mise à jour disponible")}
          </p>
          <p className="mt-0.5 truncate text-[13px] font-medium text-text">
            {t("Éclat Launcher")}{" "}
            <span className="font-semibold text-accent">{info.version}</span>{" "}
            {t("est prêt à être installé.")}
          </p>
        </div>

        <Button
          variant="primary"
          size="sm"
          className="update-cta relative shrink-0 overflow-hidden"
          onClick={openDialog}
        >
          <Download className="update-icon-bob h-3.5 w-3.5" />
          {t("Mettre à jour")}
        </Button>

        <button
          type="button"
          aria-label={t("Masquer la proposition de mise à jour pour cette session")}
          onClick={dismiss}
          className="grid h-8 w-8 shrink-0 place-items-center rounded-lg text-subtle transition-colors hover:bg-white/5 hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
        >
          <X className="h-4 w-4" />
        </button>
      </div>
    </div>
  );
}
