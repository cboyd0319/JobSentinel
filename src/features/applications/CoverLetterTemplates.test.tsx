// Tests cover letter template listing, copying and deletion with undo.
import { describe, it, expect, vi, beforeEach } from "vitest";
import { screen, fireEvent, waitFor } from "@testing-library/react";
import {
  mockInvoke,
  mockTemplate,
  mockToast,
  renderWithProviders,
  setupCoverLetterTemplateMocks,
} from "./CoverLetterTemplates.testSupport";
import { CoverLetterTemplates } from "./CoverLetterTemplates";

describe("CoverLetterTemplates", () => {
  const privateFailure = new Error(
    "token=raw-secret private@example.test resume=private-file"
  );

  const toastErrorText = () => mockToast.error.mock.calls.flat().join(" ");

  beforeEach(setupCoverLetterTemplateMocks);

  describe("loading state", () => {
    it("shows loading spinner initially", async () => {
      mockInvoke.mockImplementation(() => new Promise(() => {})); // Never resolves

      renderWithProviders(<CoverLetterTemplates />);

      expect(screen.getByText("Loading templates...")).toBeInTheDocument();
    });
  });

  describe("error state", () => {
    it("shows error message when loading fails", async () => {
      mockInvoke.mockRejectedValue(new Error("Network error"));

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByText("Could not load templates")).toBeInTheDocument();
      });
    });

    it("shows Try Again button on error", async () => {
      mockInvoke.mockRejectedValue(new Error("Network error"));

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Try Again" })).toBeInTheDocument();
      });
    });

    it("does not show raw private details when loading fails", async () => {
      mockInvoke.mockRejectedValue(privateFailure);

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByText("Could not load templates")).toBeInTheDocument();
      });

      expect(screen.queryByText(/raw-secret|private@example\.test|resume=private-file/)).not.toBeInTheDocument();
      expect(toastErrorText()).not.toMatch(/raw-secret|private@example\.test|resume=private-file/);
      expect(mockToast.error).toHaveBeenCalledWith(
        "Could not load templates",
        expect.stringContaining("safe support report")
      );
    });

    it("retries loading when Try Again is clicked", async () => {
      // First attempt fails
      mockInvoke
        .mockResolvedValueOnce(0) // seed_default_templates
        .mockRejectedValueOnce(new Error("Network error")); // list_cover_letter_templates

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Try Again" })).toBeInTheDocument();
      });

      // Retry succeeds
      mockInvoke
        .mockResolvedValueOnce(0) // seed_default_templates
        .mockResolvedValueOnce([]); // list_cover_letter_templates

      fireEvent.click(screen.getByRole("button", { name: "Try Again" }));

      await waitFor(() => {
        expect(screen.getByText("No templates yet")).toBeInTheDocument();
      });
    });
  });

  describe("empty state", () => {
    it("shows empty state when no templates", async () => {
      mockInvoke.mockResolvedValue([]);

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByText("No templates yet")).toBeInTheDocument();
      });
    });

    it("shows helper text for creating first template", async () => {
      mockInvoke.mockResolvedValue([]);

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByText("Create your first cover letter template")).toBeInTheDocument();
      });
    });
  });

  describe("with templates", () => {
    beforeEach(() => {
      mockInvoke
        .mockResolvedValueOnce(0) // seed_default_templates
        .mockResolvedValueOnce([mockTemplate]); // list_cover_letter_templates
    });

    it("renders template list", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByText("Test Template")).toBeInTheDocument();
      });
    });

    it("shows template content", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByText(/Dear \{hiring_manager\}/)).toBeInTheDocument();
      });
    });

    it("shows category badge", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByText("General")).toBeInTheDocument();
      });
    });

    it("shows word count", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        // The template has 9 words
        expect(screen.getByText(/9 words/)).toBeInTheDocument();
      });
    });

    it("shows New Template button", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "New Template" })).toBeInTheDocument();
      });
    });

    it("shows Copy button", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Copy" })).toBeInTheDocument();
      });
    });

    it("shows Edit button", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Edit" })).toBeInTheDocument();
      });
    });

    it("shows Delete button", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete" })).toBeInTheDocument();
      });
    });
  });

  describe("copy functionality", () => {
    beforeEach(() => {
      mockInvoke
        .mockResolvedValueOnce(0) // seed_default_templates
        .mockResolvedValueOnce([mockTemplate]); // list_cover_letter_templates
    });

    it("copies template to clipboard", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Copy" })).toBeInTheDocument();
      });

      fireEvent.click(screen.getByRole("button", { name: "Copy" }));

      expect(navigator.clipboard.writeText).toHaveBeenCalledWith(mockTemplate.content);
    });

    it("shows success toast after copying", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Copy" })).toBeInTheDocument();
      });

      fireEvent.click(screen.getByRole("button", { name: "Copy" }));

      await waitFor(() => {
        expect(mockToast.success).toHaveBeenCalledWith(
          "Template copied",
          "Review any blanks before sending"
        );
      });
    });

    it("uses plain recovery copy when template copying fails", async () => {
      (navigator.clipboard.writeText as ReturnType<typeof vi.fn>).mockRejectedValueOnce(
        new Error("copy denied"),
      );

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Copy" })).toBeInTheDocument();
      });

      fireEvent.click(screen.getByRole("button", { name: "Copy" }));

      await waitFor(() => {
        expect(mockToast.error).toHaveBeenCalledWith(
          "Could not copy template",
          "Give JobSentinel clipboard permission, then copy again. The template text is still saved.",
        );
      });
      expect(toastErrorText()).not.toContain("Failed to copy");
    });
  });

  describe("delete functionality", () => {
    beforeEach(() => {
      mockInvoke
        .mockResolvedValueOnce(0) // seed_default_templates
        .mockResolvedValueOnce([mockTemplate]); // list_cover_letter_templates
    });

    it("shows delete confirmation modal", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete" })).toBeInTheDocument();
      });

      fireEvent.click(screen.getByRole("button", { name: "Delete" }));

      expect(screen.getByText("Delete Template")).toBeInTheDocument();
      expect(screen.getByText(/Are you sure you want to delete/)).toBeInTheDocument();
    });

    it("closes modal when Cancel is clicked", async () => {
      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete" })).toBeInTheDocument();
      });

      fireEvent.click(screen.getByRole("button", { name: "Delete" }));
      fireEvent.click(screen.getByRole("button", { name: "Cancel" }));

      expect(screen.queryByText("Delete Template")).not.toBeInTheDocument();
    });

    it("deletes template when confirmed", async () => {
      mockInvoke.mockReset();
      mockInvoke
        .mockResolvedValueOnce(0) // seed_default_templates
        .mockResolvedValueOnce([mockTemplate]) // list_cover_letter_templates
        .mockResolvedValueOnce(true); // delete_cover_letter_template

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete" })).toBeInTheDocument();
      });

      fireEvent.click(screen.getByRole("button", { name: "Delete" }));

      // Click the Delete button in the modal (there are two Delete buttons now)
      const deleteButtons = screen.getAllByRole("button", { name: "Delete" });
      fireEvent.click(deleteButtons[deleteButtons.length - 1]); // Click the modal's Delete button

      await waitFor(() => {
        expect(mockInvoke).toHaveBeenCalledWith("delete_cover_letter_template", {
          id: mockTemplate.id,
        });
      });
    });

    it("redo deletes the template that undo restored", async () => {
      const restored = { ...mockTemplate, id: "template-restored" };
      mockInvoke.mockReset();
      mockInvoke.mockImplementation((command: string) => {
        if (command === "list_cover_letter_templates") return Promise.resolve([mockTemplate]);
        if (command === "create_cover_letter_template") return Promise.resolve(restored);
        return Promise.resolve(command === "delete_cover_letter_template" ? true : 0);
      });

      renderWithProviders(<CoverLetterTemplates />);
      fireEvent.click(await screen.findByRole("button", { name: "Delete" }));
      const deleteButtons = screen.getAllByRole("button", { name: "Delete" });
      fireEvent.click(deleteButtons[deleteButtons.length - 1]);
      await waitFor(() => {
        expect(screen.queryByText("Test Template")).not.toBeInTheDocument();
      });

      fireEvent.keyDown(window, { key: "z", ctrlKey: true });
      expect(await screen.findByText("Test Template")).toBeInTheDocument();
      fireEvent.keyDown(window, { key: "y", ctrlKey: true });

      await waitFor(() => {
        expect(mockInvoke).toHaveBeenCalledWith("delete_cover_letter_template", {
          id: "template-restored",
        });
      });
      await waitFor(() => {
        expect(screen.queryByText("Test Template")).not.toBeInTheDocument();
      });
    });

    it("does not show raw private details when deletion fails", async () => {
      mockInvoke.mockReset();
      mockInvoke
        .mockResolvedValueOnce(0) // seed_default_templates
        .mockResolvedValueOnce([mockTemplate]) // list_cover_letter_templates
        .mockRejectedValueOnce(privateFailure); // delete_cover_letter_template

      renderWithProviders(<CoverLetterTemplates />);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete" })).toBeInTheDocument();
      });

      fireEvent.click(screen.getByRole("button", { name: "Delete" }));
      const deleteButtons = screen.getAllByRole("button", { name: "Delete" });
      fireEvent.click(deleteButtons[deleteButtons.length - 1]);

      await waitFor(() => {
        expect(mockToast.error).toHaveBeenCalledWith(
          "Could not delete template",
          expect.stringContaining("safe support report")
        );
      });

      expect(toastErrorText()).not.toMatch(/raw-secret|private@example\.test|resume=private-file/);
    });
  });

});
