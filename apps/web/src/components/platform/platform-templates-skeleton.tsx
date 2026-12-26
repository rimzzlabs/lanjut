import {
  findPreset,
  presetsOfField,
  TEMPLATE_FIELDS,
  type TemplateField,
} from "@lanjut/resume/template-presets";
import { Skeleton } from "@lanjut/ui/components/skeleton";
import { A, O } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { usePresetName } from "@/hooks/use-preset-name";
import { useSelectedPreset } from "@/hooks/use-template-search";
import { EditorPreviewSkeleton } from "../editor/editor-preview-skeleton";
import { PlatformPageScroll } from "./platform-page-scroll";
import { useIsStaticShell } from "./platform-static-shell";
import { PlatformTemplateTileSkeleton } from "./platform-template-tile/platform-template-tile-skeleton";

/**
 * The template page while its code loads. The gallery holds the real field
 * names and preset names; only the pictures wait, as white paper. The static
 * shell cannot read the address, so it holds both views, and the head script
 * picks one before the first paint. Inside the app the address is known, so
 * only that view renders.
 */
export function PlatformTemplatesSkeleton() {
  const isStatic = useIsStaticShell();
  const [presetId] = useSelectedPreset();
  const field = O.mapWithDefault<
    { field: TemplateField },
    TemplateField | null
  >(findPreset(presetId ?? ""), null, (preset) => preset.field);

  if (isStatic) {
    return (
      <>
        <div data-template-view="gallery" className="grid min-h-0">
          <GallerySkeleton />
        </div>
        <div
          data-template-view="split"
          className="hidden min-h-0 lg:grid lg:grid-rows-[minmax(0,1fr)]"
        >
          <SplitSkeleton field={null} />
        </div>
      </>
    );
  }

  if (field) {
    return (
      <>
        <div className="grid min-h-0 lg:hidden">
          <GallerySkeleton />
        </div>
        <div className="hidden min-h-0 lg:grid lg:grid-rows-[minmax(0,1fr)]">
          <SplitSkeleton field={field} />
        </div>
      </>
    );
  }

  return <GallerySkeleton />;
}

function GallerySkeleton() {
  const t = useTranslations("platform.templates");
  const presetName = usePresetName();

  return (
    <PlatformPageScroll>
      <div className="mx-auto flex w-full max-w-7xl flex-col gap-14">
        <h1 className="sr-only">{t("heading")}</h1>
        {TEMPLATE_FIELDS.map((field) => (
          <section key={field} className="flex flex-col gap-5">
            <div className="flex flex-col gap-1">
              <h2 className="font-brand text-xl font-extrabold tracking-[-0.03em]">
                {t(`fields.${field}.title`)}
              </h2>
              <p className="max-w-prose text-sm text-muted-foreground">
                {t(`fields.${field}.body`)}
              </p>
            </div>
            <ul className="grid grid-cols-2 gap-x-4 gap-y-7 sm:grid-cols-3 sm:gap-x-5 xl:grid-cols-4 xl:gap-x-6">
              {presetsOfField(field).map((preset) => (
                <li key={preset.id}>
                  <PlatformTemplateTileSkeleton
                    name={presetName(preset)}
                    description={t(`descriptions.${preset.layout}`)}
                  />
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>
    </PlatformPageScroll>
  );
}

/** From `lg`: the field's presets beside the preview, over the bar. */
function SplitSkeleton(props: { field: TemplateField | null }) {
  const t = useTranslations("platform.templates");
  const presetName = usePresetName();
  const presets = props.field ? presetsOfField(props.field) : [];

  return (
    <div className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto]">
      <div className="grid min-h-0 grid-cols-[clamp(17rem,34%,28rem)_minmax(0,1fr)]">
        <div className="flex min-h-0 flex-col gap-5 overflow-hidden p-8 pr-4">
          <div className="flex items-center gap-2">
            <Skeleton className="h-9 w-24" />
            <Skeleton className="h-9 flex-1" />
          </div>
          <ul className="grid grid-cols-2 content-start gap-x-5 gap-y-6">
            {A.isEmpty(presets) &&
              A.makeWithIndex(6, (index) => (
                <li key={index}>
                  <PlatformTemplateTileSkeleton />
                </li>
              ))}
            {presets.map((preset) => (
              <li key={preset.id}>
                <PlatformTemplateTileSkeleton name={presetName(preset)} />
              </li>
            ))}
          </ul>
        </div>
        <div data-paper-desk className="min-h-0 overflow-hidden p-8 pl-4">
          <EditorPreviewSkeleton />
        </div>
      </div>

      <div className="flex items-center justify-between gap-4 border-t bg-background px-8 py-3">
        <div className="flex items-center gap-2">
          <span className="text-sm text-muted-foreground">
            {t("previewWith")}
          </span>
          <Skeleton className="h-9 w-36" />
        </div>
        <Skeleton className="h-9 w-32" />
      </div>
    </div>
  );
}
