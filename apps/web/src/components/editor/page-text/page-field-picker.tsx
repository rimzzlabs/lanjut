import { lazy, Suspense } from "react";
import { PageDateMenu } from "./page-date-menu";
import { PageFieldPanel, type PageFieldPanelProps } from "./page-field-panel";
import { PageLevelMenu } from "./page-level-menu";

// Only a letter has a day, so the pages of a résumé load no calendar.
const PageDayPicker = lazy(() =>
  import("./page-day-picker").then((module) => ({
    default: module.PageDayPicker,
  })),
);

/** The list, the menu, the calendar, or the popover of a printed value. */
export function PageFieldPicker(props: PageFieldPanelProps) {
  const { place, address } = props.target;
  if (place.part === "letterDate") {
    return (
      <Suspense fallback={null}>
        <PageDayPicker {...props} />
      </Suspense>
    );
  }
  if (address.kind !== "entry") return <PageFieldPanel {...props} />;
  if (place.part === "level") {
    return <PageLevelMenu {...props} address={address} />;
  }
  return <PageDateMenu {...props} address={address} />;
}
