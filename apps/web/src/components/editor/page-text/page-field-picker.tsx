import { PageDateMenu } from "./page-date-menu";
import { PageFieldPanel, type PageFieldPanelProps } from "./page-field-panel";
import { PageLevelMenu } from "./page-level-menu";

/** The list, the menu, or the popover of a printed value. */
export function PageFieldPicker(props: PageFieldPanelProps) {
  const { place, address } = props.target;
  if (address.kind !== "entry") return <PageFieldPanel {...props} />;
  if (place.part === "level") {
    return <PageLevelMenu {...props} address={address} />;
  }
  return <PageDateMenu {...props} address={address} />;
}
