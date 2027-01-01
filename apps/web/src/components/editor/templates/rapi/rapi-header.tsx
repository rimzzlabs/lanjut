import { A } from "@mobily/ts-belt";
import { Fragment } from "react";
import { ResumeField } from "../../resume-field";
import { ResumeHeaderPhoto } from "../../resume-header-photo";
import { ResumeHeading } from "../../resume-heading";
import type { HeaderView } from "../../resume-preview";

export function RapiHeader(props: HeaderView) {
  return (
    <header className="flex items-start gap-4">
      <ResumeHeaderPhoto header={props} />
      <div>
        <ResumeHeading level={1} className="resume-name-2xl font-bold">
          <ResumeField part="name">{props.fullName}</ResumeField>
        </ResumeHeading>
        {props.headline && (
          <p className="mt-0.5 resume-name-sm text-muted-foreground">
            <ResumeField part="headline">{props.headline}</ResumeField>
          </p>
        )}
        {A.isNotEmpty(props.contacts) && (
          <p className="mt-1 resume-body-xs text-muted-foreground">
            {props.contacts.map((contact, index) => (
              <Fragment key={contact.id}>
                {index > 0 && <span aria-hidden> • </span>}
                <span className="whitespace-nowrap">
                  <ResumeField
                    part="contact"
                    itemId={contact.id}
                    href={contact.href}
                    className="underline"
                  >
                    {contact.value}
                  </ResumeField>
                </span>
              </Fragment>
            ))}
          </p>
        )}
      </div>
    </header>
  );
}
