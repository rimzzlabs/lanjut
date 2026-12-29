import { A } from "@mobily/ts-belt";
import { ResumeField } from "../../resume-field";
import { ResumeHeaderContact } from "../../resume-header-contact";
import { ResumeHeaderPhoto } from "../../resume-header-photo";
import { ResumeHeading } from "../../resume-heading";
import type { HeaderView } from "../../resume-preview";

export function SegarHeader(props: HeaderView) {
  return (
    <header className="flex items-start gap-4">
      <ResumeHeaderPhoto header={props} />
      <div>
        <ResumeHeading level={1} className="resume-name-3xl tracking-tight">
          <ResumeField part="name">{props.fullName}</ResumeField>
        </ResumeHeading>
        {props.headline && (
          <p className="mt-1 resume-name-sm font-semibold text-muted-foreground">
            <ResumeField part="headline">{props.headline}</ResumeField>
          </p>
        )}
        {A.isNotEmpty(props.contacts) && (
          <ul className="mt-2 flex flex-wrap gap-x-3 gap-y-1 resume-body-xs text-muted-foreground">
            {props.contacts.map((contact) => (
              <ResumeHeaderContact
                key={contact.id}
                showIcons={props.showIcons}
                {...contact}
              />
            ))}
          </ul>
        )}
      </div>
    </header>
  );
}
