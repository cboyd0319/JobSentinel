// Verifies Settings tabs only point aria-controls at the panel that is rendered.

import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { SettingsTabs } from "./SettingsTabs";

describe("SettingsTabs", () => {
  it("only links the active tab to its rendered panel", () => {
    render(<SettingsTabs activeTab="basic" onActiveTabChange={vi.fn()} />);

    expect(screen.getByRole("tab", { name: "Search Preferences" })).toHaveAttribute(
      "aria-controls",
      "basic-settings-panel",
    );
    expect(screen.getByRole("tab", { name: "Sources & Alerts" })).not.toHaveAttribute(
      "aria-controls",
    );
  });
});
