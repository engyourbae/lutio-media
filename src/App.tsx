import { Suspense, lazy } from "react";
import { AlertTriangle, WifiOff, X } from "lucide-react";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { MobileNav } from "./components/MobileNav";
import { PlayerDock } from "./components/PlayerDock";
import { Sidebar } from "./components/Sidebar";
import { ToastContainer } from "./components/ToastContainer";
import { t } from "./lib/i18n";
import { AppStateProvider, useAppState } from "./state/appState";
import { LibraryProvider } from "./state/libraryState";
import { PlaybackProvider, usePlayback } from "./state/playbackState";
import { PreferencesProvider, usePreferences } from "./state/preferencesState";
import { ProviderStateProvider } from "./state/providerState";
import { SearchProvider } from "./state/searchState";

const HomePage = lazy(() => import("./pages/HomePage").then((m) => ({ default: m.HomePage })));
const DiscoverPage = lazy(() =>
  import("./pages/DiscoverPage").then((m) => ({ default: m.DiscoverPage }))
);
const SearchPage = lazy(() => import("./pages/SearchPage").then((m) => ({ default: m.SearchPage })));
const ProviderPage = lazy(() =>
  import("./pages/ProviderPage").then((m) => ({ default: m.ProviderPage }))
);
const LibraryPage = lazy(() =>
  import("./pages/LibraryPage").then((m) => ({ default: m.LibraryPage }))
);
const HistoryPage = lazy(() =>
  import("./pages/HistoryPage").then((m) => ({ default: m.HistoryPage }))
);
const SettingsPage = lazy(() =>
  import("./pages/SettingsPage").then((m) => ({ default: m.SettingsPage }))
);

function AppShell() {
  const { activeTab, online, recovery, dismissRecovery } = useAppState();
  const { preferences } = usePreferences();
  const { activeItem } = usePlayback();

  const renderPage = () => {
    switch (activeTab) {
      case "home":
        return <HomePage />;
      case "discover":
        return <DiscoverPage />;
      case "search":
        return <SearchPage />;
      case "youtube":
        return <ProviderPage providerId="youtube" />;
      case "spotify":
        return <ProviderPage providerId="spotify" />;
      case "soundcloud":
        return <ProviderPage providerId="soundcloud" />;
      case "library":
        return <LibraryPage />;
      case "history":
        return <HistoryPage />;
      case "settings":
        return <SettingsPage />;
    }
  };

  return (
    <div className="min-h-screen bg-lutio-bg text-lutio-text">
      <Sidebar />

      <main
        className={`min-h-screen px-4 pt-5 md:ml-60 md:px-8 md:pt-7 ${
          activeItem ? "pb-80 md:pb-72" : "pb-24 md:pb-12"
        }`}
      >
        <div className="mx-auto max-w-6xl space-y-4">
          {!online && (
            <div className="flex items-center gap-2.5 rounded-xl border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-200">
              <WifiOff className="h-4 w-4 shrink-0" />
              <span>{t(preferences.language, "offlineBanner")}</span>
            </div>
          )}

          {recovery?.recovered && (
            <div className="flex items-start gap-2.5 rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-xs text-rose-100">
              <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
              <div className="flex-1">
                <p className="font-semibold">Local database corruption was detected and recovered.</p>
                <p className="text-rose-200/80">
                  A fresh database was created. Backup saved at: {recovery.backup_path}
                </p>
              </div>
              <button
                type="button"
                onClick={dismissRecovery}
                aria-label="Dismiss recovery notice"
                className="text-rose-200 hover:text-white"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
          )}

          <ErrorBoundary>
            <Suspense
              fallback={
                <div className="lutio-card animate-pulse p-8 text-center text-sm text-lutio-muted">
                  Loading view...
                </div>
              }
            >
              {renderPage()}
            </Suspense>
          </ErrorBoundary>
        </div>
      </main>

      <PlayerDock />
      <MobileNav />
      <ToastContainer />
    </div>
  );
}

export function App() {
  return (
    <AppStateProvider>
      <PreferencesProvider>
        <ProviderStateProvider>
          <LibraryProvider>
            <SearchProvider>
              <PlaybackProvider>
                <AppShell />
              </PlaybackProvider>
            </SearchProvider>
          </LibraryProvider>
        </ProviderStateProvider>
      </PreferencesProvider>
    </AppStateProvider>
  );
}

export default App;
