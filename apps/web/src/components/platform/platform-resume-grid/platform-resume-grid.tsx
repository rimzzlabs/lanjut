import type { ResumeIndexEntry } from "@lanjut/resume";
import { AnimatePresence } from "motion/react";
import { PlatformResumeMotionItem } from "../platform-resume-motion-item";
import { PlatformResumeGridItem } from "./platform-resume-grid-item";

export function PlatformResumeGrid(props: {
  resumes: readonly ResumeIndexEntry[];
}) {
  return (
    <div className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,16rem),1fr))] gap-4">
      <AnimatePresence initial={false} mode="popLayout">
        {props.resumes.map((resume) => (
          <PlatformResumeMotionItem key={resume.id} as="div">
            <PlatformResumeGridItem resume={resume} />
          </PlatformResumeMotionItem>
        ))}
      </AnimatePresence>
    </div>
  );
}
