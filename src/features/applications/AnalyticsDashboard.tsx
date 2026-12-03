/** Renders application analytics charts and summary statistics. */

import type { Dispatch, SetStateAction } from "react";
import { Bar } from "recharts/es6/cartesian/Bar";
import { CartesianGrid } from "recharts/es6/cartesian/CartesianGrid";
import { XAxis } from "recharts/es6/cartesian/XAxis";
import { YAxis } from "recharts/es6/cartesian/YAxis";
import { BarChart } from "recharts/es6/chart/BarChart";
import { PieChart } from "recharts/es6/chart/PieChart";
import { Legend } from "recharts/es6/component/Legend";
import { ResponsiveContainer } from "recharts/es6/component/ResponsiveContainer";
import { Tooltip } from "recharts/es6/component/Tooltip";
import { Cell } from "recharts/es6/component/Cell";
import { Pie } from "recharts/es6/polar/Pie";
import {
  getCurrentWeekApplications,
  STATUS_COLORS,
  STATUS_LABELS,
  type ApplicationStats,
  type WeeklyGoal,
} from "./analyticsPanelModel";
import {
  ApplicationIcon,
  ExportIcon,
  InProgressIcon,
  MetricCard,
  OfferIcon,
  ResponseIcon,
} from "./analyticsPanelComponents";

interface AnalyticsDashboardProps {
  goalInput: string;
  handleExportCSV: () => void;
  handleSetGoal: () => void;
  setGoalInput: Dispatch<SetStateAction<string>>;
  setShowGoalInput: Dispatch<SetStateAction<boolean>>;
  showGoalInput: boolean;
  stats: ApplicationStats;
  weeklyGoal: WeeklyGoal | null;
}

export function AnalyticsDashboard({
  goalInput,
  handleExportCSV,
  handleSetGoal,
  setGoalInput,
  setShowGoalInput,
  showGoalInput,
  stats,
  weeklyGoal,
}: AnalyticsDashboardProps) {
  // Prepare pie chart data
  const pieData = Object.entries(stats.by_status)
    .filter(([, count]) => count > 0)
    .map(([status, count]) => ({
      name: STATUS_LABELS[status] || status,
      value: count,
      color: STATUS_COLORS[status] || "#6B7280",
    }));

  // Prepare funnel data (application stages)
  const funnelData = [
    { name: "Applied", value: stats.by_status.applied + stats.by_status.screening_call + stats.by_status.phone_interview + stats.by_status.technical_interview + stats.by_status.onsite_interview + stats.by_status.offer_received + stats.by_status.offer_accepted + stats.by_status.offer_rejected + stats.by_status.rejected + stats.by_status.ghosted },
    { name: "Screening", value: stats.by_status.screening_call + stats.by_status.phone_interview + stats.by_status.technical_interview + stats.by_status.onsite_interview + stats.by_status.offer_received + stats.by_status.offer_accepted + stats.by_status.offer_rejected + stats.by_status.rejected },
    { name: "Interview", value: stats.by_status.phone_interview + stats.by_status.technical_interview + stats.by_status.onsite_interview + stats.by_status.offer_received + stats.by_status.offer_accepted + stats.by_status.offer_rejected },
    { name: "Onsite", value: stats.by_status.onsite_interview + stats.by_status.offer_received + stats.by_status.offer_accepted + stats.by_status.offer_rejected },
    { name: "Offers", value: stats.by_status.offer_received + stats.by_status.offer_accepted + stats.by_status.offer_rejected },
  ].filter((d) => d.value > 0);

  return (
    <div className="space-y-6">
          <div className="flex flex-wrap items-center justify-end gap-3">
            <button
              onClick={handleExportCSV}
              className="flex items-center gap-1 rounded-lg bg-surface-100 px-3 py-1.5 text-sm text-surface-700 transition-colors hover:bg-surface-200 dark:bg-surface-700 dark:text-surface-300 dark:hover:bg-surface-600"
              title="Download application summary"
            >
              <ExportIcon />
              Download
            </button>
          </div>

          {/* Key Metrics */}
          <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
            <MetricCard
              label="Total Applications"
              value={stats.total.toString()}
              icon={<ApplicationIcon />}
            />
            <MetricCard
              label="Employer replies"
              value={`${stats.response_rate.toFixed(1)}%`}
              icon={<ResponseIcon />}
              sublabel="Got a response"
            />
            <MetricCard
              label="Offers received"
              value={`${stats.offer_rate.toFixed(1)}%`}
              icon={<OfferIcon />}
              sublabel="Received offer"
            />
            <MetricCard
              label="In Progress"
              value={(
                stats.by_status.applied +
                stats.by_status.screening_call +
                stats.by_status.phone_interview +
                stats.by_status.technical_interview +
                stats.by_status.onsite_interview
              ).toString()}
              icon={<InProgressIcon />}
              sublabel="Active applications"
            />
          </div>

          {/* Charts Grid */}
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            {/* Application Status */}
            <div className="bg-surface-50 dark:bg-surface-700 rounded-lg p-4">
              <h3 className="font-medium text-surface-800 dark:text-surface-200 mb-4">
                Application Status
              </h3>
              {pieData.length > 0 ? (
                <ResponsiveContainer width="100%" height={250}>
                  <PieChart>
                    <Pie
                      data={pieData}
                      cx="50%"
                      cy="50%"
                      outerRadius={80}
                      dataKey="value"
                      label={({ name, percent }) => {
                        const pct = (percent ?? 0) * 100;
                        const display = pct > 0 && pct < 1 ? "< 1" : pct.toFixed(0);
                        return `${name} ${display}%`;
                      }}
                      labelLine={false}
                    >
                      {pieData.map((entry, index) => (
                        <Cell key={`cell-${index}`} fill={entry.color} />
                      ))}
                    </Pie>
                    <Tooltip />
                    <Legend />
                  </PieChart>
                </ResponsiveContainer>
              ) : (
                <div className="h-[250px] flex items-center justify-center text-surface-400">
                  No application data yet
                </div>
              )}
            </div>

            {/* Application progress */}
            <div className="bg-surface-50 dark:bg-surface-700 rounded-lg p-4">
              <h3 className="font-medium text-surface-800 dark:text-surface-200 mb-4">
                Application Progress
              </h3>
              {funnelData.length > 0 ? (
                <ResponsiveContainer width="100%" height={250}>
                  <BarChart data={funnelData} layout="vertical">
                    <CartesianGrid strokeDasharray="3 3" />
                    <XAxis type="number" />
                    <YAxis dataKey="name" type="category" width={80} />
                    <Tooltip />
                    <Bar dataKey="value" fill="#3B82F6" radius={[0, 4, 4, 0]} />
                  </BarChart>
                </ResponsiveContainer>
              ) : (
                <div className="h-[250px] flex items-center justify-center text-surface-400">
                  No progress data yet
                </div>
              )}
            </div>
          </div>

          {/* Weekly Applications */}
          {stats.weekly_applications.length > 0 && (
            <div className="bg-surface-50 dark:bg-surface-700 rounded-lg p-4">
              <h3 className="font-medium text-surface-800 dark:text-surface-200 mb-4">
                Weekly Applications (Last 12 Weeks)
              </h3>
              <ResponsiveContainer width="100%" height={200}>
                <BarChart data={stats.weekly_applications}>
                  <CartesianGrid strokeDasharray="3 3" />
                  <XAxis
                    dataKey="week"
                    tickFormatter={(w) => w.split("-")[1] || w}
                  />
                  <YAxis allowDecimals={false} />
                  <Tooltip
                    labelFormatter={(w) => `Week ${String(w).split("-")[1] || String(w)}`}
                  />
                  <Bar dataKey="count" fill="#10B981" radius={[4, 4, 0, 0]} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          )}

          {/* Weekly application plan */}
          <div className="bg-surface-50 dark:bg-surface-700 rounded-lg p-4">
            <div className="flex items-center justify-between mb-3">
              <h3 className="font-medium text-surface-800 dark:text-surface-200">
                Weekly Application Plan
              </h3>
              <button
                onClick={() => setShowGoalInput(!showGoalInput)}
                className="text-sm text-sentinel-600 dark:text-sentinel-400 hover:underline"
              >
                {weeklyGoal ? 'Edit Plan' : 'Set Plan'}
              </button>
            </div>
            {showGoalInput ? (
              <div className="flex items-center gap-2 mb-3">
                <input
                  type="number"
                  value={goalInput}
                  onChange={(e) => setGoalInput(e.target.value)}
                  placeholder="Applications per week"
                  aria-label="Weekly application plan"
                  min={1}
                  className="flex-1 px-3 py-2 text-sm border border-surface-300 dark:border-surface-600 rounded-lg bg-white dark:bg-surface-800 text-surface-900 dark:text-white"
                />
                <button
                  onClick={handleSetGoal}
                  className="px-3 py-2 text-sm bg-sentinel-500 text-white rounded-lg hover:bg-sentinel-600"
                >
                  Save
                </button>
                <button
                  onClick={() => { setShowGoalInput(false); setGoalInput(''); }}
                  className="px-3 py-2 text-sm text-surface-500 hover:text-surface-700"
                >
                  Cancel
                </button>
              </div>
            ) : null}
            {weeklyGoal ? (
              <div>
                <div className="flex items-baseline justify-between mb-2">
                  <span className="text-2xl font-bold text-surface-900 dark:text-white">
                    {getCurrentWeekApplications(stats.weekly_applications)} / {weeklyGoal.target}
                  </span>
                  <span className="text-sm text-surface-500">
                    {(() => {
                      const pct = (getCurrentWeekApplications(stats.weekly_applications) / weeklyGoal.target) * 100;
                      if (pct === 0) return "0%";
                      if (pct > 0 && pct < 1) return "< 1%";
                      return `${Math.round(pct)}%`;
                    })()} complete
                  </span>
                </div>
                <div className="h-3 bg-surface-200 dark:bg-surface-600 rounded-full overflow-hidden">
                  <div
                    className={`h-full rounded-full transition-all ${
                      getCurrentWeekApplications(stats.weekly_applications) >= weeklyGoal.target
                        ? 'bg-green-500'
                        : 'bg-sentinel-500'
                    }`}
                    style={{
                      width: `${Math.min(100, (getCurrentWeekApplications(stats.weekly_applications) / weeklyGoal.target) * 100)}%`,
                    }}
                  />
                </div>
                {getCurrentWeekApplications(stats.weekly_applications) >= weeklyGoal.target && (
                  <p className="text-sm text-green-600 dark:text-green-400 mt-2">
                    Planned applications reached this week.
                  </p>
                )}
              </div>
            ) : (
              <p className="text-sm text-surface-500 dark:text-surface-400">
                Set a weekly plan to pace your applications
              </p>
            )}
          </div>

          {/* Status Breakdown */}
          <div className="bg-surface-50 dark:bg-surface-700 rounded-lg p-4">
            <h3 className="font-medium text-surface-800 dark:text-surface-200 mb-4">
              Status Details
            </h3>
            <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-3">
              {Object.entries(stats.by_status).map(([status, count]) => (
                <div
                  key={status}
                  className="flex items-center gap-2 p-2 bg-white dark:bg-surface-600 rounded"
                >
                  <div
                    className="w-3 h-3 rounded-full"
                    style={{ backgroundColor: STATUS_COLORS[status] }}
                  />
                  <div>
                    <div className="text-xs text-surface-500 dark:text-surface-400">
                      {STATUS_LABELS[status]}
                    </div>
                    <div className="font-medium text-surface-800 dark:text-surface-200">
                      {count}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>
    </div>
  );
}
