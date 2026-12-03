/** Verifies browser-development notification-preference mock commands. */

import { beforeEach, describe, expect, it } from "vitest";
import { mockInvoke, resetMockData } from "../../mocks/handlers";
import {
  handleMockNotificationCommand,
} from "./notificationCommands";
import type { NotificationPreferences } from "../../../shared/notificationPreferences";

const notificationPreferencesInput: NotificationPreferences = {
  linkedin: { enabled: false, minScoreThreshold: 70 },
  indeed: { enabled: false, minScoreThreshold: 85 },
  greenhouse: { enabled: true, minScoreThreshold: 80 },
  lever: { enabled: true, minScoreThreshold: 80 },
  jobswithgpt: { enabled: true, minScoreThreshold: 75 },
  global: {
    enabled: true,
    quietHoursStart: "21:00",
    quietHoursEnd: "07:00",
    quietHoursEnabled: true,
  },
  advancedFilters: {
    includeKeywords: ["Support"],
    excludeKeywords: ["Contract"],
    minSalary: 55000,
    remoteOnly: true,
    includedCompanies: ["CareBridge Health"],
    excludedCompanies: ["Legacy Staffing"],
  },
};

describe("Settings notification-preference mock commands", () => {
  beforeEach(() => {
    resetMockData();
  });

  it("stores notification preferences with the backend command names", async () => {
    const defaults = await mockInvoke<NotificationPreferences>(
      "get_notification_preferences",
    );

    expect(defaults.indeed).toEqual({
      enabled: true,
      minScoreThreshold: 70,
    });
    expect(defaults.linkedin).toEqual({
      enabled: false,
      minScoreThreshold: 70,
    });

    await mockInvoke<void>("save_notification_preferences", {
      prefs: notificationPreferencesInput,
    });

    expect(
      await mockInvoke<NotificationPreferences>("get_notification_preferences"),
    ).toEqual(notificationPreferencesInput);
  });

  it("rejects commands owned by another feature", () => {
    const state = { notificationPreferences: null };

    expect(
      handleMockNotificationCommand("list_saved_searches", undefined, state),
    ).toMatchObject({ handled: false, shouldSave: false, state });
  });
});
