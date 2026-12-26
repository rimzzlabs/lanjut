import {
  TEMPLATE_FIELDS,
  type TemplateField,
} from "@lanjut/resume/template-presets";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";
import { A } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";

/** Switches the preview to another field of work, on that field's first preset. */
export function PlatformTemplateFieldSelect(props: {
  value: TemplateField;
  onValueChange: (field: TemplateField) => void;
}) {
  const t = useTranslations("platform.templates");
  const items = A.map(TEMPLATE_FIELDS, (field) => ({
    value: field,
    label: t(`fields.${field}.title`),
  }));

  return (
    <Select
      items={items}
      value={props.value}
      onValueChange={(value) => props.onValueChange(value as TemplateField)}
    >
      <SelectTrigger aria-label={t("fieldLabel")} className="min-w-0 flex-1">
        <SelectValue />
      </SelectTrigger>
      <SelectContent alignItemWithTrigger={false} align="start">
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
