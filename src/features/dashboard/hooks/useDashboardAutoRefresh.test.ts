/** Verifies the dashboard countdown follows the scheduler's next_scrape and hides without one. */

import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useDashboardAutoRefresh } from "./useDashboardAutoRefresh";

const NOW = new Date("2026-09-11T12:00:00Z");

describe("useDashboardAutoRefresh", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(NOW);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("counts down to the scheduler's next run while Auto-Search is on", () => {
    const { result } = renderHook(() =>
      useDashboardAutoRefresh("2026-09-11T12:05:00Z"),
    );
    act(() => result.current.setAutoRefreshEnabled(true));

    const next = result.current.nextRefreshTime;
    expect(next?.toISOString()).toBe("2026-09-11T12:05:00.000Z");
    expect(result.current.formatTimeUntil(next!)).toBe("5m 0s");

    act(() => {
      vi.advanceTimersByTime(30_000);
    });
    expect(result.current.formatTimeUntil(result.current.nextRefreshTime!)).toBe("4m 30s");
  });

  it.each([
    ["no next run is scheduled", null, true],
    ["the next run is unreadable", "not a date", true],
    ["Auto-Search is off", "2026-09-11T12:05:00Z", false],
  ])("shows no countdown when %s", (_case, nextScrape, enabled) => {
    const { result } = renderHook(() => useDashboardAutoRefresh(nextScrape));
    act(() => result.current.setAutoRefreshEnabled(enabled));

    expect(result.current.nextRefreshTime).toBeNull();
  });

  it("follows a new next run after a search completes", () => {
    const { result, rerender } = renderHook(
      ({ nextScrape }) => useDashboardAutoRefresh(nextScrape),
      { initialProps: { nextScrape: null as string | null } },
    );
    act(() => result.current.setAutoRefreshEnabled(true));
    expect(result.current.nextRefreshTime).toBeNull();

    rerender({ nextScrape: "2026-09-11T12:30:00Z" });

    expect(result.current.nextRefreshTime?.toISOString()).toBe("2026-09-11T12:30:00.000Z");
  });
});
