// Defines cover letter template contracts, category labels and insertable blanks.

export type TemplateCategory =
  | 'general'
  | 'tech'
  | 'creative'
  | 'finance'
  | 'healthcare'
  | 'sales'
  | 'custom'
  | 'thankyou'
  | 'followup'
  | 'withdrawal';

export interface CoverLetterTemplate {
  id: string;
  name: string;
  content: string;
  category: TemplateCategory;
  createdAt: string;
  updatedAt: string;
}

export const CATEGORY_LABELS: Record<TemplateCategory, string> = {
  general: 'General',
  healthcare: 'Healthcare',
  finance: 'Finance & Accounting',
  sales: 'Sales & Marketing',
  creative: 'Creative & Design',
  tech: 'IT & Software',
  custom: 'Custom',
  thankyou: 'Thank You Notes',
  followup: 'Follow-Up Emails',
  withdrawal: 'Withdrawal',
};

export const PLACEHOLDER_HINTS = [
  {
    token: '{company}',
    label: 'Company',
    description: 'Marks where the company name goes',
  },
  {
    token: '{position}',
    label: 'Job Title',
    description: 'Marks where the job title goes',
  },
  {
    token: '{location}',
    label: 'Location',
    description: 'Marks where the job location goes',
  },
  {
    token: '{hiring_manager}',
    label: 'Hiring Manager',
    description: 'Marks where the hiring manager name or a general greeting goes',
  },
  {
    token: '{skill1}',
    label: 'Main Skill',
    description: 'Marks where your strongest relevant skill goes',
  },
  {
    token: '{skill2}',
    label: 'Second Skill',
    description: 'Marks where another relevant skill goes',
  },
  {
    token: '{years_experience}',
    label: 'Years Experience',
    description: 'Marks where your years of experience go',
  },
  {
    token: '{your_name}',
    label: 'Your Name',
    description: 'Marks where your name goes',
  },
  {
    token: '{date}',
    label: 'Date',
    description: 'Marks where the date goes',
  },
] as const;

export const CLIPBOARD_RECOVERY_MESSAGE =
  'Give JobSentinel clipboard permission, then copy again. The template text is still saved.';
