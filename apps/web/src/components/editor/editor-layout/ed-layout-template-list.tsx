import type { ResumeLanguage } from "@lanjut/resume";
import {
  resolveTemplateId,
  SORTED_TEMPLATES,
  type TemplateId,
} from "@lanjut/resume/templates";
import { RadioGroup } from "@lanjut/ui/components/radio-group";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { A } from "@mobily/ts-belt";
import { type ReactNode, useMemo } from "react";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { useResumeStore } from "@/lib/store";
import { buildResumeBlocks } from "../resume-blocks";
import { ResumeThumbnail } from "../resume-thumbnail";
import { resumeToPreview } from "../resume-to-preview";
import { samplePreview } from "../sample-preview";
import { EditorLayoutTemplateItem } from "./ed-layout-template-item";

const SKELETONS = [1, 2, 3, 4, 5, 6];

/**
 * A document whose preview renders nothing beyond the header block would make
 * every template tile look identically blank, so fall back to the seed fixture
 * to keep the tiles comparable.
 */
function toTilePreview(
  preview: ReturnType<typeof resumeToPreview>,
  language: ResumeLanguage,
) {
  if (A.length(buildResumeBlocks(preview)) > 1) return preview;
  return samplePreview(language);
}

export function EditorLayoutTemplateSkeleton() {
  return (
    <div className="grid grid-cols-2 gap-3 px-4 py-4">
      {SKELETONS.map((s) => (
        <Skeleton key={s} className="aspect-3/4 rounded-xl" />
      ))}
    </div>
  );
}

export function EditorLayoutTemplateList() {
  const open = useResumeStore((state) => state.open);

  const preview = useMemo(
    () => (open ? toTilePreview(resumeToPreview(open), open.language) : null),
    [open],
  );

  if (!open || !preview) return <EditorLayoutTemplateSkeleton />;

  return (
    <EditorTemplateGrid
      thumbnail={(template) => (
        <ResumeThumbnail resume={preview} template={template} />
      )}
    />
  );
}

/** Every template, drawn with the open document. A click takes it. */
export function EditorTemplateGrid(props: {
  thumbnail: (template: TemplateId) => ReactNode;
}) {
  const templateId = useOpenState((state) => state.open?.templateId ?? "");
  const { update } = useOpenDocument();

  return (
    <div className="py-4 lg:pb-6">
      <RadioGroup
        value={resolveTemplateId(templateId)}
        onValueChange={(value) => {
          update((document) => ({ ...document, templateId: value as string }));
        }}
        className="grid grid-cols-2 gap-3 px-4"
      >
        {SORTED_TEMPLATES.map((template) => (
          <EditorLayoutTemplateItem
            key={template.id}
            template={template}
            thumbnail={props.thumbnail(template.id)}
          />
        ))}
      </RadioGroup>
    </div>
  );
}
