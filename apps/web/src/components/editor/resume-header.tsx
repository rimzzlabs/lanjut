import { ResumeField } from "./resume-field";
import { ResumeHeaderContact } from "./resume-header-contact";
import { ResumeHeaderPhoto } from "./resume-header-photo";
import { ResumeHeading } from "./resume-heading";
import type { HeaderView } from "./resume-preview";

export function ResumeHeader(props: HeaderView) {
  return (
    <header className="flex flex-wrap items-start justify-between gap-4">
      <div className="flex items-start gap-4">
        <ResumeHeaderPhoto header={props} />
        <div>
          <ResumeHeading
            level={1}
            className="resume-name-xl font-bold tracking-tight"
          >
            <ResumeField part="name">{props.fullName}</ResumeField>
          </ResumeHeading>
          <p className="mt-1 text-muted-foreground resume-name-sm">
            <ResumeField part="headline">{props.headline}</ResumeField>
          </p>
        </div>
      </div>

      <ul className="space-y-1 resume-body-xs">
        {props.contacts.map((contact) => (
          <ResumeHeaderContact
            key={contact.id}
            showIcons={props.showIcons}
            {...contact}
          />
        ))}
      </ul>
    </header>
  );
}
