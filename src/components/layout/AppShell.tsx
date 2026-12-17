import { useEffect } from "react";
import type { ReactNode } from "react";
import { X } from "lucide-react";
import { useT } from "../../lib/i18n";
import { installClickSounds } from "../../lib/sound";
import { useAppStore } from "../../stores/app";
import { useBadgesStore } from "../../stores/badges";
import { useJobsStore } from "../../stores/jobs";
import { ToastViewport } from "../ui/ToastViewport";
import { BadgeCelebration } from "./BadgeCelebration";
import { Sidebar } from "./Sidebar";
import { TitleBar } from "./TitleBar";
import { UpdateBanner } from "./UpdateBanner";
import { UpdateDialog } from "./UpdateDialog";

export function AppShell({ children }: { children: ReactNode }) {
  const t = useT();
  const saveError = useAppStore((state) => state.saveError);
  const clearSaveError = useAppStore((state) => state.clearSaveError);
  const ensureListeners = useJobsStore((state) => state.ensureListeners);
  const ensureBadgeListeners = useBadgesStore((state) => state.ensureListeners);
  const badgesEnabled = useAppStore((state) => state.settings.badgesEnabled);

  useEffect(() => {
    void ensureListeners();
    void ensureBadgeListeners();
  }, [ensureListeners, ensureBadgeListeners]);

  useEffect(() => {
    if (!badgesEnabled) useBadgesStore.getState().clear();
  }, [badgesEnabled]);

  useEffect(() => installClickSounds(), []);

  return (
    <div className="app-backdrop flex h-full flex-col overflow-hidden bg-bg text-text">
      <div
        aria-hidden
        className="pointer-events-none absolute inset-0 -z-10 overflow-hidden"
      >
        <div className="eclat-orb eclat-orb-a" />
        <div className="eclat-orb eclat-orb-b" />
      </div>
      <TitleBar />
      <div className="flex min-h-0 flex-1">
        <Sidebar />
        <main className="min-w-0 flex-1 overflow-y-auto">
          <UpdateBanner />
          <div className="mx-auto w-full max-w-[1440px] px-7 pb-14 pt-8">
            {children}
          </div>
        </main>
      </div>

      <ToastViewport />
      <UpdateDialog />
      <BadgeCelebration />

      {saveError && (
        <div
          role="alert"
          className="animate-eclat-toast fixed bottom-5 left-1/2 z-[120] flex -translate-x-1/2 items-center gap-3 rounded-xl border border-danger/30 bg-panel px-4 py-3 text-sm text-text shadow-2xl"
        >
          <span className="max-w-[60vw] truncate" title={saveError}>
            {saveError}
          </span>
          <button
            type="button"
            aria-label={t("Fermer l'alerte")}
            onClick={clearSaveError}
            className="grid h-6 w-6 place-items-center rounded-md text-subtle hover:bg-white/5 hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      )}
    </div>
  );
}
