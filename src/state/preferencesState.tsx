import React, { createContext, useCallback, useContext, useEffect, useState } from "react";
import { lutioApi } from "../lib/platform";
import {
  DEFAULT_DISCLOSURE,
  DEFAULT_PREFERENCES,
  type AdPrivacyDisclosure,
  type AppPreferences,
} from "../types/domain";

interface PreferencesContextValue {
  preferences: AppPreferences;
  disclosure: AdPrivacyDisclosure;
  updatePreferences: (next: AppPreferences) => Promise<void>;
  exportSettingsJson: () => Promise<string>;
  importSettingsJson: (raw: string) => Promise<AppPreferences>;
}

const PreferencesContext = createContext<PreferencesContextValue | null>(null);

export function PreferencesProvider({ children }: { children: React.ReactNode }) {
  const [preferences, setPreferences] = useState<AppPreferences>(DEFAULT_PREFERENCES);
  const [disclosure, setDisclosure] = useState<AdPrivacyDisclosure>(DEFAULT_DISCLOSURE);

  useEffect(() => {
    let active = true;
    void lutioApi
      .getBootstrapInfo()
      .then((info) => {
        if (!active) return;
        setPreferences(info.preferences);
        setDisclosure(info.disclosure);
      })
      .catch(() => {
        // Keep defaults
      });
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    document.documentElement.setAttribute("data-accent", preferences.accent);
    document.documentElement.lang = preferences.language;
    document.body.classList.toggle("theme-midnight", preferences.theme === "midnight");
    document.body.classList.toggle("reduced-motion", preferences.reduced_motion);
  }, [preferences.accent, preferences.language, preferences.reduced_motion, preferences.theme]);

  const updatePreferences = useCallback(async (next: AppPreferences) => {
    const saved = await lutioApi.updatePreferences(next);
    setPreferences(saved);
  }, []);

  const exportSettingsJson = useCallback(async () => {
    const payload = await lutioApi.exportSettings();
    return JSON.stringify(payload, null, 2);
  }, []);

  const importSettingsJson = useCallback(async (raw: string) => {
    const imported = await lutioApi.importSettings(raw);
    setPreferences(imported);
    return imported;
  }, []);

  return (
    <PreferencesContext.Provider
      value={{
        preferences,
        disclosure,
        updatePreferences,
        exportSettingsJson,
        importSettingsJson,
      }}
    >
      {children}
    </PreferencesContext.Provider>
  );
}

export function usePreferences(): PreferencesContextValue {
  const ctx = useContext(PreferencesContext);
  if (!ctx) throw new Error("usePreferences must be used inside PreferencesProvider");
  return ctx;
}
