<!-- Tracks the public product roadmap across the six JobSentinel design pillars. -->

# JobSentinel Roadmap

JobSentinel is an open-source, local-first job-search assistant for finding real,
relevant, fairly compensated work while keeping sensitive job-search data under
user control.

This roadmap tracks the six design pillars that guide product work.

## Top current priority: resume assistance and application readability

Resume assistance is the highest-priority functional workstream. JobSentinel
should help users create, import, review, and improve truthful resumes for
technical and non-technical roles while preserving privacy and user control.

Planned:

- DOCX export checks so users can verify applications can read the resume.

In progress:

- Resume parse preview: readable text ships; extracted sections, unknown
  fields, and extraction confidence are not built yet.
- Evidence-backed edit suggestions: requirement reviews cite resume evidence;
  before/after edits tied to user-confirmed experience are not built yet.
- Product copy moved away from keyword-gaming and toward truthful fit evidence.

Built for 3.0:

- Local Resume Builder, JSON Resume import, Resume Match, resume/job fit
  review, bullet improvement, and DOCX export.
- Required and preferred job-word grouping in Resume Match.
- Application readability checks for table-like layouts, icon glyphs, hidden
  or instruction-like text, missing standard headings, keyword stuffing, and
  missing readable text.
- Privacy labels classify resume workflows as local-only and sensitive by
  default.

Evaluation ideas:

- Test resume parse accuracy across healthcare, education, retail, operations,
  sales, finance, government, trades, creative, technology, and service roles.
- Compare exported resume text against preview text before release.
- Check whether users understand required versus preferred qualifications and
  avoid false or hidden keyword edits.
- Verify no resume text, salary floor, private notes, or application history
  leaves the device without explicit opt-in, payload preview, redaction, and
  approval.

## 1. Ghost-job and stale-posting detection

Planned:

- Closure checks for saved jobs and imported job links.

In progress:

- Verification before deep tailoring: job cards and employer dossiers prompt
  a check on the employer page; JobSentinel does not check company sites itself
  yet.
- Repost and duplicate tracking: duplicate merge and per-source repost counts
  ship; cross-source repost lineage is not built yet.
- Source-quality labels: employer hiring pages, official sources, job boards,
  community posts, saved links, and unknown sources ship; recruiter and
  staffing-firm labels are not built yet.

Built for 3.0:

- Stale and low-trust posting guidance in dashboard copy.
- Ghost-risk scoring, visible reasons, and user feedback states.
- Official-source job monitoring posture in docs and source guidance.

Evaluation ideas:

- Measure how often high-risk jobs later disappear, close, or repost.
- Compare time spent tailoring before and after verify-before-tailoring warnings.
- Track user corrections: active, stale, closed, evergreen, scam, or unsure.

## 2. Pay equity and salary-floor protection

In progress:

- Pay transparency: warnings for missing, open-ended, top-only, and very wide
  listed pay ship, with salary-history question review; a pay transparency
  score is not built yet.
- Lower-title or lower-pay checks: a level and scope checklist ships; checks
  based on decision rights, team size, and budget are not built yet.
- Salary and pay-equity requirements in active plans.
- Documentation language moving away from "ask harder" advice.

Built for 3.0:

- Salary-floor filters with below-floor warnings.
- Salary benchmark guidance for your pay floor.
- Negotiation notes drafted from the written offer, your target range, and the
  role you reviewed.

Evaluation ideas:

- Track how often users hide jobs below their floor or missing pay.
- Review whether salary guidance avoids blame and false certainty.
- Test pay guidance across hourly, salaried, union, commission, nonprofit,
  public-sector, contract, and executive roles.

## 3. Long-term unemployment support

Planned:

- Weekly progress summaries that show action, response, and quiet-period context.
- Fresh-role queues for newly seen jobs.
- Resume-gap framing support without shame.
- Reactivation suggestions for stalled searches.

In progress:

- Active product rules for protective tone and broad job-seeker support.

Built for 3.0:

- A daily review pace for Application Assist, set by the user and checked
  before each form fill.
- Setup intake that asks what work to avoid and lets users review answers before
  scanning.
- Local progress and application tracking surfaces.

Evaluation ideas:

- Measure whether weekly summaries reduce repeated review of stale postings.
- Compare callback and response tracking by channel and posting age.
- User-test language with long-term unemployed job seekers for shame, pressure,
  and clarity.

## 4. Bias-aware application strategy

Planned:

- Application channel tracking: cold apply, company site, referral, recruiter,
  hiring manager, staffing agency, career fair, internal transfer, or other.
- Warm-path prompts when a saved contact, recruiter, or direct company route is
  available.
- Local hiring-manager and recruiter context summaries without contact upload.

In progress:

- Response-history summaries: employer dossiers show local saved, applied,
  interview, offer, and outcome counts per company; source summaries are not
  built yet.
- Bias-aware route selection in active product plans.
- Research guidance that treats black-hole applications as a product risk.

Built for 3.0:

- Application tracking, notes, reminders, and source details.

Evaluation ideas:

- Compare response rates by channel, source, posting age, and verification state.
- Measure whether direct-source and warm-path prompts change user action.
- Audit explanations for protected-class inference, stereotyping, and hidden
  proxies.

## 5. Protective, non-cheerleader UX

Planned:

- Recovery paths for every warning: edit, verify, save anyway, hide, or undo.
- Copy review checklist for scores, warnings, salary guidance, and AI-assisted
  notes.

In progress:

- Plain risk statements: "verify before tailoring", "below your floor", and
  preference conflicts ship; "low response history" is not built yet.
- Broad copy cleanup away from hollow motivation and engineer-only defaults.
- Setup and dashboard language tuned for users with zero technical knowledge.

Built for 3.0:

- One-click safe support report flow for issue reports.

Evaluation ideas:

- Run comprehension tests with non-technical job seekers.
- Check whether warnings change behavior without creating fear or shame.
- Track safe support report usefulness and whether users can create reports without
  technical help.

## 6. Privacy-first local control

Planned:

- Continued source-specific security review before new integrations.

In progress:

- Per-feature data-flow labels: outside AI requests and resume evidence show
  them; other features do not yet.
- Reviewable permissions: outside AI activity, source switches, the LinkedIn
  Workbench review, and Privacy Doctor ship; browser companion grants and
  revocation are not shown yet.

Built for 3.0:

- Local SQLite storage for search data, saved jobs, applications, notes, and
  settings.
- OS credential-store usage for secrets.
- Encrypted backup, staged restore, readable export, and an offline recovery
  screen.
- No telemetry by default.
- Safe support reports and privacy-preserving feedback paths.

Evaluation ideas:

- Test that sensitive data stays local unless a user explicitly configures an
  external channel.
- Verify support reports redact names, emails, secrets, local paths, and raw
  resume/application content.
- Review new features against `PRIVACY.md`, `RESPONSIBLE_AI.md`, and the harness
  verification matrix.
