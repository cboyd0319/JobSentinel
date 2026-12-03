// Verifies the saved details lock passphrase rules and that Enter never removes the passphrase lock.

import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { SettingsCredentialLockSection } from "./SettingsCredentialLockSection";

const mocks = vi.hoisted(() => ({
  disableCredentialPassphrase: vi.fn(),
  getCredentialUnlockStatus: vi.fn(),
  unlockCredentialVault: vi.fn(),
  toast: { error: vi.fn(), success: vi.fn(), warning: vi.fn() },
}));

vi.mock("./SettingsCredentials", () => ({
  disableCredentialPassphrase: mocks.disableCredentialPassphrase,
  enableCredentialPassphrase: vi.fn(),
  getCredentialUnlockStatus: mocks.getCredentialUnlockStatus,
  unlockCredentialVault: mocks.unlockCredentialVault,
}));

vi.mock("../../../shared/toast/useToast", () => ({
  useToast: () => mocks.toast,
}));

describe("SettingsCredentialLockSection", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("does not switch to the system lock when Enter is pressed while unlocked", async () => {
    mocks.getCredentialUnlockStatus.mockResolvedValue({
      mode: "passphrase",
      configured: true,
      unlocked: true,
    });
    const user = userEvent.setup();
    render(<SettingsCredentialLockSection />);

    await user.type(await screen.findByLabelText("Current passphrase"), "long passphrase{Enter}");

    expect(mocks.disableCredentialPassphrase).not.toHaveBeenCalled();
  });

  it("unlocks saved details when Enter is pressed while locked", async () => {
    mocks.getCredentialUnlockStatus.mockResolvedValue({
      mode: "passphrase",
      configured: true,
      unlocked: false,
    });
    mocks.unlockCredentialVault.mockResolvedValue(undefined);
    const user = userEvent.setup();
    render(<SettingsCredentialLockSection />);

    await user.type(await screen.findByLabelText("Current passphrase"), "long passphrase{Enter}");

    await waitFor(() => {
      expect(mocks.unlockCredentialVault).toHaveBeenCalledWith("long passphrase");
    });
    expect(mocks.disableCredentialPassphrase).not.toHaveBeenCalled();
  });

  it("counts only non-space characters toward the passphrase minimum like the backend", async () => {
    mocks.getCredentialUnlockStatus.mockResolvedValue({
      mode: "system",
      configured: false,
      unlocked: true,
    });
    const user = userEvent.setup();
    render(<SettingsCredentialLockSection />);

    await user.type(await screen.findByLabelText("New passphrase"), "abc def ghi jk");
    await user.type(screen.getByLabelText("Confirm passphrase"), "abc def ghi jk");

    expect(screen.getByText("Use at least 12 non-space characters.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Use Passphrase Lock" })).toBeDisabled();
  });
});
