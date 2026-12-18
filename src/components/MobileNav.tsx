import type React from "react";
import { Compass, Home, Library, Search, Settings } from "lucide-react";
import { t } from "../lib/i18n";
import { useAppState } from "../state/appState";
import { usePreferences } from "../state/preferencesState";
import type { NavTab } from "../types/domain";

const MOBILE_ITEMS: Array<{
  id: NavTab;
  labelKey: Parameters<typeof t>[1];
  icon: React.ComponentType<{ className?: string }>;
}> = [
  { id: "home", labelKey: "navHome", icon: Home },
  { id: "discover", labelKey: "navDiscover", icon: Compass },
  { id: "search", labelKey: "navSearch", icon: Search },
  { id: "library", labelKey: "navLibrary", icon: Library },
  { id: "settings", labelKey: "navSettings", icon: Settings },
];

export function MobileNav() {
  const { activeTab, setActiveTab } = useAppState();
  const { preferences } = usePreferences();

  return (
    <nav
      aria-label="Mobile navigation"
      className="fixed bottom-0 left-0 right-0 z-20 flex h-16 items-center justify-around border-t border-lutio-border bg-[#131318]/95 backdrop-blur-md md:hidden"
    >
      {MOBILE_ITEMS.map((item) => {
        const Icon = item.icon;
        const active = activeTab === item.id;
        return (
          <button
            key={item.id}
            type="button"
            onClick={() => setActiveTab(item.id)}
            className={`flex flex-1 flex-col items-center justify-center gap-1 py-1 text-[11px] ${
              active ? "text-lutio-rose" : "text-lutio-muted"
            }`}
          >
            <Icon className="h-5 w-5" />
            <span>{t(preferences.language, item.labelKey)}</span>
          </button>
        );
      })}
    </nav>
  );
}
