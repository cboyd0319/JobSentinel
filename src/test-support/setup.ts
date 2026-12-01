import "@testing-library/jest-dom";
import { vi } from "vitest";

// Mock Tauri API
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

vi.mock("@tauri-apps/plugin-notification", () => ({
  sendNotification: vi.fn(),
  requestPermission: vi.fn().mockResolvedValue("granted"),
  isPermissionGranted: vi.fn().mockResolvedValue(true),
}));

// The development mock facade waits a random 100 to 300 ms of real time per
// command when no delay control is set. Tests keep every other control path
// (explicit delays, failures, response overrides) and only skip that default
// wait. A pinned Math.random marks the default; if the default formula
// changes, the sentinel stops matching and the real delay returns.
const DEFAULT_DELAY_SENTINEL = 0.123456789;
vi.mock("../dev-runtime/mocks/invokeControls", async (importOriginal) => {
  const actual =
    await importOriginal<typeof import("../dev-runtime/mocks/invokeControls")>();
  return {
    ...actual,
    readMockInvokeControl: (command: string) => {
      const realRandom = Math.random;
      Math.random = () => DEFAULT_DELAY_SENTINEL;
      try {
        const control = actual.readMockInvokeControl(command);
        return control.delayMs === 100 + DEFAULT_DELAY_SENTINEL * 200
          ? { ...control, delayMs: 0 }
          : control;
      } finally {
        Math.random = realRandom;
      }
    },
  };
});

// Files that opt into the node environment have no DOM globals to stub.
if (typeof window !== "undefined") {
  // Mock matchMedia for theme tests
  Object.defineProperty(window, "matchMedia", {
    writable: true,
    value: vi.fn().mockImplementation((query) => ({
      matches: false,
      media: query,
      onchange: null,
      addListener: vi.fn(),
      removeListener: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      dispatchEvent: vi.fn(),
    })),
  });

  // Mock localStorage with browser-like storage while preserving spy calls.
  const localStorageValues = new Map<string, string>();
  const localStorageMock = {
    getItem: vi.fn((key: string) => localStorageValues.get(key) ?? null),
    setItem: vi.fn((key: string, value: string) => {
      localStorageValues.set(key, String(value));
    }),
    removeItem: vi.fn((key: string) => {
      localStorageValues.delete(key);
    }),
    clear: vi.fn(() => {
      localStorageValues.clear();
    }),
  };
  Object.defineProperty(window, "localStorage", {
    value: localStorageMock,
  });

  // Mock scrollIntoView for dropdown tests
  Element.prototype.scrollIntoView = vi.fn();
}
