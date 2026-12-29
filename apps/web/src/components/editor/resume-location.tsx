import { ResumeField } from "./resume-field";

interface ResumeLocationProps {
  /** The company or institution before it on the line. */
  subject: string;
  location?: string;
}

/** The location of an entry, as `withLocation` joins it to its subject. */
export function ResumeLocation(props: ResumeLocationProps) {
  if (!props.location) return null;
  return (
    <>
      {props.subject && ", "}
      <ResumeField part="location">{props.location}</ResumeField>
    </>
  );
}
