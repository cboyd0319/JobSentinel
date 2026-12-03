// Verifies the compact posting-review indicator: severity, reasons, feedback, and accessibility.

import { describe, it, expect, vi, beforeEach } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { GhostIndicatorCompact } from "./GhostIndicator";

// Mock Tauri invoke
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

import { invoke } from "@tauri-apps/api/core";

const mockInvoke = vi.mocked(invoke);

async function hoverReviewIndicator() {
  const user = userEvent.setup();
  const indicator = screen.getByLabelText(/posting may need review/i);

  await user.hover(indicator);
  await waitFor(() => {
    expect(screen.getByRole("tooltip")).toBeInTheDocument();
  });

  return user;
}

describe("GhostIndicatorCompact", () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  describe("rendering", () => {
    it("does not render when ghostScore is null", () => {
      const { container } = render(
        <GhostIndicatorCompact ghostScore={null} ghostReasons={null} />
      );
      expect(container.firstChild).toBeNull();
    });

    it("does not render when ghostScore is below threshold", () => {
      const { container } = render(
        <GhostIndicatorCompact ghostScore={0.4} ghostReasons={null} />
      );
      expect(container.firstChild).toBeNull();
    });

    it("renders compact indicator when score is above threshold", () => {
      render(<GhostIndicatorCompact ghostScore={0.8} ghostReasons={null} />);
      const indicator = screen.getByLabelText(/posting may need review/i);
      expect(indicator).toBeInTheDocument();
      expect(indicator).toHaveClass("w-5", "h-5");
    });

    it("renders with correct severity styling", () => {
      render(<GhostIndicatorCompact ghostScore={0.8} ghostReasons={null} />);
      const indicator = screen.getByLabelText(/posting may need review/i);
      expect(indicator).toHaveClass("bg-red-100");
    });

    it("renders with low severity for scores 0.5-0.59", () => {
      render(<GhostIndicatorCompact ghostScore={0.55} ghostReasons={null} />);
      const indicator = screen.getByLabelText(/posting may need review/i);
      expect(indicator).toHaveClass("bg-yellow-100");
    });

    it("renders with medium severity for scores 0.6-0.74", () => {
      render(<GhostIndicatorCompact ghostScore={0.65} ghostReasons={null} />);
      const indicator = screen.getByLabelText(/posting may need review/i);
      expect(indicator).toHaveClass("bg-orange-100");
    });

    it("shows limited reasons in compact tooltip", async () => {
      const user = userEvent.setup();
      const reasons = JSON.stringify([
        { category: "stale", description: "Reason 1", weight: 0.4, severity: "high" },
        { category: "generic", description: "Reason 2", weight: 0.3, severity: "medium" },
        { category: "repost", description: "Reason 3", weight: 0.2, severity: "low" },
        { category: "unrealistic", description: "Reason 4", weight: 0.1, severity: "low" },
      ]);

      render(<GhostIndicatorCompact ghostScore={0.8} ghostReasons={reasons} />);

      const indicator = screen.getByLabelText(/posting may need review/i);
      await user.hover(indicator);

      await waitFor(() => {
        expect(screen.getByText(/reason 1/i)).toBeInTheDocument();
        expect(screen.getByText(/reason 2/i)).toBeInTheDocument();
        expect(screen.getByText(/reason 3/i)).toBeInTheDocument();
        expect(screen.getByText(/\+1 more details to check/i)).toBeInTheDocument();
      });
    });

    it("keeps valid reasons and ignores malformed reason payloads", async () => {
      const user = userEvent.setup();
      const reasons = JSON.stringify([
        null,
        { category: "stale", description: "missing fields" },
        { category: "stale", description: "Posted over 90 days ago", weight: 0.3, severity: "high" },
      ]);
      const { rerender } = render(
        <GhostIndicatorCompact ghostScore={0.8} ghostReasons="invalid json" />
      );
      rerender(<GhostIndicatorCompact ghostScore={0.8} ghostReasons={reasons} />);

      await user.hover(screen.getByLabelText(/posting may need review/i));

      await waitFor(() => {
        expect(screen.getByText(/posted over 90 days ago/i)).toBeInTheDocument();
      });
      expect(screen.queryByText(/missing fields/i)).not.toBeInTheDocument();
    });

    it("shows default message when no reasons", async () => {
      const user = userEvent.setup();
      render(<GhostIndicatorCompact ghostScore={0.8} ghostReasons={null} />);

      const indicator = screen.getByLabelText(/posting may need review/i);
      await user.hover(indicator);

      await waitFor(() => {
        expect(screen.getByText(/this posting may be stale, reposted, or hard to verify/i)).toBeInTheDocument();
      });
    });
  });

  describe("feedback functionality", () => {
    it("shows feedback buttons when jobId is provided", async () => {
      const user = userEvent.setup();
      render(<GhostIndicatorCompact ghostScore={0.8} ghostReasons={null} jobId={456} />);

      const indicator = screen.getByLabelText(/posting may need review/i);
      await user.hover(indicator);

      await waitFor(() => {
        expect(screen.getByTitle("Mark as verified posting")).toBeInTheDocument();
        expect(screen.getByTitle("Mark as stale or unverified")).toBeInTheDocument();
      });
    });

    it("calls mark_job_as_real and shows confirmation after verified feedback", async () => {
      mockInvoke.mockResolvedValue(undefined);
      const onFeedbackSubmitted = vi.fn();

      render(
        <GhostIndicatorCompact
          ghostScore={0.8}
          ghostReasons={null}
          jobId={456}
          onFeedbackSubmitted={onFeedbackSubmitted}
        />
      );

      await hoverReviewIndicator();
      fireEvent.click(screen.getByRole("button", { name: "Verified" }));

      await waitFor(() => {
        expect(mockInvoke).toHaveBeenCalledWith("mark_job_as_real", { jobId: 456 });
      });
      expect(onFeedbackSubmitted).toHaveBeenCalledWith("real");
      expect(screen.getByText(/marked as verified active/i)).toBeInTheDocument();
    });

    it("calls mark_job_as_ghost and shows confirmation after needs-review feedback", async () => {
      mockInvoke.mockResolvedValue(undefined);
      const onFeedbackSubmitted = vi.fn();

      render(
        <GhostIndicatorCompact
          ghostScore={0.8}
          ghostReasons={null}
          jobId={456}
          onFeedbackSubmitted={onFeedbackSubmitted}
        />
      );

      await hoverReviewIndicator();
      fireEvent.click(screen.getByRole("button", { name: "Needs Review" }));

      await waitFor(() => {
        expect(mockInvoke).toHaveBeenCalledWith("mark_job_as_ghost", { jobId: 456 });
      });
      expect(onFeedbackSubmitted).toHaveBeenCalledWith("ghost");
      expect(screen.getByText(/marked as needs review/i)).toBeInTheDocument();
    });

    it("shows an error message when feedback submission fails", async () => {
      const onFeedbackSubmitted = vi.fn();
      mockInvoke.mockRejectedValue(new Error("Network error"));

      render(
        <GhostIndicatorCompact
          ghostScore={0.8}
          ghostReasons={null}
          jobId={456}
          onFeedbackSubmitted={onFeedbackSubmitted}
        />
      );

      await hoverReviewIndicator();
      fireEvent.click(screen.getByRole("button", { name: "Verified" }));

      await waitFor(() => {
        expect(mockInvoke).toHaveBeenCalledWith("mark_job_as_real", { jobId: 456 });
      });
      expect(onFeedbackSubmitted).not.toHaveBeenCalled();
      await waitFor(() => {
        expect(screen.getByRole("alert")).toHaveTextContent(/could not save feedback/i);
      });
    });

    it("does not show feedback buttons without jobId", async () => {
      const user = userEvent.setup();

      render(
        <GhostIndicatorCompact
          ghostScore={0.8}
          ghostReasons={null}
        />
      );

      const indicator = screen.getByLabelText(/posting may need review/i);
      await user.hover(indicator);

      // No feedback buttons without jobId
      await waitFor(() => {
        expect(screen.queryByTitle("Mark as verified posting")).not.toBeInTheDocument();
      });
    });
  });

  describe("accessibility", () => {
    it("is keyboard focusable with an accessible warning-level label", async () => {
      const user = userEvent.setup();
      render(<GhostIndicatorCompact ghostScore={0.8} ghostReasons={null} />);

      const indicator = screen.getByLabelText(/posting may need review, high warning/i);
      await user.tab();

      expect(indicator).toHaveFocus();
      await waitFor(() => {
        expect(screen.getByRole("tooltip")).toBeInTheDocument();
      });
    });
  });
});
