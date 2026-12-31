import {
  LINK_PLATFORMS,
  type LinkPlatform,
  type LinkPlatformGroup,
} from "@lanjut/resume/header-links";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";
import { cn } from "@lanjut/ui/lib/utils";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { useLinkPlatformName } from "@/hooks/use-link-platform-name";
import { LINK_PLATFORM_ICONS } from "./link-platform-icons";
import { SELECT_ON_GREY } from "./select-ground";

const GROUPS: ReadonlyArray<LinkPlatformGroup> = [
  "general",
  "software",
  "creative",
  "media",
  "research",
  "other",
];

interface LinkPlatformSelectProps {
  value: LinkPlatform;
  onChange: (platform: LinkPlatform) => void;
  "aria-label": string;
}

/**
 * The platform of one link. The trigger shows its icon, and the list groups
 * the platforms by field of work, each with its icon and name.
 */
export function LinkPlatformSelect(props: LinkPlatformSelectProps) {
  const t = useTranslations("editor.personal.links");
  const platformName = useLinkPlatformName();
  const items = A.map(LINK_PLATFORMS, (item) => ({
    value: item.id,
    label: platformName(item.id),
  }));

  return (
    <Select
      items={items}
      value={props.value}
      onValueChange={(value) => props.onChange(value as LinkPlatform)}
    >
      <SelectTrigger
        aria-label={`${props["aria-label"]}: ${platformName(props.value)}`}
        className={cn("shrink-0", SELECT_ON_GREY)}
      >
        <SelectValue>
          {(value: LinkPlatform) => <LinkPlatformIcon platform={value} />}
        </SelectValue>
      </SelectTrigger>
      {/* The trigger shows the icon alone, so the list takes its own width
          and opens below it, not over it. */}
      <SelectContent
        align="start"
        alignItemWithTrigger={false}
        className="w-60"
      >
        {GROUPS.map((group) => (
          <SelectGroup key={group}>
            <SelectLabel>{t(`groups.${group}`)}</SelectLabel>
            {A.filter(LINK_PLATFORMS, (item) => item.group === group).map(
              (item) => (
                <SelectItem key={item.id} value={item.id}>
                  <LinkPlatformOption
                    platform={item.id}
                    name={platformName(item.id)}
                  />
                </SelectItem>
              ),
            )}
          </SelectGroup>
        ))}
      </SelectContent>
    </Select>
  );
}

function LinkPlatformIcon(props: { platform: LinkPlatform }) {
  const Icon = LINK_PLATFORM_ICONS[props.platform];
  return <Icon aria-hidden className="size-4 shrink-0" />;
}

function LinkPlatformOption(props: { platform: LinkPlatform; name: string }) {
  return (
    <span className="flex min-w-0 items-center gap-2">
      <LinkPlatformIcon platform={props.platform} />
      <span className="truncate">{props.name}</span>
    </span>
  );
}
