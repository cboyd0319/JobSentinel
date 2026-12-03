// Reloads the dashboard from local data on the Auto-Search interval; the backend scheduler runs the searches.
// Also owns stale delivery suppression and the countdown display.

import { useState, useEffect, useRef } from "react";
import type { Job, Statistics, ScrapingStatus } from "../types";
import { useToast } from "../../../shared/toast/useToast";
import {
  notifyScrapingComplete,
  selectNotificationCandidates,
} from "../notifications";
import { safeInvoke, invalidateCacheByCommand } from "../../../platform/tauri";

interface AutoRefreshHookProps {
  searching: boolean;
  showSettings: boolean;
  jobs: Job[];
  statistics: Statistics;
  onDataUpdate: (data: {
    jobs: Job[];
    stats: Statistics;
    status: ScrapingStatus;
  }) => void;
}

export function useDashboardAutoRefresh({
  searching,
  showSettings,
  jobs,
  statistics,
  onDataUpdate,
}: AutoRefreshHookProps) {
  const [autoRefreshEnabled, setAutoRefreshEnabled] = useState(false);
  const [autoRefreshInterval, setAutoRefreshInterval] = useState(30); // minutes
  const [nextRefreshTime, setNextRefreshTime] = useState<Date | null>(null);
  // countdownTick forces re-renders to update countdown display - value is intentionally unused
  const [, setCountdownTick] = useState(0);
  const [consecutiveFailures, setConsecutiveFailures] = useState(0);
  const { success: toastSuccess, warning: toastWarning } = useToast();

  // Use ref to access current statistics value in interval callback (avoid stale closure)
  const statisticsRef = useRef(statistics);
  const jobsRef = useRef(jobs);
  useEffect(() => {
    statisticsRef.current = statistics;
  }, [statistics]);
  useEffect(() => {
    jobsRef.current = jobs;
  }, [jobs]);

  // Countdown display update effect - refreshes every second when auto-refresh is enabled
  useEffect(() => {
    if (!autoRefreshEnabled || !nextRefreshTime) return;

    const tickInterval = setInterval(() => {
      setCountdownTick((t) => t + 1);
    }, 1000);

    return () => clearInterval(tickInterval);
  }, [autoRefreshEnabled, nextRefreshTime]);

  // Auto-refresh effect - runs at configured interval when enabled
  useEffect(() => {
    if (!autoRefreshEnabled || searching) {
      setNextRefreshTime(null);
      return;
    }

    const intervalMs = autoRefreshInterval * 60 * 1000;

    // Set initial next refresh time
    setNextRefreshTime(new Date(Date.now() + intervalMs));
    let isCurrent = true;

    const performAutoRefresh = async () => {
      // Don't refresh if currently searching or settings modal is open
      if (searching || showSettings) {
        setNextRefreshTime(new Date(Date.now() + intervalMs));
        return;
      }

      try {
        // The background scheduler may have saved new jobs since the last load.
        invalidateCacheByCommand("get_recent_jobs");
        invalidateCacheByCommand("get_statistics");
        invalidateCacheByCommand("get_scraping_status");

        // Fetch fresh data
        const [jobsData, statsData, statusData] = await Promise.all([
          safeInvoke<Job[]>(
            "get_recent_jobs",
            { limit: 50 },
            { logContext: "Auto-refresh get jobs", silent: true },
          ),
          safeInvoke<Statistics>(
            "get_statistics",
            {},
            { logContext: "Auto-refresh get stats", silent: true },
          ),
          safeInvoke<ScrapingStatus>(
            "get_scraping_status",
            {},
            { logContext: "Auto-refresh get status", silent: true },
          ),
        ]);
        if (!isCurrent) return;

        onDataUpdate({
          jobs: jobsData,
          stats: statsData,
          status: statusData,
        });

        const notificationCandidates = selectNotificationCandidates(
          jobsRef.current,
          jobsData,
        );
        if (notificationCandidates.length > 0) {
          void notifyScrapingComplete(notificationCandidates);
        }

        // Check for new high matches - use ref to avoid stale closure
        const previousHighMatches = statisticsRef.current.high_matches;
        if (statsData.high_matches > previousHighMatches) {
          const newCount = statsData.high_matches - previousHighMatches;
          toastSuccess(
            "New matches found!",
            `${newCount} new high-match jobs`,
          );
        }
        setConsecutiveFailures(0);
      } catch {
        if (!isCurrent) return;
        setConsecutiveFailures((prev) => {
          const count = prev + 1;
          if (count === 3) {
            toastWarning(
              "Auto-refresh struggling",
              "JobSentinel couldn't reload your job list on schedule. Use Search Now to try again.",
            );
          }
          return count;
        });
      }

      // Schedule next refresh
      if (isCurrent) {
        setNextRefreshTime(new Date(Date.now() + intervalMs));
      }
    };

    const intervalId = setInterval(performAutoRefresh, intervalMs);

    return () => {
      isCurrent = false;
      clearInterval(intervalId);
      setNextRefreshTime(null);
    };
    // Removed statistics.high_matches from deps - now using ref to avoid stale closure
  }, [
    autoRefreshEnabled,
    autoRefreshInterval,
    searching,
    showSettings,
    toastSuccess,
    toastWarning,
    onDataUpdate,
  ]);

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
    autoRefreshInterval,
    setAutoRefreshInterval,
    nextRefreshTime,
    formatTimeUntil,
    consecutiveFailures,
  };
}
