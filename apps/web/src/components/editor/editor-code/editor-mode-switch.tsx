import { cn } from "@lanjut/ui/lib/utils";
import { useTranslations } from "use-intl";
import { SegmentedControl } from "@/components/shared/segmented-control";
import { useEditorMode } from "@/hooks/use-editor-mode";
import {
  runAfterCodeGuard,
  useDeveloperModeStore,
  useEditorChromeStore,
  useResumeStore,
} from "@/lib/store";

/**
 * Form or Code, before the first tab in both modes. It keeps its place while a
 * résumé loads, so the tabs beside it do not move. It shares their center line.
 */
export function EditorModeSwitch(props: { frozen: boolean }) {
  const t = useTranslations("editor.code");
  const enabled = useDeveloperModeStore((state) => state.enabled);
  const ready = useResumeStore((state) => state.openStatus === "ready");
  const setMode = useEditorChromeStore((state) => state.setMode);
  const mode = useEditorMode();

  if (!enabled) return null;

  const onModeChange = (value: string) => {
    if (value === "code") setMode("code");
    if (value === "form") runAfterCodeGuard(() => setMode("form"));
  };

  return (
    <div
      inert={!ready || props.frozen}
      className={cn("mb-0.75 shrink-0 pl-3", props.frozen && "opacity-50")}
    >
      <SegmentedControl
        aria-label={t("modeLabel")}
        value={mode}
        onValueChange={onModeChange}
        className="h-7.5"
        items={[
          { value: "form", label: t("modeForm") },
          { value: "code", label: t("modeCode") },
        ]}
      />
    </div>
  );
}
