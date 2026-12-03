// Prepares the browser development runtime by installing the command mocks.

import { setupMocking } from "./mocks";

export async function prepareDevelopmentRuntime(): Promise<void> {
  await setupMocking();
}
