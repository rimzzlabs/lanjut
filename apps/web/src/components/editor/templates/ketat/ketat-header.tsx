import { ResumeContactIcon } from "../../resume-contact-icon";
import { ResumeField } from "../../resume-field";
import { ResumeHeaderPhoto } from "../../resume-header-photo";
import { ResumeHeading } from "../../resume-heading";
import type { ContactView, HeaderView } from "../../resume-preview";

function KetatHeaderContact(props: ContactView & { showIcons: boolean }) {
  return (
    <li className="flex items-center justify-end gap-2">
      <ResumeField
        part="contact"
        itemId={props.id}
        href={props.href}
        className="underline"
        wrapPlain
      >
        {props.value}
      </ResumeField>
      <ResumeContactIcon
        kind={props.kind}
        platform={props.platform}
        show={props.showIcons}
        edge="end"
      />
    </li>
  );
}

export function KetatHeader(props: HeaderView) {
  return (
    <header className="flex flex-wrap items-start justify-between gap-6">
      <div className="flex min-w-0 items-start gap-4">
        <ResumeHeaderPhoto header={props} />
        <div className="min-w-0">
          <ResumeHeading
            level={1}
            className="font-serif resume-name-2xl uppercase tracking-wide"
          >
            <ResumeField part="name">{props.fullName}</ResumeField>
          </ResumeHeading>
          <p className="mt-1 font-serif resume-name-base text-muted-foreground">
            <ResumeField part="headline">{props.headline}</ResumeField>
          </p>
        </div>
      </div>

      <ul className="space-y-1.5 resume-body-xs">
        {props.contacts.map((contact) => (
          <KetatHeaderContact
            key={contact.id}
            showIcons={props.showIcons}
            {...contact}
          />
        ))}
      </ul>
    </header>
  );
}
