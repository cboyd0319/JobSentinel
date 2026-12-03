/** Verifies daily mission routing, refresh ordering, notes, drag revert and keyboard details on the tracker page. */

import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ToastProvider } from "../../app/providers/ToastProvider";
import { UndoProvider } from "../../app/providers/UndoProvider";
import ApplicationsPage from "./ApplicationsPage";
import type { ApplicationsByStatus } from "./applicationsModel";

const tauri = vi.hoisted(() => ({
  cachedInvoke: vi.fn(),
  invoke: vi.fn(),
  safeInvokeWithToast: vi.fn(),
}));

type DragHandler = (event: unknown) => void;
const dnd = vi.hoisted(() => ({ props: {} as Record<string, DragHandler | undefined> }));

vi.mock("@dnd-kit/core", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@dnd-kit/core")>();
  return {
    ...actual,
    DndContext: (props: React.ComponentProps<typeof actual.DndContext>) => {
      dnd.props = props as unknown as Record<string, DragHandler | undefined>;
      return <actual.DndContext {...props} />;
    },
  };
});

vi.mock("../../platform/tauri", () => ({
  cachedInvoke: tauri.cachedInvoke,
  invalidateCacheByCommand: vi.fn(),
  invoke: tauri.invoke,
  safeInvokeWithToast: tauri.safeInvokeWithToast,
}));

const applications: ApplicationsByStatus = {
  to_apply: [],
  applied: [
    {
      id: 30,
      job_hash: "office-assistant",
      job_title: "Office Assistant",
      company: "Example Services",
      status: "applied",
      applied_at: "2026-05-01T12:00:00Z",
      notes: "User-authored note",
      last_contact: null,
    },
  ],
  screening_call: [],
  phone_interview: [],
  technical_interview: [],
  onsite_interview: [],
  offer_received: [],
  offer_accepted: [],
  offer_rejected: [],
  rejected: [],
  withdrawn: [],
  ghosted: [],
};

function renderPage(
  overrides: Partial<ApplicationsByStatus> = {},
  props: Pick<
    React.ComponentProps<typeof ApplicationsPage>,
    "onBack" | "onOpenSalary" | "onOpenSources"
  > = {
    onBack: vi.fn(),
    onOpenSalary: vi.fn(),
    onOpenSources: vi.fn(),
  },
) {
  tauri.cachedInvoke.mockImplementation((command: string) =>
    Promise.resolve(
      command === "get_applications_kanban"
        ? { ...applications, ...overrides }
        : [],
    ),
  );

  render(
    <ToastProvider>
      <UndoProvider>
        <ApplicationsPage {...props} />
      </UndoProvider>
    </ToastProvider>,
  );
}

describe("ApplicationsPage daily mission", () => {
  beforeEach(() => {
    tauri.invoke.mockReset();
    tauri.safeInvokeWithToast.mockReset();
  });

  it("opens the selected quiet role without bulk-changing application status", async () => {
    renderPage();

    await screen.findByText("Daily mission");
    expect(
      screen.queryByRole("button", { name: "Review No Responses" }),
    ).not.toBeInTheDocument();
    fireEvent.click(await screen.findByRole("button", { name: "Review quiet roles" }));

    expect(await screen.findByTestId("application-detail-dialog")).toHaveTextContent(
      "Example Services",
    );
    expect(tauri.safeInvokeWithToast).not.toHaveBeenCalled();
  });

  it("opens the selected saved role in application tracking", async () => {
    renderPage({
      applied: [],
      to_apply: [
        {
          id: 31,
          job_hash: "saved-role",
          job_title: "Records Clerk",
          company: "Example County",
          status: "to_apply",
          applied_at: null,
          notes: null,
          last_contact: null,
        },
      ],
    });

    fireEvent.click(
      await screen.findByRole("button", { name: "Review this tracked role" }),
    );

    expect(await screen.findByTestId("application-detail-dialog")).toHaveTextContent(
      "Example County",
    );
    expect(tauri.safeInvokeWithToast).not.toHaveBeenCalled();
  });

  it("routes an offer action to offer and pay review", async () => {
    const onOpenSalary = vi.fn();
    renderPage(
      {
        applied: [],
        offer_received: [
          {
            id: 32,
            job_hash: "written-offer",
            job_title: "Support Specialist",
            company: "Example Health",
            status: "offer_received",
            applied_at: "2026-06-01T12:00:00Z",
            notes: null,
            last_contact: null,
          },
        ],
      },
      { onBack: vi.fn(), onOpenSalary, onOpenSources: vi.fn() },
    );

    fireEvent.click(
      await screen.findByRole("button", { name: "Review offer and pay" }),
    );

    expect(onOpenSalary).toHaveBeenCalledTimes(1);
    expect(tauri.safeInvokeWithToast).not.toHaveBeenCalled();
  });

  it("routes a source action to Sources and Alerts", async () => {
    const onOpenSources = vi.fn();
    renderPage(
      {},
      { onBack: vi.fn(), onOpenSalary: vi.fn(), onOpenSources },
    );

    fireEvent.click(
      await screen.findByRole("button", { name: "Review job sources" }),
    );

    expect(onOpenSources).toHaveBeenCalledTimes(1);
    expect(tauri.safeInvokeWithToast).not.toHaveBeenCalled();
  });

  it("keeps the newest tracker refresh when an older refresh resolves later", async () => {
    renderPage();
    fireEvent.click(await screen.findByRole("button", { name: "Review quiet roles" }));
    const dialog = await screen.findByTestId("application-detail-dialog");

    const refreshes: Array<(value: ApplicationsByStatus) => void> = [];
    tauri.cachedInvoke.mockImplementation((command: string) =>
      command === "get_applications_kanban"
        ? new Promise((resolve) => refreshes.push(resolve))
        : Promise.resolve([]),
    );
    tauri.invoke.mockResolvedValue(undefined);
    const status = within(dialog).getByLabelText("Status");
    await act(async () => {
      fireEvent.change(status, { target: { value: "screening_call" } });
    });
    await act(async () => {
      fireEvent.change(status, { target: { value: "rejected" } });
    });
    expect(refreshes).toHaveLength(2);

    const office = applications.applied[0]!;
    await act(async () => {
      refreshes[1]!({
        ...applications,
        applied: [],
        rejected: [{ ...office, status: "rejected" }],
      });
    });
    await act(async () => {
      refreshes[0]!(applications);
    });

    expect(
      screen.queryByRole("button", { name: "Review quiet roles" }),
    ).not.toBeInTheDocument();
  });
});

describe("ApplicationsPage tracker board", () => {
  beforeEach(() => {
    tauri.invoke.mockReset();
    tauri.safeInvokeWithToast.mockReset();
  });

  function column(status: string) {
    return document.querySelector<HTMLElement>(
      `[data-testid='kanban-column'][data-status='${status}']`,
    )!;
  }

  it("saves an empty note so a note can be cleared", async () => {
    tauri.safeInvokeWithToast.mockResolvedValue(undefined);
    renderPage();
    fireEvent.click(await screen.findByRole("button", { name: "Review quiet roles" }));
    const dialog = await screen.findByTestId("application-detail-dialog");

    fireEvent.change(within(dialog).getByLabelText("Add Notes"), { target: { value: "" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Save Notes" }));

    await waitFor(() => {
      expect(tauri.safeInvokeWithToast).toHaveBeenCalledWith(
        "add_application_notes",
        { applicationId: 30, notes: "" },
        expect.anything(),
        expect.anything(),
      );
    });
  });

  it("returns a dragged card when the drag is cancelled or dropped outside a column", async () => {
    renderPage();
    await screen.findByRole("button", { name: "Review quiet roles" });
    const finishes: DragHandler[] = [
      (event) => dnd.props.onDragCancel?.(event),
      (event) => dnd.props.onDragEnd?.({ ...(event as object), over: null }),
    ];

    for (const finish of finishes) {
      const event = { active: { id: 30 } };
      act(() => dnd.props.onDragStart?.(event));
      act(() => dnd.props.onDragOver?.({ ...event, over: { id: "rejected" } }));
      expect(within(column("rejected")).getByTestId("application-card")).toBeInTheDocument();

      await act(async () => finish(event));

      expect(within(column("applied")).getByTestId("application-card")).toBeInTheDocument();
      expect(within(column("rejected")).queryByTestId("application-card")).not.toBeInTheDocument();
    }
    expect(tauri.safeInvokeWithToast).not.toHaveBeenCalled();
  });

  it("lets keyboard users open application details", async () => {
    const user = userEvent.setup();
    renderPage();
    const details = await screen.findByRole("button", {
      name: "Open details for Office Assistant at Example Services",
    });

    details.focus();
    await user.keyboard("{Enter}");

    expect(await screen.findByTestId("application-detail-dialog")).toHaveTextContent(
      "Example Services",
    );
  });
});
