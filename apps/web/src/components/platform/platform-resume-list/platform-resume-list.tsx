import type { ResumeIndexEntry } from "@lanjut/resume";
import { AnimatePresence } from "motion/react";
import { PlatformResumeMotionItem } from "../platform-resume-motion-item";
import { PlatformResumeListItem } from "./platform-resume-list-item";

export function PlatformResumeList(props: {
  resumes: readonly ResumeIndexEntry[];
  latestId: string | undefined;
}) {
  return (
    <ul className="-mx-2 flex flex-col gap-1">
      <AnimatePresence initial={false} mode="popLayout">
        {props.resumes.map((resume) => (
          <PlatformResumeMotionItem key={resume.id} as="li">
            <PlatformResumeListItem
              resume={resume}
              latest={resume.id === props.latestId}
            />
          </PlatformResumeMotionItem>
        ))}
      </AnimatePresence>
    </ul>
  );
}
