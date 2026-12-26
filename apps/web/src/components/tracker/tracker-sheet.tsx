import type { Application } from "@lanjut/resume";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@lanjut/ui/components/sheet";
import { A, O } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import {
  NEW_APPLICATION,
  useTrackerSelection,
} from "@/hooks/use-tracker-selection";
import { TrackerCompanyMark } from "./tracker-company-mark";
import { TrackerForm } from "./tracker-form";

/** The application the `application` param names, None for a new one. */
function selected(
  applications: ReadonlyArray<Application>,
  selection: string,
): O.Option<Application> {
  return A.find(applications, (item) => item.id === selection);
}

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
  const isNew = selection === NEW_APPLICATION;
  // A new application keeps its form after its first save; the header
  // follows the saved copy.
  const [createdId, setCreatedId] = useState("");
  const shown = isNew ? createdId : selection;
  const application = selected(props.applications, shown);
  const open = isNew || O.isSome(application);
  const editing = isNew ? null : O.toNullable(application);

  function close() {
    setCreatedId("");
    void setSelection("");
  }

  return (
    <Sheet open={open} onOpenChange={(next) => !next && close()}>
      <SheetContent
        initialFocus={isNew ? focusRole : true}
        className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-xl"
      >
        <TrackerSheetHeader application={application} />
        {open && (
          <TrackerForm
            key={selection}
            application={editing}
            onCreated={setCreatedId}
            onDone={close}
          />
        )}
      </SheetContent>
    </Sheet>
  );
}
