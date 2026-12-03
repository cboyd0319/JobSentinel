/** Verifies Dashboard overlay composition, repeated-job listing links, and exact research context. */

import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Job } from "../types";
import {
  DashboardCompanyResearchOverlay,
  DashboardDuplicateGroupsModal,
  DashboardLinkedInWorkbenchModal,
} from "./DashboardOverlays";

describe("Dashboard overlays", () => {
  it("opens each possible repeated job's own listing and hides unsafe links", async () => {
    const user = userEvent.setup();
    const onOpenJob = vi.fn();
    const primary: Job = {
      id: 1,
      title: "Customer Support Lead",
      company: "CareBridge Services",
      location: null,
      url: "https://remoteok.com/remote-jobs/1",
      source: "remoteok",
      score: 0.85,
      created_at: "2026-11-30T12:00:00Z",
    };
    const unsafeRepeat: Job = {
      ...primary,
      id: 2,
      source: "greenhouse",
      url: "javascript:alert(1)",
    };

    render(
      <DashboardDuplicateGroupsModal
        isOpen
        duplicateGroups={[
          { primary_id: 1, jobs: [primary, unsafeRepeat], sources: ["remoteok", "greenhouse"] },
        ]}
        onClose={vi.fn()}
        onMerge={vi.fn()}
        onMergeAll={vi.fn()}
        onOpenJob={onOpenJob}
      />,
    );

    const viewButtons = screen.getAllByRole("button", { name: /^View job: Customer Support Lead at CareBridge Services/ });
    expect(viewButtons).toHaveLength(1);
    await user.click(viewButtons[0]!);
    expect(onOpenJob).toHaveBeenCalledTimes(1);
    expect(onOpenJob).toHaveBeenCalledWith(
      expect.objectContaining({ id: 1, url: "https://remoteok.com/remote-jobs/1" }),
    );
  });

  it("renders the app-composed LinkedIn workbench in its modal", () => {
    render(
      <DashboardLinkedInWorkbenchModal
        isOpen
        onClose={vi.fn()}
        workbench={<div>Composed LinkedIn workbench</div>}
      />,
    );

    expect(
      screen.getByRole("heading", { name: "LinkedIn Workbench" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Composed LinkedIn workbench")).toBeInTheDocument();
  });

  it("renders app-composed company research for the selected company", () => {
    const onClose = vi.fn();
    const renderCompanyResearch = vi.fn(({ companyName }) => (
      <div>Research for {companyName}</div>
    ));

    render(
      <DashboardCompanyResearchOverlay
        researchTarget={{ companyName: "CareBridge Services", jobHash: "job-carebridge" }}
        renderCompanyResearch={renderCompanyResearch}
        onClose={onClose}
      />,
    );

    expect(
      screen.getByRole("dialog", {
        name: "Company research for CareBridge Services",
      }),
    ).toBeInTheDocument();
    expect(screen.getByText("Research for CareBridge Services")).toBeInTheDocument();
    expect(renderCompanyResearch).toHaveBeenCalledWith({
      companyName: "CareBridge Services",
      jobHash: "job-carebridge",
      onClose,
    });
  });
});
