import type { TemplateId } from "@lanjut/resume/templates";
import { A, D, pipe } from "@mobily/ts-belt";
import {
  type CSSProperties,
  type ReactNode,
  type Ref,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslations } from "use-intl";
import { flowLetter, type LetterFlow } from "@/lib/letter-flow";
import { resumeColorAttributes } from "../editor/resume-colors";
import {
  ResumeFontFaces,
  resumeScriptAttributes,
} from "../editor/resume-fonts";
import {
  A4,
  CONTENT_HEIGHT_PX,
  CONTENT_WIDTH_PX,
} from "../editor/resume-geometry";
import { ResumePage } from "../editor/resume-page";
import { allLetterBlocks, buildLetterBlocks } from "./letter-blocks";
import { withHeldPlaces } from "./letter-held";
import {
  type BodyPath,
  type MeasuredUnit,
  measureLetter,
} from "./letter-measure";
import { type LetterFrame, LetterParts } from "./letter-parts";
import type { LetterPreview } from "./letter-preview";
import { letterPushCss } from "./letter-push-css";
import { letterTypographyStyle } from "./letter-type";

interface LetterDocumentProps {
  letter: LetterPreview;
  /** The letter with no held line, as the PDF prints it. It gives `onPages`. */
  printed: LetterPreview;
  template: TemplateId;
  /** The placeholder of an empty body. With it, every empty part shows. */
  hints?: string;
  Frame?: LetterFrame;
  /** Says how many pages the letter prints, once they are measured. */
  onPages?: (pages: number) => void;
}

/** Vertical gap between stacked pages, as on the résumé's pages. */
const PAGE_GAP_PX = 24;

const JUMP_PX = A4.marginPx * 2 + PAGE_GAP_PX;

const PAGE_STRIDE_PX = A4.heightPx + PAGE_GAP_PX;

const UNMEASURED: ReadonlyArray<MeasuredUnit> = [];

/** The letter lies over its pages, in the ink that `ResumePage` pins. */
const FLOW_STYLE: CSSProperties = {
  padding: A4.marginPx,
  ["--foreground" as string]: "var(--color-neutral-950)",
  ["--muted-foreground" as string]: "var(--color-neutral-600)",
};

function useMeasuredLetter(blocks: unknown, template: TemplateId) {
  const ref = useRef<HTMLDivElement>(null);
  const [measured, setMeasured] = useState(UNMEASURED);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `blocks` and `template` are deliberate re-run triggers; a change can move the lines and keep the layer's total size, which the observer does not report.
  useLayoutEffect(() => {
    const layer = ref.current;
    if (!layer) return;
    let cancelled = false;
    const measure = () => {
      if (!cancelled) setMeasured(measureLetter(layer));
    };
    const observer = new ResizeObserver(measure);
    observer.observe(layer);
    // Web fonts change line-box heights; re-measure once they have loaded.
    document.fonts?.ready.then(measure);
    measure();
    return () => {
      cancelled = true;
      observer.disconnect();
    };
  }, [blocks, template]);

  return { ref, measured };
}

function useAvailableWidth() {
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);

  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) return;
    const measure = () => setWidth(element.clientWidth);
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    measure();
    return () => observer.disconnect();
  }, []);

  return { ref, width };
}

interface PlacedPushes {
  blocks: Readonly<Record<string, number>>;
  body: ReadonlyArray<{ path: BodyPath; push: LetterFlow["pushes"][number] }>;
}

function placePushes(
  units: ReadonlyArray<MeasuredUnit>,
  flow: LetterFlow,
): PlacedPushes {
  const placed = A.zip(units, flow.pushes);
  return {
    blocks: pipe(
      placed,
      A.filterMap(([unit, push]) =>
        "block" in unit.target
          ? ([unit.target.block, push.before] as const)
          : undefined,
      ),
      D.fromPairs,
    ),
    body: A.filterMap(placed, ([unit, push]) =>
      "body" in unit.target ? { path: unit.target.body, push } : undefined,
    ),
  };
}

/** Holds a copy of the letter that nobody sees, to measure it. */
function LetterMeasureLayer(props: {
  ref: Ref<HTMLDivElement>;
  children: ReactNode;
}) {
  return (
    <div
      ref={props.ref}
      aria-hidden
      className="pointer-events-none invisible fixed top-0 left-0 -z-10"
      style={{ width: CONTENT_WIDTH_PX }}
    >
      {props.children}
    </div>
  );
}

interface LetterPageCountProps {
  letter: LetterPreview;
  template: TemplateId;
  onPages: (pages: number) => void;
}

/**
 * Counts the pages of the PDF. It measures the parts that print, because the
 * placeholders on the screen take room that no export has.
 */
function LetterPageCount(props: LetterPageCountProps) {
  const { letter, template, onPages } = props;
  const blocks = useMemo(() => buildLetterBlocks(letter), [letter]);
  const { ref, measured } = useMeasuredLetter(blocks, template);
  const { pages } = useMemo(
    () =>
      flowLetter({
        units: measured,
        budget: CONTENT_HEIGHT_PX,
        jump: JUMP_PX,
      }),
    [measured],
  );
  useLayoutEffect(() => onPages(pages), [onPages, pages]);

  return (
    <LetterMeasureLayer ref={ref}>
      <LetterParts blocks={blocks} template={template} />
    </LetterMeasureLayer>
  );
}

/**
 * A letter on exact A4 pages. The text is one flow that lies over the pages,
 * so a paragraph can go on to the next page and its editor never leaves the
 * place it is in. A hidden copy with no page breaks says where each paragraph
 * ends, and `flowLetter` moves what a page cannot hold.
 */
export function LetterDocument(props: LetterDocumentProps) {
  const { letter, template, hints } = props;
  const t = useTranslations("ui");
  const id = useId();
  const blocks = useMemo(
    () =>
      hints === undefined
        ? buildLetterBlocks(letter)
        : allLetterBlocks(withHeldPlaces(letter)),
    [letter, hints],
  );
  const { ref: measureRef, measured } = useMeasuredLetter(blocks, template);
  const { ref: containerRef, width } = useAvailableWidth();
  const { flow, pushes } = useMemo(() => {
    const next = flowLetter({
      units: measured,
      budget: CONTENT_HEIGHT_PX,
      jump: JUMP_PX,
    });
    return { flow: next, pushes: placePushes(measured, next) };
  }, [measured]);

  const scale = width > 0 ? Math.min(1, width / A4.widthPx) : 1;
  const height = flow.pages * PAGE_STRIDE_PX - PAGE_GAP_PX;

  return (
    <div
      ref={containerRef}
      className="w-full font-sans"
      style={letterTypographyStyle(letter, template)}
      {...resumeColorAttributes(letter.colors)}
      {...resumeScriptAttributes(letter.language)}
    >
      <ResumeFontFaces />
      <LetterMeasureLayer ref={measureRef}>
        <LetterParts blocks={blocks} template={template} hints={hints} />
      </LetterMeasureLayer>
      {props.onPages && (
        <LetterPageCount
          letter={props.printed}
          template={template}
          onPages={props.onPages}
        />
      )}
      <div
        className="mx-auto"
        style={{ width: A4.widthPx * scale, height: height * scale }}
      >
        <div
          id={id}
          className="relative"
          style={{
            width: A4.widthPx,
            height,
            transform: `scale(${scale})`,
            transformOrigin: "top left",
          }}
        >
          <div className="flex flex-col gap-6">
            {A.makeWithIndex(flow.pages, (index) => (
              <ResumePage
                key={index}
                page={index + 1}
                total={flow.pages}
                label={t("pageOf", { page: index + 1, total: flow.pages })}
              >
                {null}
              </ResumePage>
            ))}
          </div>
          <style>{letterPushCss(`#${CSS.escape(id)}`, pushes.body)}</style>
          <div
            data-slot="resume-page"
            className="absolute inset-0 text-left text-foreground"
            style={FLOW_STYLE}
          >
            <LetterParts
              blocks={blocks}
              template={template}
              hints={hints}
              Frame={props.Frame}
              pushes={pushes.blocks}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
