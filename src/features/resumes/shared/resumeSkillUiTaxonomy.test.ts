/** Proves skill strength options save canonical keys and only canonical keys import into the builder. */
// @vitest-environment node
import { describe, expect, it } from "vitest";
import {
  DEFAULT_SKILL_STRENGTH,
  SKILL_STRENGTH_OPTIONS,
  mapSkillProficiencyLevel,
} from "./resumeSkillUiTaxonomy";

describe("resume skill strength taxonomy", () => {
  it("offers canonical keys with plain labels and defaults to regular use", () => {
    expect(SKILL_STRENGTH_OPTIONS).toEqual([
      { value: "beginner", label: "Learning" },
      { value: "intermediate", label: "Some practice" },
      { value: "advanced", label: "Regular use" },
      { value: "expert", label: "Can train others" },
    ]);
    expect(DEFAULT_SKILL_STRENGTH).toBe("advanced");
  });

  it("imports canonical keys unchanged and leaves anything else unset", () => {
    expect(mapSkillProficiencyLevel("advanced")).toBe("advanced");
    expect(mapSkillProficiencyLevel("expert")).toBe("expert");
    expect(mapSkillProficiencyLevel("Regular use")).toBeNull();
    expect(mapSkillProficiencyLevel(null)).toBeNull();
  });
});
