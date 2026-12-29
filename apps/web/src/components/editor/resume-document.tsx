import type { TemplateId } from "@lanjut/resume/templates";
import { A, D, O, pipe } from "@mobily/ts-belt";
import { AnimatePresence } from "motion/react";
import {
  type ComponentType,
  type ReactNode,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslations } from "use-intl";
import { ResumeAnimatedBlock } from "./resume-animated-block";
import { buildResumeBlocks, type ResumeBlock } from "./resume-blocks";
import { resumeColorAttributes } from "./resume-colors";
import {
  ResumeFontFaces,
  resumeScriptAttributes,
  resumeTypographyStyle,
} from "./resume-fonts";
import { A4, CONTENT_HEIGHT_PX, CONTENT_WIDTH_PX } from "./resume-geometry";
import { ResumePage } from "./resume-page";
import { paginate } from "./resume-paginate";
import type { HeaderView, ResumePreview } from "./resume-preview";
import { TEMPLATE_BLOCK_VIEWS } from "./templates/template-block-view";

interface ResumeDocumentProps {
  resume: ResumePreview;
  template: TemplateId;
  /** Goes around each block on the visible pages, never in the measure layer. */
  BlockFrame?: ComponentType<{ blockId: string; children: ReactNode }>;
  /** The header on the visible pages. The measure layer and the breaks keep the résumé's. */
  screenHeader?: HeaderView;
  /** The block that the person types in. It changes page with no motion. */
  liveBlockId?: string;
}

/** Vertical gap between stacked pages (matches the `gap-6` on the page stack). */
const PAGE_GAP_PX = 24;

const UNMEASURED: Record<string, number> = {};

/**
 * Renders a résumé as exact A4 pages, reflowing content across pages as it grows.
 * Pagination is presentation-only: blocks are measured off-screen at the printable
 * width, then packed into page-height buckets without reordering (linear reading
 * order, and therefore parse/export order, is preserved).
 *
 * The rendered stack is scaled to fit the available width (never upscaled past
 * 100%) so the fixed A4 page shrinks as the surrounding panel narrows. Scaling is
 * a CSS transform on the whole stack; it changes nothing about text order.
 */
export function ResumeDocument(props: ResumeDocumentProps) {
  const t = useTranslations("ui");
  const blocks = useMemo(() => buildResumeBlocks(props.resume), [props.resume]);
  const BlockView = TEMPLATE_BLOCK_VIEWS[props.template];
  const { BlockFrame } = props;
  const measureRef = useRef<HTMLDivElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  // Null until the first measure, which runs before the first paint.
  const [measured, setMeasured] = useState<Record<string, number> | null>(null);
  const heights = measured ?? UNMEASURED;
  const [availableWidth, setAvailableWidth] = useState(0);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `blocks` and `BlockView` are deliberate re-run triggers; the ResizeObserver only fires when the layer's total size changes, which misses block-id swaps or template restyles that keep the layout size (stale height keys collapse pagination).
  useLayoutEffect(() => {
    const layer = measureRef.current;
    if (!layer) return;

    let cancelled = false;
    const measure = () => {
      if (cancelled) return;
      const nodes = Array.from(
        layer.querySelectorAll<HTMLElement>("[data-block-id]"),
      );
      const next = pipe(
        nodes,
        A.filterMap((node): O.Option<readonly [string, number]> => {
          const id = node.dataset.blockId;
          if (!id) return O.None;
          return O.Some([id, node.getBoundingClientRect().height] as const);
        }),
        D.fromPairs,
      );
      setMeasured(next);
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
  }, [blocks, BlockView]);

  useLayoutEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    setAvailableWidth(el.clientWidth);

    const observer = new ResizeObserver((entries) => {
      for (const entry of entries) setAvailableWidth(entry.contentRect.width);
    });
    observer.observe(el);

    return () => observer.disconnect();
  }, []);

  const pages = useMemo(
    () => paginate({ blocks, heights, budget: CONTENT_HEIGHT_PX }),
    [blocks, heights],
  );

  const onScreen = (block: ResumeBlock): ResumeBlock => {
    if (block.kind !== "header" || !props.screenHeader) return block;
    return { ...block, header: props.screenHeader };
  };

  const scale =
    availableWidth > 0 ? Math.min(1, availableWidth / A4.widthPx) : 1;
  const naturalHeight =
    A.length(pages) * A4.heightPx +
    Math.max(0, A.length(pages) - 1) * PAGE_GAP_PX;

  return (
    <div
      ref={containerRef}
      className="w-full font-sans"
      style={resumeTypographyStyle(props.resume, props.template)}
      {...resumeColorAttributes(props.resume.colors)}
      {...resumeScriptAttributes(props.resume.language)}
    >
      <ResumeFontFaces />
      <div
        ref={measureRef}
        aria-hidden
        className="pointer-events-none invisible fixed top-0 left-0 -z-10"
        style={{ width: CONTENT_WIDTH_PX }}
      >
        {blocks.map((block) => (
          <div key={block.id} data-block-id={block.id}>
            <BlockView block={block} />
          </div>
        ))}
      </div>

      <div
        className="mx-auto"
        style={{ width: A4.widthPx * scale, height: naturalHeight * scale }}
      >
        {/* The key drops the draft of the pages, in which no block has a height.
            Its blocks then move to their pages with no motion. */}
        <div
          key={measured ? "pages" : "draft"}
          className="flex flex-col gap-6"
          style={{
            width: A4.widthPx,
            transform: `scale(${scale})`,
            transformOrigin: "top left",
          }}
        >
          {pages.map((pageBlocks, index) => {
            // The page's identity is its position in the stack: keying by index
            // keeps the container stable while blocks reflow through it, so a
            // changed first block animates instead of remounting the page.
            const signature = pipe(
              pageBlocks,
              A.map((block) => block.id),
              A.join("|"),
            );
            return (
              <ResumePage
                // biome-ignore lint/suspicious/noArrayIndexKey: pages have no id; position is their identity
                key={index}
                page={index + 1}
                total={A.length(pages)}
                fixed={BlockFrame !== undefined}
                label={t("pageOf", { page: index + 1, total: A.length(pages) })}
              >
                <AnimatePresence initial={false} mode="popLayout">
                  {A.map(pageBlocks, onScreen).map((block, blockIndex) => (
                    <ResumeAnimatedBlock
                      key={block.id}
                      layoutDependency={signature}
                      still={block.id === props.liveBlockId}
                      style={{
                        marginTop: blockIndex === 0 ? 0 : block.gapBefore,
                      }}
                    >
                      {BlockFrame ? (
                        <BlockFrame blockId={block.id}>
                          <BlockView block={block} />
                        </BlockFrame>
                      ) : (
                        <BlockView block={block} />
                      )}
                    </ResumeAnimatedBlock>
                  ))}
                </AnimatePresence>
              </ResumePage>
            );
          })}
        </div>
      </div>
    </div>
  );
}
