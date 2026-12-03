/** Verifies support-report copying, safe failure, and native command routing. */

import { act, renderHook, waitFor } from "@testing-library/react";
import { useFeedback } from "./useFeedback";
import { invoke } from "@tauri-apps/api/core";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  getConfigSummary,
  getDebugLog,
  getSystemInfo,
  openGitHubIssue,
  revealSavedFeedbackFile,
  saveFeedbackReport,
} from "./feedbackClient";
import {
  configSummary,
  systemInfo,
} from "./feedbackTestFixtures";

const mockInvoke = vi.mocked(invoke);

describe("feedback client", () => {
  beforeEach(() => {
    mockInvoke.mockReset();
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: { writeText: vi.fn().mockResolvedValue(undefined) },
    });
  });

  it("generates and saves feedback through registered commands", async () => {
    mockInvoke
      .mockResolvedValueOnce("sanitized report")
      .mockResolvedValueOnce("jobsentinel-feedback.txt")
      .mockResolvedValueOnce({
        fileName: "jobsentinel-feedback.txt",
        revealToken: "feedback-token",
      });

    await expect(
      saveFeedbackReport("bug", "Crash after search", true),
    ).resolves.toEqual({
      fileName: "jobsentinel-feedback.txt",
      revealToken: "feedback-token",
    });
    expect(mockInvoke).toHaveBeenNthCalledWith(1, "generate_feedback_report", {
      category: "bug",
      description: "Crash after search",
      includeDebugInfo: true,
    });
    expect(mockInvoke).toHaveBeenNthCalledWith(3, "save_feedback_file", {
      content: "sanitized report",
      suggestedFilename: "jobsentinel-feedback.txt",
    });
  });

  it("loads safe system and configuration summaries", async () => {
    mockInvoke
      .mockResolvedValueOnce(systemInfo)
      .mockResolvedValueOnce(configSummary);

    await expect(getSystemInfo()).resolves.toEqual(systemInfo);
    await expect(getConfigSummary()).resolves.toEqual(configSummary);
    expect(mockInvoke).toHaveBeenNthCalledWith(1, "get_system_info");
    expect(mockInvoke).toHaveBeenNthCalledWith(2, "get_config_summary");
  });

  it("normalizes debug events returned by the backend", async () => {
    mockInvoke.mockResolvedValueOnce([
      {
        timestamp: "2026-05-19T20:15:00Z",
        event: { type: "CommandInvoked", command: "search_jobs", success: true },
      },
    ]);

    await expect(getDebugLog()).resolves.toEqual([
      {
        time: "2026-05-19T20:15:00Z",
        event: "CommandInvoked",
        details: { command: "search_jobs", success: true },
      },
    ]);
  });

  it("copies backend-redacted issue details before opening GitHub", async () => {
    mockInvoke
      .mockResolvedValueOnce("backend sanitized issue report")
      .mockResolvedValueOnce(undefined);

    await openGitHubIssue(
      "feature",
      "Add filter presets for jane@example.com",
      "debug info",
    );

    expect(mockInvoke).toHaveBeenNthCalledWith(1, "sanitize_feedback_text", {
      content: expect.stringContaining("Add filter presets for jane@example.com"),
    });
    expect(navigator.clipboard.writeText).toHaveBeenCalledWith(
      "backend sanitized issue report",
    );
    expect(mockInvoke).toHaveBeenNthCalledWith(2, "open_github_issues", {
      template: "feature",
    });
  });

  it("uses backend redaction for the user's issue narrative", async () => {
    mockInvoke
      .mockResolvedValueOnce("WHAT YOU WROTE\n[JOB_SEARCH_DETAIL_REDACTED]")
      .mockResolvedValueOnce(undefined);

    await openGitHubIssue(
      "bug",
      'Issue while applying to "Acme Health" for care manager role',
      null,
    );

    expect(navigator.clipboard.writeText).toHaveBeenCalledWith(
      "WHAT YOU WROTE\n[JOB_SEARCH_DETAIL_REDACTED]",
    );
  });

  it.each(["sanitizer", "clipboard"])("does not certify a safe clipboard after %s failure", async (failure) => {
    if (failure === "sanitizer") mockInvoke.mockRejectedValueOnce(new Error("sanitizer failed"));
    else {
      mockInvoke.mockResolvedValueOnce("safe issue report");
      vi.mocked(navigator.clipboard.writeText).mockRejectedValueOnce(new Error("clipboard denied"));
    }
    await expect(openGitHubIssue("bug", "Crash after search", "debug info")).rejects.toThrow();
    expect(mockInvoke).not.toHaveBeenCalledWith("open_github_issues", expect.anything());
    mockInvoke.mockImplementation(async (command) => {
      if (command === "get_system_info") return systemInfo;
      if (command === "get_config_summary") return configSummary;
      if (command === "get_debug_log_events") return [];
      if (command === "sanitize_feedback_text" && failure === "sanitizer") throw new Error("sanitizer failed");
      return "safe report";
    });
    if (failure === "clipboard") vi.mocked(navigator.clipboard.writeText).mockRejectedValueOnce(new Error("clipboard denied"));
    const { result } = renderHook(() => useFeedback());
    await waitFor(() => expect(result.current.loading).toBe(false));
    act(() => {
      result.current.setCategory("bug");
      result.current.setDescription("Crash after search");
      result.current.setStep("submit");
    });
    await act(async () => { await result.current.submitViaGitHub(); });
    expect(result.current.step).toBe("submit");
    expect(result.current.submittedVia).toBeNull();
    expect(result.current.error).toMatch(/Save a safe support report instead/);
    expect(mockInvoke).not.toHaveBeenCalledWith("open_github_issues", expect.anything());

  });

  it("reports a debug data load failure once, from the preview, not as a form error", async () => {
    mockInvoke.mockRejectedValue(new Error("debug data unavailable"));
    const { result } = renderHook(() => useFeedback());

    await waitFor(() => expect(result.current.loading).toBe(false));

    expect(result.current.systemInfo).toBeNull();
    expect(result.current.error).toBeNull();
  });

  it("points a failed report save at options the modal actually offers", async () => {
    mockInvoke.mockImplementation(async (command) => {
      if (command === "get_system_info") return systemInfo;
      if (command === "get_config_summary") return configSummary;
      if (command === "get_debug_log_events") return [];
      throw new Error("save failed");
    });
    const { result } = renderHook(() => useFeedback());
    await waitFor(() => expect(result.current.loading).toBe(false));
    act(() => {
      result.current.setCategory("bug");
      result.current.setDescription("Crash after search");
    });

    await act(async () => { await result.current.submitViaLocalReport(); });

    expect(result.current.error).toMatch(/Open Online Help Page/);
    expect(result.current.error).not.toMatch(/Copy the report/);
  });

  it("reveals a saved feedback file through an opaque token", async () => {
    mockInvoke.mockResolvedValueOnce(undefined);

    await revealSavedFeedbackFile("feedback-token");

    expect(mockInvoke).toHaveBeenCalledWith("reveal_saved_feedback_file", {
      revealToken: "feedback-token",
    });
  });
});
