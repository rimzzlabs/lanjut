import { Button } from "@lanjut/ui/components/button";
import { Field, FieldError } from "@lanjut/ui/components/field";
import { Input } from "@lanjut/ui/components/input";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@lanjut/ui/components/select";
import { cn } from "@lanjut/ui/lib/utils";
import { TrashIcon } from "@phosphor-icons/react";
import { type Control, Controller } from "react-hook-form";
import { useTranslations } from "use-intl";
import { SELECT_ON_GREY } from "@/components/shared/select-ground";
import { SortableItem } from "@/components/shared/sortable-list";
import type { LanguagesFormValues } from "../resume-form-adapter-lists";
import { useLevelItems } from "../use-level-items";

interface EditorSectionLanguagesFormItemProps {
  id: string;
  index: number;
  showProficiency: boolean;
  control: Control<LanguagesFormValues>;
  onRemoveField: (index: number) => void;
}

export function EditorSectionLanguagesFormItem(
  props: EditorSectionLanguagesFormItemProps,
) {
  const t = useTranslations("editor.languages");
  const levels = useLevelItems("languages");

  return (
    <SortableItem id={props.id} handleLabel={t("reorder")}>
      <div className="flex flex-col md:flex-row md:items-center gap-2">
        <div
          data-proficiency={props.showProficiency}
          className="flex items-center gap-2 flex-1"
        >
          <Controller
            control={props.control}
            name={`languages.${props.index}.name`}
            render={(controller) => {
              const { field, fieldState } = controller;
              return (
                <Field className="flex-1">
                  <Input
                    placeholder={t("namePlaceholder")}
                    {...field}
                    id={field.name}
                  />
                  <FieldError errors={[fieldState.error]} />
                </Field>
              );
            }}
          />

          <Button
            type="button"
            variant="outline"
            size="icon-sm"
            className="md:hidden"
            onClick={() => props.onRemoveField(props.index)}
          >
            <TrashIcon className="size-3.5 text-destructive" />
            <span className="sr-only">{t("remove")}</span>
          </Button>
        </div>

        {props.showProficiency && (
          <Controller
            control={props.control}
            name={`languages.${props.index}.level`}
            render={(controller) => {
              const { field } = controller;
              return (
                <Select
                  items={levels}
                  value={field.value || null}
                  onValueChange={(value) => field.onChange(value)}
                >
                  <SelectTrigger
                    className={cn("w-[87.888%] md:w-44", SELECT_ON_GREY)}
                  >
                    <SelectValue placeholder={t("proficiency")} />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectGroup>
                      {levels.map((level) => (
                        <SelectItem key={level.value} value={level.value}>
                          {level.label}
                        </SelectItem>
                      ))}
                    </SelectGroup>
                  </SelectContent>
                </Select>
              );
            }}
          />
        )}

        <Button
          type="button"
          variant="outline"
          size="icon-sm"
          className="max-md:hidden"
          onClick={() => props.onRemoveField(props.index)}
        >
          <TrashIcon className="size-3.5 text-destructive" />
          <span className="sr-only">{t("remove")}</span>
        </Button>
      </div>
    </SortableItem>
  );
}
