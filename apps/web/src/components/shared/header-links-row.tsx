import {
  detectLinkPlatform,
  isLinkAddress,
  isLinkUnusable,
  isOffPrefix,
  type LinkPlatform,
  linkFromHandle,
  linkHandle,
  linkPrefix,
  switchLinkPlatform,
} from "@lanjut/resume/header-links";
import type { HeaderLink } from "@lanjut/resume/types";
import { Button } from "@lanjut/ui/components/button";
import { FieldError } from "@lanjut/ui/components/field";
import { S } from "@mobily/ts-belt";
import { XIcon } from "@phosphor-icons/react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useLinkPlatformName } from "@/hooks/use-link-platform-name";
import { LinkPlatformSelect } from "./link-platform-select";
import { PrefixedInput } from "./prefixed-input";
import { UrlInput } from "./url-input";

// Only a link that names no platform yet follows the address that is pasted.
const FOLLOWS_ADDRESS: ReadonlySet<LinkPlatform> = new Set([
  "website",
  "other",
]);

/** The platform a typed value names: a pasted address can switch any row. */
function platformOf(current: LinkPlatform, typed: string): LinkPlatform {
  if (FOLLOWS_ADDRESS.has(current) || isLinkAddress(typed)) {
    return detectLinkPlatform(typed, current);
  }
  return current;
}

/** The address to store for a typed value on the row's next platform. */
function typedUrl(link: HeaderLink, platform: LinkPlatform, typed: string) {
  if (linkPrefix(platform) === undefined) return typed;
  // An address saved off the start, and another site's address, stay whole.
  if (isOffPrefix(link.platform, link.url)) return typed;
  if (isOffPrefix(platform, typed)) return typed;
  return linkFromHandle(platform, typed);
}

interface HeaderLinksRowProps {
  link: HeaderLink;
  onChange: (link: HeaderLink) => void;
  /** No button to remove the link without it. */
  onRemove?: () => void;
  onBlur?: () => void;
}

/** One link: its platform, its address, and a way to remove it. */
export function HeaderLinksRow(props: HeaderLinksRowProps) {
  const { link } = props;
  const t = useTranslations("editor.personal.links");
  const platformName = useLinkPlatformName();
  const name = platformName(link.platform);
  // What the row held on each platform, so a switch there and back restores
  // the value the person typed.
  const held = useRef(new Map<LinkPlatform, string>());
  const [touched, setTouched] = useState(false);
  const unusable = touched && isLinkUnusable(link);

  function changeUrl(typed: string) {
    const platform = platformOf(link.platform, typed);
    props.onChange({ ...link, platform, url: typedUrl(link, platform, typed) });
  }

  function changePlatform(platform: LinkPlatform) {
    if (!S.isEmpty(S.trim(link.url))) held.current.set(link.platform, link.url);
    const remembered = held.current.get(platform);
    props.onChange(switchLinkPlatform(link, platform, remembered));
  }

  function blur() {
    setTouched(true);
    props.onBlur?.();
  }

  return (
    <li className="flex flex-col gap-1.5">
      <div className="flex items-center gap-2">
        <LinkPlatformSelect
          aria-label={t("platform")}
          value={link.platform}
          onChange={changePlatform}
        />
        <div className="min-w-0 flex-1">
          <HeaderLinksAddress
            link={link}
            label={t("urlFor", { name })}
            invalid={unusable}
            onChange={changeUrl}
            onBlur={blur}
          />
        </div>
        {props.onRemove && (
          <Button
            type="button"
            variant="ghost"
            size="icon"
            className="shrink-0 text-muted-foreground"
            aria-label={t("remove", { name })}
            onClick={props.onRemove}
          >
            <XIcon />
          </Button>
        )}
      </div>
      {unusable && <FieldError>{t("notAnAddress")}</FieldError>}
    </li>
  );
}

interface HeaderLinksAddressProps {
  link: HeaderLink;
  label: string;
  invalid: boolean;
  onChange: (typed: string) => void;
  onBlur?: () => void;
}

/**
 * The address after the platform's start, such as `github.com/`. An address
 * saved before its platform had a start shows whole, so typing never puts the
 * start in front of another address.
 */
function HeaderLinksAddress(props: HeaderLinksAddressProps) {
  const { link } = props;
  const t = useTranslations("editor.personal.links");
  const prefix = linkPrefix(link.platform);

  if (prefix === undefined || isOffPrefix(link.platform, link.url)) {
    return (
      <UrlInput
        aria-label={props.label}
        aria-invalid={props.invalid}
        value={link.url}
        placeholder={t("urlPlaceholder")}
        onChange={props.onChange}
        onBlur={props.onBlur}
      />
    );
  }
  return (
    <PrefixedInput
      aria-label={props.label}
      prefix={prefix}
      value={linkHandle(link.platform, link.url)}
      placeholder={t("handlePlaceholder")}
      onChange={props.onChange}
      onBlur={props.onBlur}
    />
  );
}
