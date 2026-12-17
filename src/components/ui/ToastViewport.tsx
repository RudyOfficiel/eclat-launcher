import { CheckCircle2, CircleAlert, Info, X } from "lucide-react";
import { cn } from "../../lib/cn";
import { useT } from "../../lib/i18n";
import { useToastStore } from "../../stores/toasts";

const toneClasses = {
  success: "border-success/25 text-success",
  error: "border-danger/25 text-danger",
  info: "border-accent/25 text-accent",
} as const;

const toneIcons = {
  success: CheckCircle2,
  error: CircleAlert,
  info: Info,
} as const;

export function ToastViewport() {
  const t = useT();
  const toasts = useToastStore((state) => state.toasts);
  const dismiss = useToastStore((state) => state.dismiss);

  if (toasts.length === 0) return null;

  return (
    <div className="pointer-events-none fixed bottom-5 right-5 z-[160] flex w-[min(92vw,390px)] flex-col gap-2">
      {toasts.map((toast) => {
        const Icon = toneIcons[toast.tone];
        return (
          <div
            key={toast.id}
            role={toast.tone === "error" ? "alert" : "status"}
            className={cn(
              "animate-eclat-toast pointer-events-auto flex items-start gap-3 rounded-xl border bg-panel/95 p-3.5 shadow-2xl backdrop-blur-xl",
              toneClasses[toast.tone],
            )}
          >
            <Icon className="mt-0.5 h-4 w-4 shrink-0" />
            <div className="min-w-0 flex-1">
              <p className="text-[12.5px] font-semibold text-text">
                {toast.title}
              </p>
              {toast.message && (
                <p className="mt-0.5 text-[11.5px] leading-relaxed text-muted">
                  {toast.message}
                </p>
              )}
            </div>
            <button
              type="button"
              aria-label={t("Fermer la notification")}
              onClick={() => dismiss(toast.id)}
              className="grid h-6 w-6 shrink-0 place-items-center rounded-md text-subtle hover:bg-white/5 hover:text-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        );
      })}
    </div>
  );
}
