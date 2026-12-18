import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { DisclosureBanner } from "../components/DisclosureBanner";
import { ProviderStatusBadge } from "../components/ProviderStatusBadge";
import { PreferencesProvider } from "../state/preferencesState";

describe("UI components", () => {
  it("renders honest connection status badges", () => {
    render(<ProviderStatusBadge status="not_configured" />);
    expect(screen.getByText("Not configured")).toBeInTheDocument();

    render(<ProviderStatusBadge status="auth_expired" />);
    expect(screen.getByText("Auth expired")).toBeInTheDocument();
  });

  it("displays transparent ad & privacy disclosure", () => {
    render(
      <PreferencesProvider>
        <DisclosureBanner />
      </PreferencesProvider>
    );
    expect(screen.getByText(/zero advertisements of its own/i)).toBeInTheDocument();
  });
});
