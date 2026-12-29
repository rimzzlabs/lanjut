import { A } from "@mobily/ts-belt";
import { Fragment } from "react";
import { ResumeField } from "../../resume-field";
import { ResumeHeaderPhoto } from "../../resume-header-photo";
import { ResumeHeading } from "../../resume-heading";
import { ResumeOptionalLink } from "../../resume-optional-link";
import type { HeaderView } from "../../resume-preview";

export function LuasaHeader(props: HeaderView) {
  return (
    <header className="resume-rule flex items-start gap-4 border-l-2 border-foreground/80 pl-4">
      <ResumeHeaderPhoto header={props} />
      <div>
        <ResumeHeading
          level={1}
          className="font-serif resume-name-2xl uppercase tracking-[0.08em]"
        >
          <ResumeField part="name">{props.fullName}</ResumeField>
        </ResumeHeading>
        {props.headline && (
          <p className="mt-0.5 font-serif resume-name-sm text-muted-foreground">
            <ResumeField part="headline">{props.headline}</ResumeField>
          </p>
        )}
        {A.isNotEmpty(props.contacts) && (
          <p className="mt-1 resume-body-xs text-muted-foreground">
            {props.contacts.map((contact, index) => (
              <Fragment key={contact.id}>
                {index > 0 && <span aria-hidden> • </span>}
                <ResumeOptionalLink
                  href={contact.href}
                  className="underline"
                  wrapPlain
                >
                  {contact.value}
                </ResumeOptionalLink>
              </Fragment>
            ))}
          </p>
        )}
      </div>
    </header>
  );
}
