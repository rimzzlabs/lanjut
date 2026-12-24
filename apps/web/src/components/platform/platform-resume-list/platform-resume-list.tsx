import type { ResumeIndexEntry } from "@lanjut/resume";
import { AnimatePresence } from "motion/react";
import { PlatformResumeMotionItem } from "../platform-resume-motion-item";
import { PlatformResumeListItem } from "./platform-resume-list-item";

export function PlatformResumeList(props: {
  resumes: readonly ResumeIndexEntry[];
}) {
  return (
    <ul className="flex flex-col gap-1 rounded-xl bg-card p-1.5 ring-1 ring-foreground/10">
      <AnimatePresence initial={false} mode="popLayout">
        {props.resumes.map((resume) => (
          <PlatformResumeMotionItem key={resume.id} as="li">
            <PlatformResumeListItem resume={resume} />
          </PlatformResumeMotionItem>
        ))}
      </AnimatePresence>
    </ul>
  );
}
