// The window for the test report, loaded when it is opened for the first time.
import { Suspense, lazy } from "react";
import { useAppEvent } from "../lib/hooks";
import { useStore } from "../lib/store";
import { openTestReport, testReportStore } from "../state/testReport";

const TestReportDialog = lazy(() => import("./TestReportDialog"));

export function TestReportHost() {
  const run = useStore(testReportStore, (s) => s.open);
  useAppEvent<string>("dev:page", (name) => {
    if (name === "test-report") openTestReport();
  });
  return run ? (
    <Suspense fallback={null}>
      <TestReportDialog run={run} />
    </Suspense>
  ) : null;
}
