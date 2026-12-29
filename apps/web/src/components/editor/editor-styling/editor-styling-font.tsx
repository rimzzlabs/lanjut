import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { FONT_LABELS, FONTS, type FontCategory } from "@/lib/fonts";
import { withoutKeys } from "./styling-values";

const CATEGORIES: FontCategory[] = ["sans", "serif", "mono"];
const GROUP_KEY = {
  sans: "fontSans",
  serif: "fontSerif",
  mono: "fontMono",
} as const;

/** Sentinel Select value for "no override"; the document stores no font id. */
const TEMPLATE_DEFAULT = "template-default";

export function EditorStylingFont() {
  const hasOpen = useOpenState((state) => state.open !== null);
  const font = useOpenState((state) => state.open?.font ?? TEMPLATE_DEFAULT);
  const { update } = useOpenDocument();
  const t = useTranslations("editor.layout");

  if (!hasOpen) return null;

  // base-ui's Select.Value renders the raw value unless the root gets a
  // value-to-label mapping.
  const items = {
    [TEMPLATE_DEFAULT]: t("templateDefault"),
    ...FONT_LABELS,
  };

  const onValueChange = (value: string | null) => {
    if (!value) return;
    update((document) => {
      if (value === TEMPLATE_DEFAULT) return withoutKeys(document, ["font"]);
      return { ...document, font: value };
    });
  };

  return (
    <div className="flex items-center justify-between gap-3">
      <span
        id="document-font-label"
        className="shrink-0 text-sm text-muted-foreground"
      >
        {t("documentFont")}
      </span>
      <Select value={font} onValueChange={onValueChange} items={items}>
        <SelectTrigger aria-labelledby="document-font-label">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectGroup>
            <SelectItem value={TEMPLATE_DEFAULT}>
              {t("templateDefault")}
            </SelectItem>
          </SelectGroup>
          {CATEGORIES.map((category) => (
            <SelectGroup key={category}>
              <SelectLabel>{t(GROUP_KEY[category])}</SelectLabel>
              {A.filter(FONTS, (font) => font.category === category).map(
                (font) => (
                  <SelectItem key={font.id} value={font.id}>
                    {FONT_LABELS[font.id]}
                  </SelectItem>
                ),
              )}
            </SelectGroup>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
