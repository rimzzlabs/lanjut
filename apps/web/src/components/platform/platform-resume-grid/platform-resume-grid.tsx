import type { ResumeIndexEntry } from "@lanjut/resume";
import { AnimatePresence } from "motion/react";
import { PlatformResumeMotionItem } from "../platform-resume-motion-item";
import { PlatformResumeGridItem } from "./platform-resume-grid-item";

/**
 * Columns follow the width the collection has, not the window, because the
 * sidebar takes a share of it: 4 with the sidebar open on a laptop, 5 on a
 * wide screen. Put it inside an `@container`.
 */
export const RESUME_GRID =
  "grid grid-cols-2 gap-x-6 gap-y-10 @2xl:grid-cols-3 @4xl:grid-cols-4 @[88rem]:grid-cols-5";

export function PlatformResumeGrid(props: {
  resumes: readonly ResumeIndexEntry[];
  latestId: string | undefined;
}) {
  return (
    <div className="@container">
      <div className={RESUME_GRID}>
        <AnimatePresence initial={false} mode="popLayout">
          {props.resumes.map((resume) => (
            <PlatformResumeMotionItem key={resume.id} as="div">
              <PlatformResumeGridItem
                resume={resume}
                latest={resume.id === props.latestId}
              />
            </PlatformResumeMotionItem>
          ))}
        </AnimatePresence>
      </div>
    </div>
  );
}
