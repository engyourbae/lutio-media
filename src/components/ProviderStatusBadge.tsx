import type { ConnectionStatus } from "../types/domain";

const STATUS_STYLE: Record<ConnectionStatus, { label: string; dot: string; cls: string }> = {
  available: {
    label: "Available",
    dot: "bg-emerald-400",
    cls: "border-emerald-500/30 bg-emerald-500/10 text-emerald-300",
  },
  connected: {
    label: "Connected",
    dot: "bg-emerald-300",
    cls: "border-emerald-400/40 bg-emerald-500/15 text-emerald-200",
  },
  not_configured: {
    label: "Not configured",
    dot: "bg-amber-400",
    cls: "border-amber-500/30 bg-amber-500/10 text-amber-200",
  },
  auth_expired: {
    label: "Auth expired",
    dot: "bg-orange-400",
    cls: "border-orange-500/30 bg-orange-500/10 text-orange-200",
  },
  temporarily_unavailable: {
    label: "Unavailable",
    dot: "bg-rose-400",
    cls: "border-rose-500/30 bg-rose-500/10 text-rose-200",
  },
  unsupported: {
    label: "Unsupported",
    dot: "bg-zinc-400",
    cls: "border-zinc-600 bg-zinc-700/20 text-zinc-300",
  },
};

export function ProviderStatusBadge({ status }: { status: ConnectionStatus }) {
  const cfg = STATUS_STYLE[status];
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs font-medium ${cfg.cls}`}
    >
      <span className={`h-1.5 w-1.5 rounded-full ${cfg.dot}`} />
      {cfg.label}
    </span>
  );
}
