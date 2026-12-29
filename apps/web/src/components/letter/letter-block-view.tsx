import type { TemplateId } from "@lanjut/resume/templates";
import { cn } from "@lanjut/ui/lib/utils";
import { S } from "@mobily/ts-belt";
import { type ReactNode, use } from "react";
import type { LetterPart } from "@/lib/page-text";
import { HEADER_BLOCK_ID } from "@/lib/page-text";
import { ResumeField } from "../editor/resume-field";
import {
  ResumeRichText,
  ResumeTextSlotContext,
} from "../editor/resume-rich-text";
import { TEMPLATE_BLOCK_VIEWS } from "../editor/templates/template-block-view";
import type { LetterBlock } from "./letter-blocks";
import { isHeldLine } from "./letter-held";
import { LETTER_TEXT } from "./letter-type";

/** The face that each template sets its own summary in. The others use sans. */
const BODY_FACE: Partial<Record<TemplateId, string>> = {
  klasik: "font-serif",
  kertas: "font-serif",
  jurnal: "font-serif",
  mesin: "font-serif",
  // EB Garamond kerns "fi" apart; see `AnggunBlockView`.
  anggun: "font-serif [font-kerning:none]",
};

/** A line between two paragraphs, where a résumé sets its bullets close. */
const BODY = "letter-body space-y-4";

interface LetterBlockViewProps {
  block: LetterBlock;
  template: TemplateId;
  /** What an empty body shows on a page that the person types on. */
  hints?: string;
}

/** One part of a letter: the template's own header, or its body typography. */
export function LetterBlockView(props: LetterBlockViewProps) {
  const { block, template } = props;
  const face = BODY_FACE[template];

  if (block.kind === "header") {
    const HeaderBlock = TEMPLATE_BLOCK_VIEWS[template];
    return (
      <HeaderBlock
        block={{
          id: HEADER_BLOCK_ID,
          kind: "header",
          header: block.header,
          gapBefore: 0,
          keepWithNext: false,
        }}
      />
    );
  }
  if (block.kind === "body") {
    return (
      <LetterBody
        className={cn(BODY, face)}
        hints={props.hints}
        body={block.body}
      />
    );
  }
  if (block.kind === "recipient") {
    return block.lines.map((line) => (
      <LetterLine
        key={line.field}
        part="recipient"
        itemId={line.field}
        className={face}
      >
        {line.text}
      </LetterLine>
    ));
  }
  if (block.kind === "signOff") {
    return (
      <>
        <LetterLine part="closing" className={face}>
          {block.closing}
        </LetterLine>
        <LetterLine part="signature" className={cn(face, "mt-6")}>
          {block.signature}
        </LetterLine>
      </>
    );
  }
  if (block.kind === "subject") {
    return (
      <LetterLine part="subject" className={cn(face, "font-semibold")}>
        {block.text}
      </LetterLine>
    );
  }
  if (block.kind === "date") {
    return (
      <LetterLine
        part="letterDate"
        className={cn(face, "text-muted-foreground")}
      >
        {block.text}
      </LetterLine>
    );
  }
  return (
    <LetterLine part="greeting" className={face}>
      {block.text}
    </LetterLine>
  );
}

interface LetterLineProps {
  part: LetterPart;
  itemId?: string;
  className?: string;
  children: string;
}

function LetterLine(props: LetterLineProps): ReactNode {
  if (S.isEmpty(props.children)) return null;
  return (
    <p
      className={cn(LETTER_TEXT, props.className)}
      data-letter-blank={isHeldLine(props.children) || undefined}
    >
      <ResumeField part={props.part} itemId={props.itemId}>
        {props.children}
      </ResumeField>
    </p>
  );
}

type LetterBodyProps = Pick<Extract<LetterBlock, { kind: "body" }>, "body"> & {
  className: string;
  hints?: string;
};

function LetterBody(props: LetterBodyProps) {
  const { body, hints } = props;
  const Slot = use(ResumeTextSlotContext);
  if (body.length > 0 || hints === undefined) {
    return (
      <ResumeRichText
        blocks={body}
        look={LETTER_TEXT}
        className={props.className}
      />
    );
  }
  const className = cn(LETTER_TEXT, props.className);
  return (
    <div data-letter-blank>
      {Slot && <Slot className={className} placeholder={hints} />}
      {!Slot && (
        <div className={cn(className, "whitespace-pre-line")}>{hints}</div>
      )}
    </div>
  );
}
