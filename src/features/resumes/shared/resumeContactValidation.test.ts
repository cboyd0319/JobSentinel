// @vitest-environment node
import { describe, expect, it } from "vitest";
import {
  getResumeContactValidationMessage,
  type ResumeContactValidationInput,
} from "./resumeContactValidation";

function validContact(
  overrides: Partial<ResumeContactValidationInput> = {}
): ResumeContactValidationInput {
  return {
    name: "Jordan Lee",
    email: "jordan@example.com",
    phone: null,
    linkedin: null,
    github: null,
    website: null,
    ...overrides,
  };
}

describe("getResumeContactValidationMessage", () => {
  it("accepts valid minimal contact info", () => {
    expect(getResumeContactValidationMessage(validContact())).toBeUndefined();
  });

  it("requires name and valid email", () => {
    expect(getResumeContactValidationMessage(validContact({ name: " " }))).toBe(
      "Add your name."
    );
    expect(getResumeContactValidationMessage(validContact({ email: "bad" }))).toBe(
      "Use an email address like user@example.com."
    );
  });

  it("validates optional phone number", () => {
    expect(getResumeContactValidationMessage(validContact({ phone: "123" }))).toBe(
      "Use a phone number with 10 to 15 digits."
    );
  });

  it("accepts profile links with or without protocol", () => {
    const contact = validContact({
      linkedin: "linkedin.com/in/jordanlee",
      github: "https://profile.example.com/jordanlee",
      website: "jordanlee.example",
    });

    expect(getResumeContactValidationMessage(contact)).toBeUndefined();
  });

  it("rejects deceptive schemes and embedded credentials before saving", () => {
    expect(
      getResumeContactValidationMessage(
        validContact({ linkedin: "httpjavascript://example.com" })
      )
    ).toBe("LinkedIn: Paste a normal web link. Start with https:// if the link does not work.");

    expect(
      getResumeContactValidationMessage(
        validContact({ website: "https://user:pass@example.com" })
      )
    ).toBe("Website: Remove any sign-in name or password from the link, then try again.");
  });

  it("uses non-technical field labels for work sample links", () => {
    expect(
      getResumeContactValidationMessage(
        validContact({ github: "https://user:pass@example.com" })
      )
    ).toBe("Portfolio or work samples: Remove any sign-in name or password from the link, then try again.");
  });
});
