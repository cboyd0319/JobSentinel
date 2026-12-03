/** Defines canonical resume skill strength keys, their display labels, and resume skill categories. */
export const SKILL_PROFICIENCY_VALUES = [
  "beginner",
  "intermediate",
  "advanced",
  "expert",
] as const;

export type SkillProficiency = (typeof SKILL_PROFICIENCY_VALUES)[number];

export const SKILL_PROFICIENCY_LABELS: Record<SkillProficiency, string> = {
  beginner: "Learning",
  intermediate: "Some practice",
  advanced: "Regular use",
  expert: "Can train others",
};

export const SKILL_STRENGTH_COLORS = {
  expert: "sentinel",
  advanced: "alert",
  intermediate: "surface",
  beginner: "surface",
} as const;

export const SKILL_STRENGTH_OPTIONS = SKILL_PROFICIENCY_VALUES.map((value) => ({
  value,
  label: SKILL_PROFICIENCY_LABELS[value],
}));

export const DEFAULT_SKILL_STRENGTH: SkillProficiency = "advanced";

export const RESUME_SKILL_CATEGORIES = [
  "Work Skills",
  "Tools and Systems",
  "People and Communication",
  "Customer or Patient Support",
  "Operations and Administration",
  "Leadership",
  "Languages",
  "Licenses and Credentials",
  "Other",
] as const;

export function mapSkillProficiencyLevel(
  level: string | null | undefined,
): SkillProficiency | null {
  return SKILL_PROFICIENCY_VALUES.find((value) => value === level) ?? null;
}
