// Tracks whether Auto-Search is on and counts down to the backend scheduler's next search.
// The scheduler owns the schedule; the countdown only follows its reported next_scrape time.

import { useState, useEffect } from "react";

export function useDashboardAutoRefresh(nextScrape: string | null) {
  const [autoRefreshEnabled, setAutoRefreshEnabled] = useState(false);
  // countdownTick forces re-renders to update countdown display - value is intentionally unused
  const [, setCountdownTick] = useState(0);

  const nextScrapeMs = nextScrape ? Date.parse(nextScrape) : Number.NaN;
  const nextRefreshMs =
    autoRefreshEnabled && Number.isFinite(nextScrapeMs) ? nextScrapeMs : null;

  // Countdown display update effect - refreshes every second while a next search is known
  useEffect(() => {
    if (nextRefreshMs === null) return;

    const tickInterval = setInterval(() => {
      setCountdownTick((t) => t + 1);
    }, 1000);

    return () => clearInterval(tickInterval);
  }, [nextRefreshMs]);

  const formatTimeUntil = (date: Date) => {
    const now = Date.now();
    const diff = date.getTime() - now;
    if (diff <= 0) return "now";

    const minutes = Math.floor(diff / 60000);
    const seconds = Math.floor((diff % 60000) / 1000);

    if (minutes >= 60) {
      const hours = Math.floor(minutes / 60);
      const mins = minutes % 60;
      return `${hours}h ${mins}m`;
    }
    if (minutes > 0) {
      return `${minutes}m ${seconds}s`;
    }
    return `${seconds}s`;
  };

  return {
    autoRefreshEnabled,
    setAutoRefreshEnabled,
    nextRefreshTime: nextRefreshMs === null ? null : new Date(nextRefreshMs),
    formatTimeUntil,
  };
}
