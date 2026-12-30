import type { TemplateId } from "@lanjut/resume/templates";
import { type ComponentType, Fragment, type ReactNode } from "react";
import { LetterBlockView } from "./letter-block-view";
import type { LetterBlock } from "./letter-blocks";
import { letterGap } from "./letter-gap";

export type LetterFrame = ComponentType<{
  blockId: string;
  children: ReactNode;
}>;

interface LetterPartsProps {
  blocks: ReadonlyArray<LetterBlock>;
  template: TemplateId;
  hints?: string;
  /** Goes around each part on the visible pages. */
  Frame?: LetterFrame;
  /** The room that a page break adds above a part, by its kind. */
  pushes?: Readonly<Record<string, number>>;
}

/** The parts of a letter, one under the other. */
export function LetterParts(props: LetterPartsProps) {
  const Frame = props.Frame ?? PlainFrame;
  return props.blocks.map((block, index) => (
    <div
      key={block.kind}
      data-letter-block={block.kind}
      style={{
        marginTop: letterGap(index) + (props.pushes?.[block.kind] ?? 0),
      }}
    >
      <Frame blockId={block.kind}>
        <LetterBlockView
          block={block}
          template={props.template}
          hints={props.hints}
        />
      </Frame>
    </div>
  ));
}

function PlainFrame(props: { children: ReactNode }) {
  return <Fragment>{props.children}</Fragment>;
}
