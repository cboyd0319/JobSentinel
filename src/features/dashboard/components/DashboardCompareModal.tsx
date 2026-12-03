/** Renders an accessible side-by-side comparison, with safe listing links, for selected dashboard jobs. */

import { memo } from "react";
import { Button } from "../../../ui/Button";
import { Modal, ModalFooter } from "../../../ui/Modal";
import { ScoreDisplay } from "../../../ui/score-display/ScoreDisplay";
import { formatJobSourceLabel } from "../../../shared/jobSourceGuidance";
import { formatDashboardPostedDate } from "../dashboardDateDisplay";
import { formatDashboardFitEstimate } from "../dashboardFitEstimate";
import { formatDashboardListedPay } from "../dashboardSalaryDisplay";
import { isValidJobUrl } from "../jobUrlValidation";
import type { Job } from "../types";

interface DashboardCompareModalProps {
  isOpen: boolean;
  comparedJobs: Job[];
  onClose: () => void;
  onOpenJob: (job: Job) => void;
}

export const DashboardCompareModal = memo(function DashboardCompareModal({
  isOpen,
  comparedJobs,
  onClose,
  onOpenJob,
}: DashboardCompareModalProps) {
  const desktopGridClass =
    comparedJobs.length === 2
      ? "sm:grid-cols-2"
      : "sm:grid-cols-2 lg:grid-cols-3";
  const gridClass = `grid grid-cols-1 gap-4 ${desktopGridClass}`;

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Compare Jobs" size="xl">
      <div className="space-y-4">
        {comparedJobs.length > 0 && (
          <>
            <div className={gridClass}>
              {comparedJobs.map((job) => (
                <div
                  key={job.id}
                  className="p-4 bg-surface-50 dark:bg-surface-700 rounded-lg border border-surface-200 dark:border-surface-600"
                >
                  <h4 className="break-words font-semibold text-surface-800 [overflow-wrap:anywhere] dark:text-surface-200">
                    {job.title}
                  </h4>
                  <p className="break-words text-sm text-surface-500 [overflow-wrap:anywhere] dark:text-surface-400">
                    {job.company}
                  </p>
                  <ScoreDisplay score={job.score} size="sm" showLabel={false} />
                  {isValidJobUrl(job.url) && (
                    <Button
                      variant="secondary"
                      size="sm"
                      className="mt-3"
                      onClick={() => onOpenJob(job)}
                      aria-label={`View job: ${job.title} at ${job.company}`}
                    >
                      View job
                    </Button>
                  )}
                </div>
              ))}
            </div>
            <div className="overflow-visible">
              <table
                className="app-responsive-table w-full text-sm"
                role="table"
                aria-label="Job comparison"
              >
                <thead className="sr-only">
                  <tr>
                    <th scope="col">Attribute</th>
                    {comparedJobs.map((job) => (
                      <th key={job.id} scope="col">
                        {job.title} at {job.company}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody className="divide-y divide-surface-200 dark:divide-surface-700">
                  <CompareRow
                    label="Match Strength"
                    values={comparedJobs.map((job) =>
                      formatDashboardFitEstimate(job.score),
                    )}
                  />
                  <CompareRow
                    label="Location"
                    values={comparedJobs.map((job) =>
                      job.remote ? "Remote" : job.location || "N/A",
                    )}
                  />
                  <CompareRow
                    label="Listed Pay"
                    values={comparedJobs.map((job) =>
                      formatDashboardListedPay(job),
                    )}
                  />
                  <CompareRow
                    label="Source"
                    values={comparedJobs.map((job) => formatJobSourceLabel(job.source))}
                  />
                  <CompareRow
                    label="Remote"
                    values={comparedJobs.map((job) =>
                      job.remote ? "Yes" : job.remote === false ? "No" : "Unknown",
                    )}
                  />
                  <CompareRow
                    label="Posted"
                    values={comparedJobs.map((job) =>
                      formatDashboardPostedDate(job.created_at),
                    )}
                  />
                  <CompareRow
                    label="Bookmarked"
                    values={comparedJobs.map((job) =>
                      job.bookmarked ? "Yes" : "No",
                    )}
                  />
                </tbody>
              </table>
            </div>
            <div className="pt-4 border-t border-surface-200 dark:border-surface-700">
              <h5 className="font-medium text-surface-800 dark:text-surface-200 mb-3">
                Descriptions
              </h5>
              <div className={gridClass}>
                {comparedJobs.map((job) => (
                  <div
                    key={job.id}
                    className="p-3 bg-surface-50 dark:bg-surface-700 rounded-lg text-xs text-surface-600 dark:text-surface-400 max-h-40 overflow-y-auto"
                  >
                    {job.description || "No description available"}
                  </div>
                ))}
              </div>
            </div>
            <ModalFooter>
              <Button variant="secondary" onClick={onClose}>
                Close
              </Button>
            </ModalFooter>
          </>
        )}
      </div>
    </Modal>
  );
});

const CompareRow = memo(function CompareRow({
  label,
  values,
}: {
  label: string;
  values: string[];
}) {
  return (
    <tr>
      <th
        scope="row"
        className="py-2 pr-4 text-left font-medium text-surface-700 dark:text-surface-300"
      >
        {label}
      </th>
      {values.map((value, i) => (
        <td
          key={i}
          data-label={label}
          className="break-words px-4 py-2 text-surface-600 [overflow-wrap:anywhere] dark:text-surface-400"
        >
          {value}
        </td>
      ))}
    </tr>
  );
});
