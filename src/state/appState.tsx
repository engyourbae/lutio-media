import React, { createContext, useCallback, useContext, useEffect, useState } from "react";
import { isTauriRuntime, lutioApi } from "../lib/platform";
import type { NavTab, RecoveryInfo } from "../types/domain";

export interface ToastItem {
  id: number;
  kind: "info" | "success" | "error";
  message: string;
}

interface AppContextValue {
  activeTab: NavTab;
  setActiveTab: (tab: NavTab) => void;
  online: boolean;
  runtime: "tauri-desktop" | "web-pwa";
  appVersion: string;
  recovery: RecoveryInfo | null;
  dismissRecovery: () => void;
  toasts: ToastItem[];
  notify: (message: string, kind?: ToastItem["kind"]) => void;
  dismissToast: (id: number) => void;
  confirmExternal: (url: string, requireConfirm: boolean) => Promise<void>;
}

const AppContext = createContext<AppContextValue | null>(null);
let nextToastId = 1;

export function AppStateProvider({ children }: { children: React.ReactNode }) {
  const [activeTab, setActiveTabState] = useState<NavTab>(() => {
    const params = new URLSearchParams(window.location.search);
    const q = params.get("tab") as NavTab | null;
    const valid: NavTab[] = [
      "home",
      "discover",
      "search",
      "youtube",
      "spotify",
      "soundcloud",
      "library",
      "history",
      "settings",
    ];
    return q && valid.includes(q) ? q : "home";
  });
  const [online, setOnline] = useState<boolean>(
    typeof navigator !== "undefined" ? navigator.onLine : true
  );
  const [runtime] = useState<"tauri-desktop" | "web-pwa">(
    isTauriRuntime() ? "tauri-desktop" : "web-pwa"
  );
  const [appVersion] = useState("0.1.0");
  const [recovery, setRecovery] = useState<RecoveryInfo | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);

  const dismissToast = useCallback((id: number) => {
    setToasts((prev) => prev.filter((item) => item.id !== id));
  }, []);

  const notify = useCallback((message: string, kind: ToastItem["kind"] = "info") => {
    const id = nextToastId++;
    setToasts((prev) => [...prev.slice(-3), { id, kind, message }]);
    window.setTimeout(() => {
      setToasts((prev) => prev.filter((item) => item.id !== id));
    }, 4500);
  }, []);

  const setActiveTab = useCallback((tab: NavTab) => {
    setActiveTabState(tab);
    try {
      window.localStorage.setItem("lutio:last_tab", tab);
    } catch {
      // Ignore storage quota failures
    }
  }, []);

  useEffect(() => {
    const onOnline = () => setOnline(true);
    const onOffline = () => setOnline(false);
    window.addEventListener("online", onOnline);
    window.addEventListener("offline", onOffline);
    return () => {
      window.removeEventListener("online", onOnline);
      window.removeEventListener("offline", onOffline);
    };
  }, []);

  useEffect(() => {
    let active = true;
    void lutioApi
      .getBootstrapInfo()
      .then((info) => {
        if (!active) return;
        if (info.recovery.recovered) {
          setRecovery(info.recovery);
        }
        const params = new URLSearchParams(window.location.search);
        if (!params.get("tab")) {
          const sp = info.preferences.startup_page;
          if (sp === "last_visited") {
            const last = window.localStorage.getItem("lutio:last_tab") as NavTab | null;
            if (last) setActiveTabState(last);
          } else if (sp === "discover" || sp === "search" || sp === "library") {
            setActiveTabState(sp);
          }
        }
      })
      .catch(() => {
        // Bootstrap fallback handled quietly
      });
    return () => {
      active = false;
    };
  }, []);

  const confirmExternal = useCallback(
    async (url: string, requireConfirm: boolean) => {
      if (requireConfirm) {
        const ok = window.confirm(`Open external official link in your browser?\n\n${url}`);
        if (!ok) return;
      }
      try {
        await lutioApi.openExternalUrl(url);
      } catch (err) {
        notify(err instanceof Error ? err.message : "Failed opening external URL.", "error");
      }
    },
    [notify]
  );

  return (
    <AppContext.Provider
      value={{
        activeTab,
        setActiveTab,
        online,
        runtime,
        appVersion,
        recovery,
        dismissRecovery: () => setRecovery(null),
        toasts,
        notify,
        dismissToast,
        confirmExternal,
      }}
    >
      {children}
    </AppContext.Provider>
  );
}

export function useAppState(): AppContextValue {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error("useAppState must be used inside AppStateProvider");
  return ctx;
}
