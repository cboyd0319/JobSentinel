// Tests the relative "last used" wording for saved screening answers.
import { describe, expect, it } from "vitest";
import { formatRelativeTime } from "./screeningAnswersModel";

const now = new Date("2026-06-15T12:00:00Z");
const daysAgo = (days: number) => new Date(now.getTime() - days * 86_400_000).toISOString();

describe("formatRelativeTime", () => {
  it("uses singular units for one week, month and year", () => {
    expect(formatRelativeTime(daysAgo(7), now)).toBe("1 week ago");
    expect(formatRelativeTime(daysAgo(30), now)).toBe("1 month ago");
    expect(formatRelativeTime(daysAgo(365), now)).toBe("1 year ago");
  });

  it("keeps plural units and day labels", () => {
    expect(formatRelativeTime(daysAgo(0), now)).toBe("today");
    expect(formatRelativeTime(daysAgo(1), now)).toBe("yesterday");
    expect(formatRelativeTime(daysAgo(3), now)).toBe("3 days ago");
    expect(formatRelativeTime(daysAgo(14), now)).toBe("2 weeks ago");
    expect(formatRelativeTime(daysAgo(60), now)).toBe("2 months ago");
  });

  it("reads a future date as today instead of negative days", () => {
    expect(formatRelativeTime(daysAgo(-3), now)).toBe("today");
  });
});
