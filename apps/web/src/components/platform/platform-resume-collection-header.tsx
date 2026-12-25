import { PlatformResumeNewButton } from "./platform-resume-new-button";
import { PlatformResumeSearch } from "./platform-resume-search";
import { PlatformResumeViewMenu } from "./platform-resume-view-menu";

/**
 * Everything that acts on the collection, in one row over it: search on the
 * left, then the view menu (sort and layout) and the one primary action on
 * the right. All three share the button's height and radius. The
 * collection's name and count are for screen readers only.
 */
export function PlatformResumeCollectionHeader(props: {
  headingId: string;
  heading: string;
  /** Left out while the résumés load. */
  count?: number;
}) {
  return (
    <div className="flex items-center gap-2">
      <h2 id={props.headingId} className="sr-only">
        {props.heading}
        {props.count !== undefined && ` (${props.count})`}
      </h2>
      <PlatformResumeSearch className="min-w-0 flex-1 sm:max-w-sm" />
      <div className="ml-auto flex shrink-0 items-center gap-2">
        <PlatformResumeViewMenu />
        <PlatformResumeNewButton />
      </div>
    </div>
  );
}
