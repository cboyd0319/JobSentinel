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
});
