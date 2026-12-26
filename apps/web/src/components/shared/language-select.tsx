import { isLocale, routing } from "@lanjut/i18n/routing";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";
import { cn } from "@lanjut/ui/lib/utils";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { useLocaleSwitch } from "@/hooks/use-locale-switch";

/** The app language as a dropdown, so the list can grow past a few tabs. */
export function LanguageSelect(props: {
  size?: "sm" | "default";
  className?: string;
}) {
  const t = useTranslations("language");
  const { locale, switchLocale } = useLocaleSwitch();
  const items = A.map(routing.locales, (value) => ({
    value,
    label: t(value),
  }));

  return (
    <Select
      items={items}
      value={locale}
      onValueChange={(value) => {
        if (isLocale(value)) switchLocale(value);
      }}
    >
      <SelectTrigger
        size={props.size}
        aria-label={t("label")}
        className={cn("text-xs", props.className)}
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent
        alignItemWithTrigger={false}
        align="end"
        className="w-auto min-w-(--anchor-width)"
      >
        <SelectGroup>
          {items.map((item) => (
            <SelectItem key={item.value} value={item.value}>
              {item.label}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}
