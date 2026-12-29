import {
  resolveTemplateId,
  TEMPLATE_LINE_HEIGHT,
} from "@lanjut/resume/templates";
import { useFormatter, useTranslations } from "use-intl";
import { LETTER_LINE_HEIGHT } from "@/components/letter/letter-type";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { EditorStylingSlider } from "./editor-styling-slider";

const LINE_HEIGHT_MIN = 1.2;
const LINE_HEIGHT_MAX = 2;
const LINE_HEIGHT_STEP = 0.05;

export function EditorStylingLineHeight() {
  const templateId = useOpenState((state) => state.open?.templateId);
  const lineHeight = useOpenState((state) => state.open?.lineHeight);
  const { update, kind } = useOpenDocument();
  const t = useTranslations("editor.styling");
  const format = useFormatter();

  if (templateId === undefined) return null;

  // Until the user moves it, the slider rests at the actual line height of the
  // document, so tightening and loosening both start from the truth.
  const resting =
    kind === "letter"
      ? LETTER_LINE_HEIGHT
      : TEMPLATE_LINE_HEIGHT[resolveTemplateId(templateId)];
  const value = lineHeight ?? resting;

  return (
    <EditorStylingSlider
      label={t("betweenLines")}
      value={value}
      display={format.number(value, {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
      })}
      min={LINE_HEIGHT_MIN}
      max={LINE_HEIGHT_MAX}
      step={LINE_HEIGHT_STEP}
      onValueChange={(next) => {
        update((document) => ({
          ...document,
          lineHeight: Math.round(next * 100) / 100,
        }));
      }}
    />
  );
}
