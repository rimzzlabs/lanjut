import type { Application } from "@lanjut/resume";
import { Button } from "@lanjut/ui/components/button";
import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
} from "@lanjut/ui/components/input-group";
import { MagnifyingGlassIcon, PlusIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { useTrackerSearch } from "@/hooks/use-tracker-search";
import { TrackerStageMenu } from "./tracker-stage-menu";

/**
 * Everything that acts on the list, in one row over it, as the library does:
 * search on the left, the stage menu and the one primary action on the right.
 * With no `applications` yet, search and the menu wait, disabled.
 */
export function TrackerToolbar(props: {
  applications?: ReadonlyArray<Application>;
  onCreate?: () => void;
}) {
  const t = useTranslations("tracker");
  const [query, setQuery] = useTrackerSearch();

  return (
    <div className="flex items-center gap-2">
      <InputGroup className="h-9 min-w-0 flex-1 sm:max-w-sm">
        <InputGroupAddon>
          <MagnifyingGlassIcon />
        </InputGroupAddon>
        <InputGroupInput
          value={query}
          onChange={(event) => void setQuery(event.target.value)}
          placeholder={t("toolbar.search")}
          aria-label={t("toolbar.search")}
          disabled={!props.applications}
        />
      </InputGroup>
      <div className="ml-auto flex shrink-0 items-center gap-2">
        {props.applications && (
          <TrackerStageMenu applications={props.applications} />
        )}
        <Button disabled={!props.onCreate} onClick={props.onCreate}>
          <PlusIcon data-icon="inline-start" />
          <span className="max-sm:sr-only">{t("newApplication")}</span>
        </Button>
      </div>
    </div>
  );
}
