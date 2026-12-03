// Verifies dashboard search history loading and the local history cap.

import { describe, it, expect, vi, beforeEach } from "vitest";
import { act, renderHook, waitFor } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import { useDashboardSearch } from "./useDashboardSearch";

vi.mock("../../../shared/errorReporting/logger", () => ({
  logError: vi.fn(),
}));

const mockInvoke = vi.mocked(invoke);

describe("useDashboardSearch", () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  it("loads search history with the backend limit argument", async () => {
    mockInvoke.mockResolvedValueOnce(["remote customer support"]);

    const { result } = renderHook(() => useDashboardSearch());

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith("get_search_history", { limit: 20 });
    });

    await waitFor(() => {
      expect(result.current.searchHistory).toEqual(["remote customer support"]);
    });
  });

  it("keeps local search history to the same 20 entries the backend returns", async () => {
    const stored = Array.from({ length: 20 }, (_, index) => `query ${index}`);
    mockInvoke.mockResolvedValueOnce(stored).mockResolvedValue(undefined);

    const { result } = renderHook(() => useDashboardSearch());
    await waitFor(() => {
      expect(result.current.searchHistory).toHaveLength(20);
    });

    await act(async () => {
      await result.current.addToSearchHistory("new query");
    });

    expect(result.current.searchHistory).toEqual(["new query", ...stored.slice(0, 19)]);
  });
});
