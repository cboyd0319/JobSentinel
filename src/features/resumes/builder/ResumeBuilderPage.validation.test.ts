/** Proves builder requirements preserve truthful optional work and education history. */
// @vitest-environment node
import { describe, expect, it } from "vitest";
import {
  canProceedResumeBuilderStep,
  getResumeBuilderStepValidationMessage,
} from "./resumeBuilderValidation";

const validContact = {
  name: "Jordan Lee",
  email: "jordan@example.com",
  phone: null,
  linkedin: null,
  github: null,
  location: null,
  website: null,
};

const validInput = {
  contact: validContact,
  summary: "Experienced operations coordinator.",
  experiences: [
    {
      id: 1,
      title: "Operations Coordinator",
      company: "Example Co",
      location: null,
      start_date: "2024-01",
      end_date: null,
      achievements: ["Improved weekly reporting."],
    },
  ],
  educations: [
    {
      id: 1,
      degree: "Certificate",
      institution: "Community College",
      location: null,
      graduation_date: null,
      gpa: null,
      honors: [],
    },
  ],
  skills: [{ name: "Scheduling", category: "Operations", proficiency: null }],
};

describe("Resume Builder step validation copy", () => {
  it("uses action-first copy for missing details", () => {
    expect(
      getResumeBuilderStepValidationMessage(1, {
        ...validInput,
        contact: { ...validContact, name: "" },
      })
    ).toBe("Add your name.");

    expect(
      getResumeBuilderStepValidationMessage(2, {
        ...validInput,
        summary: "            ",
      })
    ).toBe("Write a summary of at least 10 characters.");

    expect(
      getResumeBuilderStepValidationMessage(5, {
        ...validInput,
        skills: [],
      })
    ).toBe("Add one skill before continuing.");
  });

  it("allows complete steps to continue", () => {
    for (const step of [1, 2, 3, 4, 5]) {
      expect(canProceedResumeBuilderStep(step, validInput)).toBe(true);
      expect(getResumeBuilderStepValidationMessage(step, validInput)).toBe("");
    }
  });

  it("allows users without education entries to continue", () => {
    const inputWithoutEducation = {
      ...validInput,
      educations: [],
    };

    expect(canProceedResumeBuilderStep(4, inputWithoutEducation)).toBe(true);
    expect(getResumeBuilderStepValidationMessage(4, inputWithoutEducation)).toBe("");
  });

  it("allows early-career users to continue without inventing work history", () => {
    const input = { ...validInput, experiences: [] };
    expect(canProceedResumeBuilderStep(3, input)).toBe(true);
    expect(getResumeBuilderStepValidationMessage(3, input)).toBe("");
  });
});
