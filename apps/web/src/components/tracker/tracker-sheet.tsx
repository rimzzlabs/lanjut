import type { Application } from "@lanjut/resume";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@lanjut/ui/components/sheet";
import { O } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useTrackerSelection } from "@/hooks/use-tracker-selection";
import { NEW_APPLICATION, trackerSheet } from "@/lib/tracker-sheet";
import { TrackerCompanyMark } from "./tracker-company-mark";
import { TrackerForm } from "./tracker-form";

/** An open application leads with its role and company; a new one says where it is kept. */
function TrackerSheetHeader(props: { application: O.Option<Application> }) {
  const t = useTranslations("tracker.form");
  const title = O.mapWithDefault(
    props.application,
    t("newTitle"),
    (application) => application.role,
  );
  const description = O.mapWithDefault(
    props.application,
    t("newDescription"),
    (application) => application.company,
  );

  const mark = O.match(
    props.application,
    (application) => (
      <TrackerCompanyMark
        company={application.company}
        companyUrl={application.companyUrl}
        className="size-11"
      />
    ),
    () => null,
  );

  return (
    <SheetHeader className="flex-row items-center gap-3 pr-12">
      {mark}
      <div className="flex min-w-0 flex-col gap-0.5">
        <SheetTitle className="truncate font-brand text-xl font-bold tracking-[-0.02em]">
          {title}
        </SheetTitle>
        <SheetDescription className="truncate">{description}</SheetDescription>
      </div>
    </SheetHeader>
  );
}

/** A new application starts at its first field; an open one starts at the top. */
function focusRole(): HTMLElement | true {
  return document.getElementById("tracker-role") ?? true;
}

export function TrackerSheet(props: {
  applications: ReadonlyArray<Application>;
}) {
  const [selection, setSelection] = useTrackerSelection();
  const [createdId, setCreatedId] = useState("");
  const { open, application, formKey } = trackerSheet({
    applications: props.applications,
    selection,
    createdId,
  });

  // The form waits for the address: a move to the letter must find the id in
  // the entry that Back returns to.
  async function onCreated(id: string) {
    setCreatedId(id);
    // The save of a sheet that closes must not open it again.
    await setSelection((now) => (now === NEW_APPLICATION ? id : now), {
      history: "replace",
    });
  }

  function close() {
    setCreatedId("");
    void setSelection("");
  }

  return (
    <Sheet open={open} onOpenChange={(next) => !next && close()}>
      <SheetContent
        initialFocus={formKey === NEW_APPLICATION ? focusRole : true}
        className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-xl"
      >
        <TrackerSheetHeader application={application} />
        {open && (
          <TrackerForm
            key={formKey}
            application={O.toNullable(application) ?? null}
            onCreated={onCreated}
            onDone={close}
          />
        )}
      </SheetContent>
    </Sheet>
  );
}
