/** Supplies shared notification preference fixtures for focused tests. */

import type { NotificationPreferences } from "../../../shared/notificationPreferences";

export const DEFAULT_PREFS: NotificationPreferences = {
  linkedin: { enabled: false, minScoreThreshold: 70 },
  indeed: { enabled: true, minScoreThreshold: 70 },
  greenhouse: { enabled: true, minScoreThreshold: 80 },
  lever: { enabled: true, minScoreThreshold: 80 },
  jobswithgpt: { enabled: true, minScoreThreshold: 75 },
  global: {
    enabled: true,
    quietHoursStart: "22:00",
    quietHoursEnd: "08:00",
    quietHoursEnabled: false,
  },
  advancedFilters: {
    includeKeywords: [],
    excludeKeywords: [],
    minSalary: null,
    remoteOnly: false,
    includedCompanies: [],
    excludedCompanies: [],
  },
};
