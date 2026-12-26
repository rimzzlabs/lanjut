import type { Application, ResumeIndexEntry } from "@lanjut/resume";
import { A } from "@mobily/ts-belt";
import { useResumeStore } from "@/lib/store";
import { TrackerListItem } from "./tracker-list-item";

function resumeFor(
  index: ReadonlyArray<ResumeIndexEntry>,
  application: Application,
) {
  return A.find(index, (entry) => entry.id === application.resumeId);
}

export function TrackerList(props: {
  applications: ReadonlyArray<Application>;
  onOpen: (id: string) => void;
}) {
  const index = useResumeStore((state) => state.index);

  return (
    <ul className="flex flex-col gap-3">
      {props.applications.map((application) => (
        <TrackerListItem
          key={application.id}
          application={application}
          resume={resumeFor(index, application)}
          onOpen={props.onOpen}
        />
      ))}
    </ul>
  );
}
