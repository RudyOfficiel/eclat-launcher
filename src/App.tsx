import { lazy, Suspense, useEffect, useRef, useState } from "react";
import { CircleAlert, Loader2 } from "lucide-react";
import { MotionConfig } from "motion/react";
import {
  HashRouter,
  Route,
  Routes,
  useLocation,
  useNavigate,
} from "react-router-dom";
import { LogoMark } from "./components/brand/Logo";
import { AppShell } from "./components/layout/AppShell";
import { Button } from "./components/ui/Button";
import { Card } from "./components/ui/Card";
import { TooltipProvider } from "./components/ui/Tooltip";
import { useTheme } from "./hooks/useTheme";
import { setSoundsEnabled, sounds } from "./lib/sound";
import { useAppStore } from "./stores/app";
import { useUpdatesStore } from "./stores/updates";

// Chargement différé des pages : le bundle initial reste léger et chaque
// onglet n'est téléchargé qu'au premier affichage.
const HomePage = lazy(() =>
  import("./features/home/HomePage").then((module) => ({ default: module.HomePage })),
);
const ProfilesPage = lazy(() =>
  import("./features/profiles/ProfilesPage").then((module) => ({ default: module.ProfilesPage })),
);
const VersionsPage = lazy(() =>
  import("./features/versions/VersionsPage").then((module) => ({ default: module.VersionsPage })),
);
const ModsPage = lazy(() =>
  import("./features/mods/ModsPage").then((module) => ({ default: module.ModsPage })),
);
const OptimizePage = lazy(() =>
  import("./features/optimize/OptimizePage").then((module) => ({ default: module.OptimizePage })),
);
const HardwarePage = lazy(() =>
  import("./features/hardware/HardwarePage").then((module) => ({ default: module.HardwarePage })),
);
const DownloadsPage = lazy(() =>
  import("./features/downloads/DownloadsPage").then((module) => ({ default: module.DownloadsPage })),
);
const LogsPage = lazy(() =>
  import("./features/logs/LogsPage").then((module) => ({ default: module.LogsPage })),
);
const BackupsPage = lazy(() =>
  import("./features/backups/BackupsPage").then((module) => ({ default: module.BackupsPage })),
);
const StatsPage = lazy(() =>
  import("./features/stats/StatsPage").then((module) => ({ default: module.StatsPage })),
);
const BadgesPage = lazy(() =>
  import("./features/badges/BadgesPage").then((module) => ({ default: module.BadgesPage })),
);
const SettingsPage = lazy(() =>
  import("./features/settings/SettingsPage").then((module) => ({ default: module.SettingsPage })),
);

function PageLoader() {
  return (
    <div
      className="flex min-h-[45vh] items-center justify-center"
      role="status"
      aria-live="polite"
    >
      <Loader2 className="h-5 w-5 animate-spin text-accent" />
      <span className="sr-only">Chargement de la page…</span>
    </div>
  );
}

function Splash() {
  return (
    <div className="app-backdrop flex h-full flex-col items-center justify-center gap-5 bg-bg">
      <LogoMark className="h-16 w-16 eclat-logo-glow" />
      <p className="animate-eclat-pulse font-display text-[11px] font-medium tracking-[0.3em] text-subtle">
        ÉCLAT LAUNCHER
      </p>
    </div>
  );
}

function RouteSounds() {
  const location = useLocation();
  const first = useRef(true);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    sounds.nav();
  }, [location.pathname]);
  return null;
}

function BootError({
  message,
  onRetry,
}: {
  message: string;
  onRetry: () => void;
}) {
  return (
    <div className="flex h-full items-center justify-center bg-bg p-6">
      <Card className="w-full max-w-md p-6">
        <div className="grid h-11 w-11 place-items-center rounded-xl border border-danger/20 bg-danger/10 text-danger">
          <CircleAlert className="h-5 w-5" />
        </div>
        <h1 className="mt-4 font-display text-lg font-semibold">
          Le lanceur n'a pas pu démarrer
        </h1>
        <p className="mt-2 text-sm leading-relaxed text-muted">{message}</p>
        <Button className="mt-5" onClick={onRetry}>
          Réessayer
        </Button>
      </Card>
    </div>
  );
}

function NotFoundPage() {
  const navigate = useNavigate();
  return (
    <div className="flex min-h-[50vh] items-center justify-center">
      <Card className="max-w-md p-6 text-center">
        <p className="font-display text-4xl font-semibold text-accent">404</p>
        <h1 className="mt-2 font-display text-lg font-semibold">
          Page introuvable
        </h1>
        <p className="mt-2 text-sm text-muted">
          Cette page n'existe pas ou a été déplacée. Utilise le bouton
          ci-dessous pour revenir à l'accueil.
        </p>
        <Button className="mt-5" onClick={() => navigate("/")}>
          Retour à l'accueil
        </Button>
      </Card>
    </div>
  );
}

export default function App() {
  const ready = useAppStore((state) => state.ready);
  const bootError = useAppStore((state) => state.bootError);
  const settings = useAppStore((state) => state.settings);
  const bootstrap = useAppStore((state) => state.bootstrap);
  const checkUpdates = useAppStore((state) => state.settings.checkUpdates);
  const [retrying, setRetrying] = useState(false);

  useTheme(settings);

  useEffect(() => {
    setSoundsEnabled(settings.sounds);
  }, [settings.sounds]);

  useEffect(() => {
    void bootstrap();
  }, [bootstrap]);

  useEffect(() => {
    if (!ready || bootError) return;
    void useUpdatesStore.getState().ensureListeners();
    void useUpdatesStore.getState().autoCheck();
  }, [ready, bootError, checkUpdates]);

  if (!ready || retrying) return <Splash />;
  if (bootError) {
    return (
      <BootError
        message={bootError}
        onRetry={() => {
          setRetrying(true);
          void (async () => {
            try {
              await bootstrap();
            } finally {
              setRetrying(false);
            }
          })();
        }}
      />
    );
  }

  return (
    <TooltipProvider>
      <MotionConfig reducedMotion={settings.animations ? "user" : "always"}>
        <HashRouter>
          <RouteSounds />
          <AppShell>
            <Suspense fallback={<PageLoader />}>
              <Routes>
                <Route path="/" element={<HomePage />} />
                <Route path="/profiles" element={<ProfilesPage />} />
                <Route path="/versions" element={<VersionsPage />} />
                <Route path="/mods" element={<ModsPage />} />
                <Route path="/stats" element={<StatsPage />} />
                <Route path="/badges" element={<BadgesPage />} />
                <Route path="/optimize" element={<OptimizePage />} />
                <Route path="/hardware" element={<HardwarePage />} />
                <Route path="/downloads" element={<DownloadsPage />} />
                <Route path="/logs" element={<LogsPage />} />
                <Route path="/backups" element={<BackupsPage />} />
                <Route path="/settings" element={<SettingsPage />} />
                <Route path="*" element={<NotFoundPage />} />
              </Routes>
            </Suspense>
          </AppShell>
        </HashRouter>
      </MotionConfig>
    </TooltipProvider>
  );
}
