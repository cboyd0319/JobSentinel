/** Shares browser resume runtime test setup and saved-match seeding. */

import { vi } from "vitest";
import { resetMockData } from "../../mocks/handlers";
import { mockRuntimeState, saveMockState } from "../../mocks/runtimeState";
import { matchResumeToJob } from "./resumeCommandHandlers";

export function setupResumeRuntimeMocks() {
  vi.useRealTimers();
  let localStore: Record<string, string> = {};
  vi.mocked(window.localStorage.getItem).mockImplementation(
    (key) => localStore[key] ?? null,
  );
  vi.mocked(window.localStorage.setItem).mockImplementation((key, value) => {
    localStore[key] = value;
  });
  vi.mocked(window.localStorage.removeItem).mockImplementation((key) => {
    delete localStore[key];
  });
  vi.mocked(window.localStorage.clear).mockImplementation(() => {
    localStore = {};
  });
  resetMockData();
}

/** Saves a match directly, because no renderer command creates one. */
export function seedMockResumeMatch<T>(resumeId: number, jobHash: string | undefined): T {
  const result = matchResumeToJob({ resumeId, jobHash }, mockRuntimeState);
  Object.assign(mockRuntimeState, result.state);
  saveMockState();
  return result.value as T;
}
