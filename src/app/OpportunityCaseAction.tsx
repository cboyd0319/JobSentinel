/** Composes opportunity case actions with the resume military wording review and safe listing link. */

import { isValidJobUrl } from "../features/dashboard/jobUrlValidation";
import { OpportunityCaseAction as CaseAction } from "../features/opportunity-case/OpportunityCaseAction";
import { MilitaryTransitionReviewModal } from "../features/resumes/library/MilitaryTransitionReviewModal";

export function OpportunityCaseAction({
  jobHash,
  jobUrl,
  onOpenJob,
}: {
  jobHash: string;
  jobUrl?: string;
  onOpenJob?: () => void;
}) {
  return (
    <CaseAction
      jobHash={jobHash}
      onOpenJob={jobUrl && isValidJobUrl(jobUrl) ? onOpenJob : undefined}
      MilitaryReview={MilitaryTransitionReviewModal}
    />
  );
}
