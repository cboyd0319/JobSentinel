// Sends count-only desktop notifications for new dashboard matches, honoring saved desktop alert settings.

import { safeInvoke } from "../../platform/tauri";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "../../platform/tauri/notifications";
import { logError } from "../../shared/errorReporting/logger";
import {
  loadNotificationPreferencesAsync,
  shouldNotifyForJob,
} from "../../shared/notificationPreferences";
import type { Job } from "./types";

interface DesktopAlertConfig {
  alerts?: { desktop?: { enabled?: boolean; show_when_focused?: boolean } };
}

/**
 * Return whether notifications can be sent, asking for permission when it is not yet granted.
 */
async function hasNotificationPermission(): Promise<boolean> {
  try {
    let permissionGranted = await isPermissionGranted();

    if (!permissionGranted) {
      const permission = await requestPermission();
      permissionGranted = permission === "granted";
    }

    return permissionGranted;
  } catch {
    // Notifications not available (e.g., in development)
    return false;
  }
}

/**
 * Select jobs that are new or have a higher score than the prior snapshot.
 */
export function selectNotificationCandidates(
  previousJobs: readonly Job[],
  currentJobs: readonly Job[],
): Job[] {
  const previousScores = new Map(
    previousJobs.map((job) => [job.id, job.score ?? 0]),
  );

  return currentJobs.filter((job) => {
    if (!previousScores.has(job.id)) return true;
    return (job.score ?? 0) > (previousScores.get(job.id) ?? 0);
  });
}

/**
 * Send a count-only desktop notification for jobs allowed by saved alert rules.
 */
export async function notifyScrapingComplete(
  jobs: readonly Job[],
): Promise<void> {
  let matchingJobs: Job[];
  try {
    const [preferences, config] = await Promise.all([
      loadNotificationPreferencesAsync(),
      safeInvoke<DesktopAlertConfig | null>("get_config", {}, { silent: true }),
    ]);
    const desktop = config?.alerts?.desktop;
    if (desktop?.enabled === false) return;
    if (!desktop?.show_when_focused && document.hasFocus()) return;
    matchingJobs = jobs.filter(
      (job) =>
        job.score !== null &&
        shouldNotifyForJob(job.source, job.score, preferences, job),
    );
  } catch (error: unknown) {
    logError("Failed to load notification settings:", error);
    return;
  }

  if (matchingJobs.length === 0) return;

  const hasPermission = await hasNotificationPermission();
  if (!hasPermission) return;

  try {
    sendNotification({
      title: "JobSentinel update",
      body: `New matches are ready to review. ${matchingJobs.length} need attention.`,
    });
  } catch (error: unknown) {
    logError("Failed to send notification:", error);
  }
}
