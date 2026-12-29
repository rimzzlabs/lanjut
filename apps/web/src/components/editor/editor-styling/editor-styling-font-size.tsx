import { A } from "@mobily/ts-belt";
import { useFormatter, useTranslations } from "use-intl";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { isLetter, type PageDocument } from "@/lib/page-document";
import { EditorStylingSlider } from "./editor-styling-slider";

const SCALE_MIN = 0.8;
const SCALE_MAX = 1.2;
const SCALE_STEP = 0.05;

type ScaleField = "nameScale" | "titleScale" | "bodyScale";

const ROWS: { field: ScaleField; labelKey: string }[] = [
  { field: "nameScale", labelKey: "fontSizeName" },
  { field: "titleScale", labelKey: "fontSizeTitle" },
  { field: "bodyScale", labelKey: "fontSizeBody" },
];

/** A letter has no section headings. */
const ROWS_OF = {
  resume: ROWS,
  letter: A.reject(ROWS, (row) => row.field === "titleScale"),
};

function scaleOf(document: PageDocument | null, field: ScaleField): number {
  if (!document) return 1;
  if (field !== "titleScale") return document[field] ?? 1;
  return isLetter(document) ? 1 : (document.titleScale ?? 1);
}

/** One font-size scale; rests at 100% and adjusts both ways. */
function FontSizeRow(props: { field: ScaleField; labelKey: string }) {
  const value = useOpenState((state) => scaleOf(state.open, props.field));
  const { update } = useOpenDocument();
  const t = useTranslations("editor.layout");
  const format = useFormatter();

  const onValueChange = (next: number) => {
    update((document) => ({
      ...document,
      [props.field]: Math.round(next * 100) / 100,
    }));
  };

  return (
    <EditorStylingSlider
      label={t(props.labelKey)}
      value={value}
      display={format.number(value, { style: "percent" })}
      min={SCALE_MIN}
      max={SCALE_MAX}
      step={SCALE_STEP}
      onValueChange={onValueChange}
    />
  );
}

export function EditorStylingFontSize() {
  const { kind } = useOpenDocument();
  const hasOpen = useOpenState((state) => state.open !== null);
  if (!hasOpen) return null;
  return (
    <>
      {ROWS_OF[kind].map((row) => (
        <FontSizeRow
          key={row.field}
          field={row.field}
          labelKey={row.labelKey}
        />
      ))}
    </>
  );
}
