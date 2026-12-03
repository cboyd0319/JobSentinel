// Resume writing guidance data: bullet frameworks, export integrity checks, and ATS portal reviews.

export interface ResumeBulletFramework {
  id: "action_scope_method_outcome" | "xyz" | "car";
  label: string;
  whenToUse: string;
  promptQuestions: string[];
  reviewReminder: string;
}

export interface ResumeExportIntegrityCheck {
  id:
    | "selectable_text"
    | "reading_order"
    | "portable_data"
    | "employer_file_request"
    | "portal_field_review"
    | "simple_layout"
    | "human_review";
  label: string;
  userAction: string;
}

export interface MajorAtsPortalReviewCheck {
  id: "greenhouse" | "workday" | "taleo_oracle";
  label: string;
  sourceSignal: string;
  candidateAction: string;
}

export const RESUME_BULLET_FRAMEWORKS: ResumeBulletFramework[] = [
  {
    id: "action_scope_method_outcome",
    label: "Action + scope + method + result",
    whenToUse: "Best default for most resume bullets.",
    promptQuestions: [
      "What did you do?",
      "Who or what was affected?",
      "How did you do it?",
      "What changed afterward?",
    ],
    reviewReminder:
      "Only use details that are true and supported by work, training, credentials, or user-confirmed evidence.",
  },
  {
    id: "xyz",
    label: "X-Y-Z",
    whenToUse: "Useful when you have a measurable outcome.",
    promptQuestions: [
      "What was accomplished?",
      "How was it measured?",
      "What action made it happen?",
    ],
    reviewReminder:
      "Only use numbers or outcomes the user can defend in an interview or application form.",
  },
  {
    id: "car",
    label: "CAR",
    whenToUse: "Useful when a bullet needs clearer context.",
    promptQuestions: [
      "What challenge or situation existed?",
      "What action did the user personally take?",
      "What result changed because of that action?",
    ],
    reviewReminder:
      "Only strengthen ownership words when the source evidence supports that level of responsibility.",
  },
];

export const RESUME_EXPORT_INTEGRITY_CHECKS: ResumeExportIntegrityCheck[] = [
  {
    id: "selectable_text",
    label: "Selectable text",
    userAction: "Confirm names, roles, dates, skills, links, and bullets can be selected and copied.",
  },
  {
    id: "reading_order",
    label: "Reading order",
    userAction: "Review the plain preview for headings, jobs, dates, and bullets in the same order a person should read them.",
  },
  {
    id: "portable_data",
    label: "Portable data",
    userAction: "Keep JSON Resume export available so the content can move between local tools without decorative layout code.",
  },
  {
    id: "employer_file_request",
    label: "Employer file request",
    userAction: "Use the file type the employer asks for; keep both a text-based PDF and DOCX ready when no format is named.",
  },
  {
    id: "portal_field_review",
    label: "Portal field review",
    userAction: "After upload, review each auto-filled title, employer, date, education, skill, and profile field before submitting.",
  },
  {
    id: "simple_layout",
    label: "Simple layout",
    userAction: "Prefer one column, standard fonts, clear headings, and text over tables, text boxes, images, graphics, headers, footers, or sidebars.",
  },
  {
    id: "human_review",
    label: "Human review",
    userAction: "Open the final file and check the same content a recruiter or hiring manager should see.",
  },
];

export const MAJOR_ATS_PORTAL_REVIEW_CHECKS: MajorAtsPortalReviewCheck[] = [
  {
    id: "greenhouse",
    label: "Greenhouse",
    sourceSignal:
      "Public job board data is common, but resume parsing fills candidate profile fields from the uploaded resume.",
    candidateAction:
      "Review parsed contact, title, employer, dates, education, and skills before you continue.",
  },
  {
    id: "workday",
    label: "Workday",
    sourceSignal:
      "Applications are stored as candidate database/profile records that recruiters can search and review.",
    candidateAction:
      "Confirm every auto-filled profile and application field before final submission.",
  },
  {
    id: "taleo_oracle",
    label: "Taleo / Oracle Recruiting",
    sourceSignal:
      "Enterprise recruiting flows can combine profile, resume, career-site, and application records.",
    candidateAction:
      "Check profile, resume, job-specific questions, and application fields before final submission.",
  },
];
