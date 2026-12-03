// Verifies technical errors translate into safe, user-friendly messages.

import { describe, it, expect } from "vitest";
import { getUserFriendlyError } from "./messages";

describe("messages", () => {
  describe("getUserFriendlyError", () => {
    it("handles network errors", () => {
      const result = getUserFriendlyError(new Error("network timeout"));
      expect(result.title).toBe("Connection Problem");
      expect(result.message).toContain("connect");
    });

    it("preserves outside AI do-not-retry recovery guidance", () => {
      const result = getUserFriendlyError(
        new Error(
          "The Outside AI outcome is unknown. Open Settings > Outside AI to check durable activity. Do not retry this request.",
        ),
      );

      expect(result.title).toBe("Outside AI Outcome Unknown");
      expect(result.message).toContain("Do not retry");
      expect(result.action).toContain("Settings > Outside AI");
      expect(result.action).toContain("durable activity");
    });

    it("handles rate limit errors", () => {
      const result = getUserFriendlyError(new Error("429 Too Many Requests"));
      expect(result.title).toBe("Job Board Asked JobSentinel to Slow Down");
      expect(result.action).toContain("check this site less often");
      expect(`${result.title} ${result.message} ${result.action}`).not.toMatch(/request|delay/i);
    });

    it("uses safe support report guidance when a saved page is gone", () => {
      const result = getUserFriendlyError(new Error("404 not found"));
      const copy = `${result.title} ${result.message} ${result.action}`;

      expect(result.title).toBe("Page Not Found");
      expect(result.action).toContain("Check the job list again");
      expect(result.action).toContain("safe support report");
      expect(copy).not.toMatch(/try refreshing/i);
    });

    it("handles database locked errors", () => {
      const result = getUserFriendlyError(new Error("database is locked"));
      expect(result.title).toBe("Local Data Busy");
      expect(result.action).toContain("safe support report");
      expect(result.action).toContain("closing and reopening JobSentinel");
      expect(result.action).not.toMatch(/restart the app/i);
    });

    it("uses plain human-check copy for site challenges", () => {
      const result = getUserFriendlyError(new Error("captcha cloudflare bot detection"));

      expect(result.title).toBe("Site Asked for a Human Check");
      expect(result.message).toContain("extra human check");
      expect(result.action).toContain("Open the site yourself");
      expect(`${result.title} ${result.message} ${result.action}`).not.toMatch(/bot/i);
    });

    it("uses plain-language copy for common technical failures", () => {
      const userCopy = [
        getUserFriendlyError(new Error("401 unauthorized api key rejected")),
        getUserFriendlyError(new Error("database is locked")),
        getUserFriendlyError(new Error("foreign key constraint failed")),
        getUserFriendlyError(new Error("invalid email")),
        getUserFriendlyError(new Error("permission denied")),
        getUserFriendlyError(new Error("api quota exceeded")),
        getUserFriendlyError(new Error("slack webhook failed")),
        getUserFriendlyError(new Error("smtp error")),
        getUserFriendlyError(new Error("openai model error")),
        getUserFriendlyError(new Error("resume parsing failed")),
        getUserFriendlyError(new Error("context length exceeded")),
        getUserFriendlyError(new Error("config missing")),
        getUserFriendlyError(new Error("config invalid")),
        getUserFriendlyError(new Error("scraper disabled")),
        getUserFriendlyError(new Error("parse failed")),
        getUserFriendlyError(new Error("reminder failed")),
      ].flatMap((result) => [result.title, result.message, result.action ?? ""]);

      expect(userCopy.join("\n")).not.toMatch(
        /API key|API Limit|job board's API|Database Busy|database|Database Corruption|Data Relationship|Invalid Email|Permission Denied|Resume Parsing|Document Too Large|processing|webhook URL|configured channel|SMTP credentials|special API access|Configuration|configuration file|app config|disabled|More Settings|View Job Sources|Website Format Changed|notification settings/i,
      );
    });

    it("uses plain recovery for job source and page format problems", () => {
      const sourceOff = getUserFriendlyError(new Error("scraper disabled"));
      const pageChanged = getUserFriendlyError(new Error("parse failed"));

      expect(sourceOff.title).toBe("Job Source Turned Off");
      expect(sourceOff.message).toContain("turned off");
      expect(sourceOff.action).toContain("turn this job source on");
      expect(`${sourceOff.title} ${sourceOff.message} ${sourceOff.action}`).not.toMatch(
        /disabled|More Settings|View Job Sources/i,
      );
      expect(pageChanged.title).toBe("Job Website Changed");
      expect(pageChanged.message).toContain("changed how its page is organized");
      expect(`${pageChanged.title} ${pageChanged.message} ${pageChanged.action}`).not.toMatch(
        /selector|Website Format Changed/i,
      );
    });

    it("uses plain recovery for alert and certificate problems", () => {
      const certificate = getUserFriendlyError(new Error("ssl certificate expired"));
      const date = getUserFriendlyError(new Error("time invalid"));
      const alertChannel = getUserFriendlyError(new Error("slack webhook failed"));
      const reminder = getUserFriendlyError(new Error("reminder failed"));

      expect(certificate.title).toBe("Security Certificate Problem");
      expect(certificate.title).not.toContain("Issue");
      expect(certificate.action).toContain("computer date and time");
      expect(certificate.action).not.toContain("system date and time");
      expect(date.action).toContain("computer date and time");
      expect(date.action).not.toContain("system date and time");
      expect(alertChannel.action).toContain("choose that alert channel");
      expect(alertChannel.action).not.toContain("More Settings");
      expect(reminder.action).toContain("alert settings");
      expect(reminder.action).not.toContain("notification settings");
    });

    it("gives persistent shared recovery paths a safe support report fallback", () => {
      const persistentErrors = [
        "network timeout",
        "DNS lookup failed",
        "ssl certificate expired",
        "503 service unavailable",
        "403 forbidden",
        "foreign key reference failed",
        "disk space full",
        "cloudflare human check",
        "permission denied",
        "smtp error",
        "reminder failed",
        "openai model error",
      ];

      for (const message of persistentErrors) {
        const result = getUserFriendlyError(new Error(message));

        expect(result.action, message).toContain("safe support report");
      }
    });

    it("keeps resume review errors local-first and non-service-framed", () => {
      const missingResume = getUserFriendlyError(new Error("resume not found"));
      const parsingProblem = getUserFriendlyError(new Error("resume parsing failed"));
      const reviewProblem = getUserFriendlyError(new Error("openai model error"));

      expect(missingResume.title).toBe("Resume Not Found");
      expect(missingResume.message).toContain("added");
      expect(missingResume.action).toContain("Add your resume");
      expect(parsingProblem.title).toBe("Resume Could Not Be Read");
      expect(parsingProblem.message).toContain("resume");
      expect(parsingProblem.action).toContain("Markdown");
      expect(reviewProblem.title).toBe("Resume Review Problem");
      expect(reviewProblem.message).toContain("resume review");
      expect(reviewProblem.action).toContain("review tool you connected");
      expect(
        [
          missingResume.title,
          missingResume.message,
          missingResume.action,
          parsingProblem.title,
          parsingProblem.message,
          parsingProblem.action,
          reviewProblem.title,
          reviewProblem.message,
          reviewProblem.action,
        ].join("\n"),
      ).not.toMatch(/upload|analysis service|service had a problem|Job Website Changed/i);
    });

    it("handles missing required field errors", () => {
      const result = getUserFriendlyError(new Error("required field missing"));
      expect(result.title).toBe("Add missing details");
      expect(result.action).toContain("highlighted details");
    });

    it("handles unknown errors with generic message", () => {
      const result = getUserFriendlyError(new Error("some random error"));
      expect(result.title).toBeDefined();
      expect(result.message).toBeDefined();
      expect(result.action).toContain("safe support report");
    });

    it("redacts private values from technical error details", () => {
      const result = getUserFriendlyError({
        message:
          "unexpected token=secret123 for private@example.test at resume=private-file",
      });

      expect(result.technical).toContain("[TOKEN]");
      expect(result.technical).toContain("[EMAIL]");
      expect(result.technical).toContain("resume=[REDACTED]");
      expect(result.technical).not.toContain("secret123");
      expect(result.technical).not.toContain("private@example.test");
      expect(result.technical).not.toContain("resume=private-file");
    });

    it("handles string errors", () => {
      const result = getUserFriendlyError("string error message");
      expect(result).toBeDefined();
      expect(result.title).toBeDefined();
    });

    it("handles null/undefined errors", () => {
      const result = getUserFriendlyError(null);
      expect(result.title).toBeDefined();
      expect(result.message).toBeDefined();
    });
  });
});
