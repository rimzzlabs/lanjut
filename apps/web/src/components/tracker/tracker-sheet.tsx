import type { Application } from "@lanjut/resume";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@lanjut/ui/components/sheet";
import { A, O } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import {
  NEW_APPLICATION,
  useTrackerSelection,
} from "@/hooks/use-tracker-selection";
import { TrackerForm } from "./tracker-form";
import { TrackerStageBadge } from "./tracker-stage-badge";

/** The application the `application` param names, None for a new one. */
function selected(
  applications: ReadonlyArray<Application>,
  selection: string,
): O.Option<Application> {
  return A.find(applications, (item) => item.id === selection);
}

/**
 * An open application leads with what it is and where it stands; a new one
 * says what the form keeps.
 */
function TrackerSheetHeader(props: { application: O.Option<Application> }) {
  const t = useTranslations("tracker.form");

  return (
    <SheetHeader className="border-b pr-12">
      {O.match(
        props.application,
        (application) => (
          <>
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
              <SheetTitle className="font-brand text-xl font-bold tracking-[-0.02em]">
                {application.role}
              </SheetTitle>
              <TrackerStageBadge stage={application.stage} />
            </div>
            <SheetDescription>{application.company}</SheetDescription>
          </>
        ),
        () => (
          <>
            <SheetTitle className="font-brand text-xl font-bold tracking-[-0.02em]">
              {t("newTitle")}
            </SheetTitle>
            <SheetDescription>{t("sheetDescription")}</SheetDescription>
          </>
        ),
      )}
    </SheetHeader>
  );
}

export function TrackerSheet(props: {
  applications: ReadonlyArray<Application>;
}) {
  const [selection, setSelection] = useTrackerSelection();
  const isNew = selection === NEW_APPLICATION;
  const application = selected(props.applications, selection);
  const open = isNew || O.isSome(application);
  const editing = O.toNullable(application);

  function close() {
    void setSelection("");
  }

  return (
    <Sheet open={open} onOpenChange={(next) => !next && close()}>
      <SheetContent className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-xl">
        <TrackerSheetHeader application={application} />
        {open && (
          <TrackerForm key={selection} application={editing} onDone={close} />
        )}
      </SheetContent>
    </Sheet>
  );
}
