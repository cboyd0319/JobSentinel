/** Verifies renderer protected-question classification matches the shared Rust taxonomy cases. */

import { describe, expect, it } from "vitest";
import { requiresUserAnswer } from "./applicationScreeningTaxonomy";

describe("requiresUserAnswer", () => {
  it("keeps veteran, disability, and race or ethnicity wording manual", () => {
    for (const question of [
      "Are you a veteran?",
      "Veteran status",
      "Are you a disabled veteran?",
      "I identify as one or more of the classifications of protected veterans",
      "Do you consider yourself disabled?",
      "Disabilities",
      "What is your ethnic origin?",
      "Racial identity",
    ]) {
      expect(requiresUserAnswer(question), question).toBe(true);
    }
  });

  it("leaves ordinary experience and eligibility questions reviewable", () => {
    for (const question of [
      "Years of experience with veterans affairs systems",
      "Have you served in the military?",
      "Do you have military experience?",
      "Do you have an active security clearance?",
      "Do you have Care Coordinator experience?",
    ]) {
      expect(requiresUserAnswer(question), question).toBe(false);
    }
  });
});
