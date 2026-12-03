// Verifies the search preferences section binds its salary labels to their inputs.

import { render, screen } from "@testing-library/react";
import type { ComponentProps } from "react";
import { describe, expect, it, vi } from "vitest";
import { makeConfig } from "../SettingsPage.testFixtures";
import type { Config } from "../config/SettingsConfig";
import { SettingsSearchPreferencesSection } from "./SettingsSearchPreferencesSection";

type Props = ComponentProps<typeof SettingsSearchPreferencesSection>;

function renderSection() {
  const props = {
    config: { ...makeConfig(), salary_target_usd: 120000 } as unknown as Config,
    titleInput: "",
    blockedTitleInput: "",
    skillInput: "",
    excludeKeywordInput: "",
    cityInput: "",
    preferredCompanyInput: "",
    blockedCompanyInput: "",
    detectedLocation: null,
    isDetectingLocation: false,
  };
  return render(
    <SettingsSearchPreferencesSection
      {...props}
      {...Object.fromEntries(
        [
          "onConfigChange", "onTitleInputChange", "onBlockedTitleInputChange", "onSkillInputChange",
          "onExcludeKeywordInputChange", "onCityInputChange", "onPreferredCompanyInputChange",
          "onBlockedCompanyInputChange", "onAddTitle", "onRemoveTitle", "onAddBlockedTitle",
          "onRemoveBlockedTitle", "onAddSkill", "onRemoveSkill", "onAddExcludeKeyword",
          "onRemoveExcludeKeyword", "onDetectLocation", "onUseDetectedLocation", "onAddCity",
          "onRemoveCity", "onAddPreferredCompany", "onRemovePreferredCompany",
          "onAddBlockedCompany", "onRemoveBlockedCompany",
        ].map((name) => [name, vi.fn()]),
      ) as Omit<Props, keyof typeof props>}
    />,
  );
}

describe("SettingsSearchPreferencesSection", () => {
  it("labels the salary inputs so assistive technology announces them", () => {
    renderSection();

    expect(screen.getByLabelText("Minimum Acceptable Salary")).toHaveValue(100000);
    expect(screen.getByLabelText("Target Salary")).toHaveValue(120000);
  });
});
