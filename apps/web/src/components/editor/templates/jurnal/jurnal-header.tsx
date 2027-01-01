import { A } from "@mobily/ts-belt";
import { Fragment } from "react";
import { ResumeField } from "../../resume-field";
import { ResumeHeaderPhoto } from "../../resume-header-photo";
import { ResumeHeading } from "../../resume-heading";
import type { HeaderView } from "../../resume-preview";

export function JurnalHeader(props: HeaderView) {
  return (
    <header className="flex items-start gap-4 font-serif">
      <ResumeHeaderPhoto header={props} />
      <div>
        <ResumeHeading level={1} className="resume-name-3xl">
          <ResumeField part="name">{props.fullName}</ResumeField>
        </ResumeHeading>
        {props.headline && (
          <p className="mt-0.5 resume-name-sm italic text-muted-foreground">
            <ResumeField part="headline">{props.headline}</ResumeField>
          </p>
        )}
        {A.isNotEmpty(props.contacts) && (
          <p className="mt-1.5 resume-body-xs text-muted-foreground">
            {props.contacts.map((contact, index) => (
              <Fragment key={contact.id}>
                {index > 0 && <span aria-hidden> · </span>}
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
