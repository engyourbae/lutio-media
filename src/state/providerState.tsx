import React, { createContext, useCallback, useContext, useEffect, useState } from "react";
import { lutioApi } from "../lib/platform";
import type { ProviderDescriptor, ProviderHealth, ProviderId } from "../types/domain";

interface ProviderContextValue {
  providers: ProviderDescriptor[];
  healthMap: Partial<Record<ProviderId, ProviderHealth>>;
  checkingHealth: boolean;
  refreshProviders: () => Promise<void>;
  runHealthCheck: () => Promise<void>;
  configureCredential: (provider: ProviderId, secretValue: string) => Promise<ProviderDescriptor>;
}

const ProviderContext = createContext<ProviderContextValue | null>(null);

export function ProviderStateProvider({ children }: { children: React.ReactNode }) {
  const [providers, setProviders] = useState<ProviderDescriptor[]>([]);
  const [healthMap, setHealthMap] = useState<Partial<Record<ProviderId, ProviderHealth>>>({});
  const [checkingHealth, setCheckingHealth] = useState(false);

  const refreshProviders = useCallback(async () => {
    const list = await lutioApi.listProviders();
    setProviders(list);
  }, []);

  useEffect(() => {
    void refreshProviders().catch(() => {
      // Handled by empty provider state
    });
  }, [refreshProviders]);

  const runHealthCheck = useCallback(async () => {
    setCheckingHealth(true);
    try {
      const results = await lutioApi.checkProvidersHealth();
      const next: Partial<Record<ProviderId, ProviderHealth>> = {};
      for (const r of results) {
        next[r.provider] = r;
      }
      setHealthMap(next);
      await refreshProviders();
    } finally {
      setCheckingHealth(false);
    }
  }, [refreshProviders]);

  const configureCredential = useCallback(async (provider: ProviderId, secretValue: string) => {
    const updated = await lutioApi.configureProviderCredential(provider, secretValue);
    setProviders((prev) => prev.map((p) => (p.provider_id === provider ? updated : p)));
    return updated;
  }, []);

  return (
    <ProviderContext.Provider
      value={{
        providers,
        healthMap,
        checkingHealth,
        refreshProviders,
        runHealthCheck,
        configureCredential,
      }}
    >
      {children}
    </ProviderContext.Provider>
  );
}

export function useProviders(): ProviderContextValue {
  const ctx = useContext(ProviderContext);
  if (!ctx) throw new Error("useProviders must be used inside ProviderStateProvider");
  return ctx;
}
