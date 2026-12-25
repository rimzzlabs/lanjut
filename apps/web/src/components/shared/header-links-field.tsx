import {
  createHeaderLink,
  type LinkPlatform,
  MAX_HEADER_LINKS,
} from "@lanjut/resume/header-links";
import type { HeaderLink } from "@lanjut/resume/types";
import { Button } from "@lanjut/ui/components/button";
import {
  FieldDescription,
  FieldLegend,
  FieldSet,
} from "@lanjut/ui/components/field";
import { A } from "@mobily/ts-belt";
import { PlusIcon } from "@phosphor-icons/react";
import { useTranslations } from "use-intl";
import { HeaderLinksRow } from "./header-links-row";

/** A new link names the most asked-for platform that the list lacks. */
function nextPlatform(links: ReadonlyArray<HeaderLink>): LinkPlatform {
  const has = (platform: LinkPlatform) =>
    A.some(links, (link) => link.platform === platform);
  if (!has("linkedin")) return "linkedin";
  if (!has("website")) return "website";
  return "other";
}

interface HeaderLinksFieldProps {
  value: ReadonlyArray<HeaderLink>;
  onChange: (links: ReadonlyArray<HeaderLink>) => void;
  onBlur?: () => void;
}

/**
 * The header's links, for any field of work: LinkedIn, a portfolio, GitHub,
 * Behance, Google Scholar, and more. Up to `MAX_HEADER_LINKS`.
 */
export function HeaderLinksField(props: HeaderLinksFieldProps) {
  const t = useTranslations("editor.personal.links");
  const full = A.length(props.value) >= MAX_HEADER_LINKS;

  function update(id: string, next: HeaderLink) {
    props.onChange(
      A.map(props.value, (link) => (link.id === id ? next : link)),
    );
  }

  return (
    <FieldSet className="gap-3">
      <FieldLegend variant="label">{t("title")}</FieldLegend>
      <FieldDescription>
        {t("description", { max: MAX_HEADER_LINKS })}
      </FieldDescription>
      {!A.isEmpty(props.value) && (
        <ul className="flex flex-col gap-2">
          {props.value.map((link) => (
            <HeaderLinksRow
              key={link.id}
              link={link}
              onChange={(next) => update(link.id, next)}
              onRemove={() =>
                props.onChange(
                  A.reject(props.value, (item) => item.id === link.id),
                )
              }
              onBlur={props.onBlur}
            />
          ))}
        </ul>
      )}
      <Button
        type="button"
        variant="outline"
        className="self-start"
        disabled={full}
        onClick={() =>
          props.onChange(
            A.append(
              props.value,
              createHeaderLink(nextPlatform(props.value), ""),
            ),
          )
        }
      >
        <PlusIcon data-icon="inline-start" />
        {full ? t("full", { max: MAX_HEADER_LINKS }) : t("add")}
      </Button>
    </FieldSet>
  );
}
