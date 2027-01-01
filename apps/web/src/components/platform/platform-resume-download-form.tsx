import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import { Button } from "@lanjut/ui/components/button";
import {
  Field,
  FieldDescription,
  FieldLabel,
} from "@lanjut/ui/components/field";
import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  InputGroupText,
} from "@lanjut/ui/components/input-group";
import { Spinner } from "@lanjut/ui/components/spinner";
import {
  ToggleGroup,
  ToggleGroupItem,
} from "@lanjut/ui/components/toggle-group";
import { A, O, pipe, S } from "@mobily/ts-belt";
import { DownloadSimpleIcon } from "@phosphor-icons/react";
import { useEffect, useMemo } from "react";
import { Controller, useForm } from "react-hook-form";
import { useTranslations } from "use-intl";
import {
  EXPORT_FORMATS,
  type ExportFormat,
} from "@/components/editor/export-format";
import { EmailText } from "@/components/shared/email-text";
import { useValidationTranslator } from "@/hooks/use-validation-translator";
import {
  createDownloadFileSchema,
  type DownloadFileForm,
} from "@/lib/forms/download";

interface PlatformResumeDownloadFormProps {
  defaultFileName: string;
  /** The files that one download makes, when it makes more than one. */
  fileNames?: ReadonlyArray<string>;
  /** The formats to offer, PDF first. Defaults to every export format. */
  formats?: ReadonlyArray<ExportFormat>;
  generating: boolean;
  /**
   * Focus and select the file name on open. For a dialog only: on a page, the
   * focus jumps into the middle of the panel and scrolls it.
   */
  autoFocusFileName?: boolean;
  onSubmit: (format: ExportFormat, fileName: string) => void;
}

export function PlatformResumeDownloadForm(
  props: PlatformResumeDownloadFormProps,
) {
  const t = useTranslations("forms.download");
  const tv = useValidationTranslator();
  const schema = useMemo(() => createDownloadFileSchema(tv), [tv]);
  const form = useForm<DownloadFileForm>({
    resolver: standardSchemaResolver(schema),
    defaultValues: { format: "pdf", fileName: props.defaultFileName },
    mode: "onChange",
  });

  useEffect(() => {
    if (!props.autoFocusFileName) return;
    const frame = requestAnimationFrame(() => {
      form.setFocus("fileName", { shouldSelect: true });
    });
    return () => cancelAnimationFrame(frame);
  }, [form, props.autoFocusFileName]);

  const onSubmit = form.handleSubmit((values) => {
    props.onSubmit(values.format, values.fileName);
  });
  const format = form.watch("format");

  return (
    <form onSubmit={onSubmit}>
      <Field>
        <FieldLabel>{t("format")}</FieldLabel>
        <Controller
          control={form.control}
          name="format"
          render={(controller) => {
            const { field } = controller;
            return (
              <ToggleGroup
                variant="outline"
                spacing={0}
                className="w-full"
                value={[field.value]}
                onValueChange={(value) => {
                  pipe(
                    value,
                    A.head,
                    O.filter(S.isNotEmpty),
                    O.tap((next) => field.onChange(next as ExportFormat)),
                  );
                }}
              >
                {(props.formats ?? EXPORT_FORMATS).map((value) => (
                  <ToggleGroupItem key={value} value={value} className="flex-1">
                    {S.toUpperCase(value)}
                  </ToggleGroupItem>
                ))}
              </ToggleGroup>
            );
          }}
        />
        <FieldDescription>
          <EmailText text={t(`formatHint.${format}`)} />
        </FieldDescription>
      </Field>

      {props.fileNames && (
        <DownloadFileList fileNames={props.fileNames} format={format} />
      )}
      {!props.fileNames && (
        <Controller
          control={form.control}
          name="fileName"
          render={(controller) => {
            const { field, fieldState } = controller;
            return (
              <Field className="mt-3">
                <FieldLabel htmlFor={field.name}>{t("fileName")}</FieldLabel>
                <InputGroup>
                  <InputGroupInput
                    aria-invalid={fieldState.invalid}
                    id={field.name}
                    placeholder={t("fileNamePlaceholder")}
                    {...field}
                  />
                  <InputGroupAddon align="inline-end">
                    <InputGroupText>.{format}</InputGroupText>
                  </InputGroupAddon>
                </InputGroup>
              </Field>
            );
          }}
        />
      )}

      <Button
        type="submit"
        className="mt-3 w-full"
        disabled={props.generating || !form.formState.isValid}
      >
        {props.generating ? <Spinner /> : <DownloadSimpleIcon />}{" "}
        {t("downloadAs", { format: S.toUpperCase(format) })}
      </Button>
    </form>
  );
}

/** The files of one download, in place of the one name that a person can type. */
function DownloadFileList(props: {
  fileNames: ReadonlyArray<string>;
  format: ExportFormat;
}) {
  const t = useTranslations("forms.download");

  return (
    <div className="mt-3 flex flex-col gap-1.5 text-sm">
      <p className="font-medium">{t("files")}</p>
      <ul className="list-disc pl-4 text-muted-foreground">
        {props.fileNames.map((name) => (
          <li key={name} className="wrap-break-word">
            {name}.{props.format}
          </li>
        ))}
      </ul>
    </div>
  );
}
