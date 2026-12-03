/** Routes browser-development salary benchmark and negotiation commands. */

import {
  generateMockNegotiationScript,
  getMockSalaryBenchmark,
} from "../../../features/salary/mockHandlers";

export interface MockSalaryCommandResult {
  handled: boolean;
  value: unknown;
}

export function handleMockSalaryCommand(
  command: string,
  args?: Record<string, unknown>,
): MockSalaryCommandResult {
  switch (command) {
    case "get_salary_benchmark":
      return { handled: true, value: getMockSalaryBenchmark(args) };
    case "generate_negotiation_script":
      return { handled: true, value: generateMockNegotiationScript(args) };
    default:
      return { handled: false, value: undefined };
  }
}
