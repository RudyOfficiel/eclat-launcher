import { useState } from "react";
import type { FormEvent } from "react";
import { ArrowRight, Loader2, UserRound } from "lucide-react";
import { motion } from "motion/react";
import { LogoMark } from "../../components/brand/Logo";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { Field, Input } from "../../components/ui/Input";
import { useT } from "../../lib/i18n";
import { errorMessage } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";

const PLAYER_NAME_PATTERN = /^[A-Za-z0-9_]{3,16}$/;

export function OnboardingScreen() {
  const t = useT();
  const updateSettings = useAppStore((state) => state.updateSettings);
  const syncActiveProfile = useAppStore((state) => state.syncActiveProfile);

  const [pseudo, setPseudo] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const trimmed = pseudo.trim();
  const initial = (Array.from(trimmed)[0] ?? "?").toUpperCase();

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (!PLAYER_NAME_PATTERN.test(trimmed)) {
      setError(
        t("Le pseudo doit contenir 3 à 16 lettres, chiffres ou tirets bas."),
      );
      return;
    }
    setBusy(true);
    setError(null);
    try {
      // Le pseudo est enregistré dans les réglages et dans la version active
      // pour que Minecraft utilise bien ce nom au lancement.
      await syncActiveProfile({ playerName: trimmed });
      await updateSettings({
        localUsername: trimmed,
        onboardingCompleted: true,
      });
      const saveError = useAppStore.getState().saveError;
      if (saveError) setError(saveError);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="app-backdrop relative h-full overflow-y-auto bg-bg text-text">
      <div
        aria-hidden
        className="pointer-events-none absolute inset-0 -z-10 overflow-hidden"
      >
        <div className="eclat-orb eclat-orb-a" />
        <div className="eclat-orb eclat-orb-b" />
      </div>

      <div className="flex min-h-full items-center justify-center p-5 py-8">
        <motion.div
          initial={{ opacity: 0, y: 12 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.35, ease: [0.22, 1, 0.36, 1] }}
          className="w-full max-w-[440px]"
        >
        <Card className="relative overflow-hidden p-7 sm:p-8">
          <div className="flex items-center gap-3">
            <LogoMark className="h-10 w-10" />
            <div>
              <p className="font-display text-[11px] font-semibold uppercase tracking-[0.22em] text-subtle">
                Éclat Launcher
              </p>
              <p className="text-[11px] text-subtle">{t("Premier démarrage")}</p>
            </div>
          </div>

          <div className="mt-7 grid h-14 w-14 place-items-center rounded-2xl border border-accent/25 bg-accent-soft font-display text-xl font-bold text-accent">
            {trimmed.length > 0 ? initial : <UserRound className="h-6 w-6" />}
          </div>
          <h1 className="mt-5 font-display text-2xl font-semibold tracking-tight">
            {t("Choisis ton pseudo")}
          </h1>
          <p className="mt-2 text-sm leading-relaxed text-muted">
            {t(
              "C'est le nom qui s'affichera dans Minecraft et en haut à gauche du launcher. Tu pourras le changer à tout moment.",
            )}
          </p>

          <form onSubmit={submit} className="mt-6 space-y-4">
            <Field
              label={t("Pseudo")}
              hint={t("3 à 16 lettres, chiffres ou tirets bas.")}
            >
              <Input
                value={pseudo}
                onChange={(event) => {
                  setPseudo(event.target.value);
                  if (error) setError(null);
                }}
                maxLength={16}
                placeholder="Rudy_26"
                autoFocus
                autoComplete="off"
                spellCheck={false}
                aria-invalid={error ? true : undefined}
              />
            </Field>

            {error && (
              <p
                role="alert"
                aria-live="assertive"
                className="rounded-xl border border-danger/20 bg-danger/10 px-3 py-2.5 text-[12px] text-danger"
              >
                {error}
              </p>
            )}

            <Button
              type="submit"
              variant="primary"
              size="lg"
              className="w-full"
              disabled={busy || trimmed.length === 0}
            >
              {busy ? (
                <Loader2 className="h-4 w-4 animate-spin" />
              ) : (
                <ArrowRight className="h-4 w-4" />
              )}
              {busy ? t("Enregistrement…") : t("Valider et entrer")}
            </Button>
          </form>

          <p className="mt-4 text-center text-[11px] leading-relaxed text-subtle">
            {t("Compte local hors ligne. Aucune donnée n'est envoyée.")}
          </p>
          </Card>
        </motion.div>
      </div>
    </div>
  );
}
