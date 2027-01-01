import { ResumeField } from "./resume-field";

interface ResumeDatesProps {
  startDate: string;
  endDate: string;
  separator?: string;
}

/** The two dates of an entry. Each one is a value of its own. */
export function ResumeDates(props: ResumeDatesProps) {
  return (
    <>
      <ResumeField part="startDate">{props.startDate}</ResumeField>
      {` ${props.separator ?? "–"} `}
      <ResumeField part="endDate">{props.endDate}</ResumeField>
    </>
  );
}
