import type { Application, ResumeIndexEntry } from "@lanjut/resume";
import { A } from "@mobily/ts-belt";
import { AnimatePresence } from "motion/react";
import type { ReactNode } from "react";
import { PlatformResumeMotionItem } from "@/components/platform/platform-resume-motion-item";
import { useResumeStore } from "@/lib/store";
import { TrackerCard } from "./tracker-card";

function resumeFor(
  index: ReadonlyArray<ResumeIndexEntry>,
  application: Application,
) {
  return A.find(index, (entry) => entry.id === application.resumeId);
}

/**
 * The applications the stage and the search leave. A new filter moves each row to its
 * next place, and the rows it drops fade out.
 */
export function TrackerList(props: {
  applications: ReadonlyArray<Application>;
  onOpen: (id: string) => void;
  /** What shows when the filter or the search leaves nothing. */
  empty: ReactNode;
}) {
  const index = useResumeStore((state) => state.index);

  return (
    <>
      <ul className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,26rem),1fr))] gap-3">
        <AnimatePresence initial={false} mode="popLayout">
          {props.applications.map((application) => (
            <PlatformResumeMotionItem key={application.id} as="li">
              <TrackerCard
                application={application}
                resume={resumeFor(index, application)}
                onOpen={props.onOpen}
              />
            </PlatformResumeMotionItem>
          ))}
        </AnimatePresence>
      </ul>
      {A.isEmpty(props.applications) && props.empty}
    </>
  );
}
