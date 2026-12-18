import type React from "react";
import {
  Compass,
  Disc3,
  History,
  Home,
  Library,
  Music2,
  PlaySquare,
  Search,
  Settings,
} from "lucide-react";
import { t } from "../lib/i18n";
import { useAppState } from "../state/appState";
import { usePreferences } from "../state/preferencesState";
import type { NavTab } from "../types/domain";

interface NavItemDef {
  id: NavTab;
  labelKey?: Parameters<typeof t>[1];
  staticLabel?: string;
  icon: React.ComponentType<{ className?: string }>;
}

const PRIMARY_NAV: NavItemDef[] = [
  { id: "home", labelKey: "navHome", icon: Home },
  { id: "discover", labelKey: "navDiscover", icon: Compass },
  { id: "search", labelKey: "navSearch", icon: Search },
];

const SERVICE_NAV: NavItemDef[] = [
  { id: "youtube", staticLabel: "YouTube", icon: PlaySquare },
  { id: "spotify", staticLabel: "Spotify", icon: Music2 },
  { id: "soundcloud", staticLabel: "SoundCloud", icon: Disc3 },
];

const PERSONAL_NAV: NavItemDef[] = [
  { id: "library", labelKey: "navLibrary", icon: Library },
  { id: "history", labelKey: "navHistory", icon: History },
  { id: "settings", labelKey: "navSettings", icon: Settings },
];

export function Sidebar() {
  const { activeTab, setActiveTab, runtime } = useAppState();
  const { preferences } = usePreferences();

  const renderGroup = (items: NavItemDef[]) =>
    items.map((item) => {
      const Icon = item.icon;
      const active = activeTab === item.id;
      const label = item.labelKey ? t(preferences.language, item.labelKey) : item.staticLabel ?? item.id;
      return (
        <button
          key={item.id}
          type="button"
          onClick={() => setActiveTab(item.id)}
          className={`flex w-full items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition-colors ${
            active
              ? "bg-lutio-burgundy text-lutio-text"
              : "text-lutio-muted hover:bg-lutio-surfaceAlt hover:text-lutio-text"
          }`}
        >
          <Icon className={`h-4 w-4 ${active ? "text-lutio-text" : "text-lutio-rose/80"}`} />
          <span>{label}</span>
        </button>
      );
    });

  return (
    <aside className="fixed inset-y-0 left-0 z-20 hidden w-60 flex-col border-r border-lutio-border bg-[#131318] md:flex">
      <div className="flex items-center gap-3 border-b border-lutio-border px-4 py-4">
        <img
          src="/icons/lutio-mark.svg"
          alt="Luti'O Media logo"
          className="h-9 w-9 shrink-0 rounded-lg"
        />
        <div className="min-w-0">
          <p className="truncate text-sm font-semibold tracking-tight text-lutio-text">
            Luti&apos;O Media
          </p>
          <p className="truncate text-[11px] text-lutio-muted">
            {runtime === "tauri-desktop" ? "Desktop · Tauri 2" : "Web · PWA"}
          </p>
        </div>
      </div>

      <nav className="flex-1 space-y-5 overflow-y-auto px-3 py-4" aria-label="Primary navigation">
        <div className="space-y-1">{renderGroup(PRIMARY_NAV)}</div>

        <div className="space-y-1">
          <p className="px-3 pb-1 text-[11px] font-semibold uppercase tracking-wider text-lutio-muted/70">
            {t(preferences.language, "navServices")}
          </p>
          {renderGroup(SERVICE_NAV)}
        </div>

        <div className="space-y-1">
          <p className="px-3 pb-1 text-[11px] font-semibold uppercase tracking-wider text-lutio-muted/70">
            Workspace
          </p>
          {renderGroup(PERSONAL_NAV)}
        </div>
      </nav>

      <div className="border-t border-lutio-border px-4 py-3 text-[11px] text-lutio-muted">
        <p>{t(preferences.language, "tagline")}</p>
      </div>
    </aside>
  );
}
