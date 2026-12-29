import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
} from "@lanjut/ui/components/input-group";
import { cn } from "@lanjut/ui/lib/utils";
import { MagnifyingGlassIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { useResumeSearchQuery } from "@/hooks/use-resume-search";

/** The library search, held in the address so a reload keeps it. */
export function PlatformResumeSearch(props: {
  className?: string;
  /** What it searches. The default is the résumés. */
  label?: string;
}) {
  const [query, setQuery] = useResumeSearchQuery();
  const t = useTranslations("platform.toolbar");
  const label = props.label ?? t("searchResume");

  return (
    <InputGroup id="tour-search-resume" className={cn("h-9", props.className)}>
      <InputGroupAddon>
        <MagnifyingGlassIcon />
      </InputGroupAddon>
      <InputGroupInput
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        placeholder={label}
        aria-label={label}
      />
    </InputGroup>
  );
}
