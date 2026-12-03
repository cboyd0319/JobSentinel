/** Verifies compared dashboard jobs link to their own listings only when the saved URL is safe. */

import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Job } from "../types";
import { DashboardCompareModal } from "./DashboardCompareModal";

const baseJob: Job = {
  id: 1,
  title: "Customer Support Lead",
  company: "CareBridge Services",
  location: "Chicago, IL",
  url: "https://remoteok.com/remote-jobs/1",
  source: "remoteok",
  score: 0.85,
  created_at: "2026-11-30T12:00:00Z",
};

describe("DashboardCompareModal", () => {
  it("opens each compared job's own listing and hides unsafe links", async () => {
    const user = userEvent.setup();
    const onOpenJob = vi.fn();
    const unsafeJob: Job = {
      ...baseJob,
      id: 2,
      title: "Office Assistant",
      company: "Northside Clinic",
      url: "http://127.0.0.1/jobs/2",
    };

    render(
      <DashboardCompareModal
        isOpen
        comparedJobs={[baseJob, unsafeJob]}
        onClose={vi.fn()}
        onOpenJob={onOpenJob}
      />,
    );

    await user.click(
      screen.getByRole("button", {
        name: "View job: Customer Support Lead at CareBridge Services",
      }),
    );
    expect(onOpenJob).toHaveBeenCalledTimes(1);
    expect(onOpenJob).toHaveBeenCalledWith(
      expect.objectContaining({ id: 1, url: "https://remoteok.com/remote-jobs/1" }),
    );
    expect(
      screen.queryByRole("button", {
        name: "View job: Office Assistant at Northside Clinic",
      }),
    ).not.toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: /^View job/ })).toHaveLength(1);
  });
});
