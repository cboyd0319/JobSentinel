/** Tests browser-development application-assist previews, form filling and saved answers. */

import { beforeEach, describe, expect, it, vi } from "vitest";
import { mockInvoke, resetMockData } from "../../mocks/handlers";

type ScreeningAnswerPreview = {
  questionPattern: string;
  answer: string;
};

type FillResult = {
  filledFields: string[];
  manualReviewTopics?: string[];
};

describe("application assist mock runtime commands", () => {
  let localStore: Record<string, string>;

  beforeEach(() => {
    localStore = {};
    vi.mocked(window.localStorage.getItem).mockImplementation(
      (key) => localStore[key] ?? null,
    );
    vi.mocked(window.localStorage.setItem).mockImplementation((key, value) => {
      localStore[key] = value;
    });
    vi.mocked(window.localStorage.removeItem).mockImplementation((key) => {
      delete localStore[key];
    });
    resetMockData();
  });

  it("keeps user-controlled personal answers out of application previews", async () => {
    await mockInvoke<void>("upsert_screening_answer", {
      questionPattern: "protected veteran status",
      answer: "Decline to answer",
      answerType: "select",
      notes: "private note",
    });
    await mockInvoke<void>("upsert_screening_answer", {
      questionPattern: "work authorization",
      answer: "Yes",
      answerType: "yes_no",
      notes: null,
    });

    const previews = await mockInvoke<ScreeningAnswerPreview[]>(
      "get_application_screening_answer_previews",
    );
    expect(previews).toEqual(
      expect.arrayContaining([{ questionPattern: "work authorization", answer: "Yes" }]),
    );
    expect(previews).not.toEqual(
      expect.arrayContaining([
        expect.objectContaining({ questionPattern: "protected veteran status" }),
      ]),
    );
    const fill = await mockInvoke<FillResult>("fill_application_form", {
      jobUrl: "https://boards.greenhouse.io/example/jobs/123",
      jobHash: "job-123",
    });
    expect(fill.manualReviewTopics).toEqual([]);
  });

  it("models manual review from detected questions rather than saved answers", async () => {
    const fill = await mockInvoke<FillResult>("fill_application_form", {
      jobUrl: "https://boards.greenhouse.io/example/jobs/123",
      jobHash: "job-123",
      detectedQuestions: ["What are your pronouns?"],
    });

    expect(fill.manualReviewTopics).toEqual([
      "voluntary or sensitive personal questions",
    ]);
  });

  it("edits saved answer wording in place and deletes saved answers", async () => {
    type SavedAnswer = { id: number; questionPattern: string; answer: string };
    const savedAnswers = () => mockInvoke<SavedAnswer[]>("get_screening_answers");
    for (const questionPattern of ["notice period", "start date"]) {
      await mockInvoke<void>("upsert_screening_answer", { questionPattern, answer: "Soon", answerType: "text" });
    }
    const { id } = (await savedAnswers()).find((saved) => saved.questionPattern === "notice period")!;

    await expect(
      mockInvoke("update_screening_answer", { id, questionPattern: "start date", answer: "Now", answerType: "text" }),
    ).rejects.toThrow("An answer for that wording already exists.");
    await mockInvoke<void>("update_screening_answer", {
      id,
      questionPattern: "availability",
      answer: "Two weeks",
      answerType: "text",
      notes: null,
    });
    const edited = await savedAnswers();
    expect(edited.filter((saved) => saved.questionPattern === "notice period")).toEqual([]);
    expect(edited.find((saved) => saved.id === id)).toMatchObject({ questionPattern: "availability", answer: "Two weeks" });

    await mockInvoke<void>("delete_screening_answer", { id });
    expect((await savedAnswers()).some((saved) => saved.id === id)).toBe(false);
    await expect(mockInvoke("delete_screening_answer", { id })).rejects.toThrow();
  });
});
