import { isRichEmpty } from "@lanjut/resume/rich-content";
import type { TemplateId } from "@lanjut/resume/templates";
import { cn } from "@lanjut/ui/lib/utils";
import { A, S } from "@mobily/ts-belt";
import { type ReactNode, use } from "react";
import type { LetterPart } from "@/lib/page-text";
import { HEADER_BLOCK_ID } from "@/lib/page-text";
import { ResumeField } from "../editor/resume-field";
import {
  ResumeRichText,
  ResumeTextSlotContext,
  type ResumeTextSlotProps,
  RichBlocks,
} from "../editor/resume-rich-text";
import { TEMPLATE_BLOCK_VIEWS } from "../editor/templates/template-block-view";
import type { LetterBlock } from "./letter-blocks";
import { HELD_LINE, isHeldLine, recipientRows } from "./letter-held";
import type { RecipientLine } from "./letter-preview";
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
    const { shown, missing } = recipientRows(block.lines);
    return (
      <>
        {shown.map((line) => (
          <LetterLine
            key={line.field}
            part="recipient"
            itemId={line.field}
            className={face}
          >
            {line.text}
          </LetterLine>
        ))}
        {props.hints !== undefined && !A.isEmpty(missing) && (
          <MissingRecipient
            lines={missing}
            isOptional={!A.isEmpty(shown)}
            className={face}
          />
        )}
      </>
    );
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

interface MissingRecipientProps {
  lines: ReadonlyArray<RecipientLine>;
  /** The letter names someone, so the row shows only while the person is here. */
  isOptional: boolean;
  className?: string;
}

/**
 * One row for every line that the recipient does not have, so an emptied line
 * has a way back and the letter does not fill with placeholders.
 */
function MissingRecipient(props: MissingRecipientProps) {
  return (
    <p
      className={cn(LETTER_TEXT, props.className)}
      data-letter-optional={props.isOptional || undefined}
    >
      {HELD_LINE}
      {props.lines.map((line) => (
        <span key={line.field} className="mr-5 inline-block">
          <ResumeField part="recipient" itemId={line.field} />
        </span>
      ))}
    </p>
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
      data-letter-optional={
        (props.part === "subject" && isHeldLine(props.children)) || undefined
      }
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
  if (hints === undefined) {
    return (
      <ResumeRichText
        blocks={body}
        look={LETTER_TEXT}
        className={props.className}
      />
    );
  }
  // One tree for an empty and a filled body: an editor that moves in the page
  // while an input method composes the first character loses the composition.
  const Box = Slot ?? HintedBox;
  const isEmpty = isRichEmpty(body);
  return (
    <Box
      className={cn(LETTER_TEXT, props.className)}
      placeholder={hints}
      isEmpty={isEmpty}
    >
      {!isEmpty && <RichBlocks blocks={body} />}
    </Box>
  );
}

/** The measure layer: an empty body takes the room of its hints. */
function HintedBox(props: ResumeTextSlotProps) {
  const { isEmpty, placeholder } = props;
  return (
    <div className={cn(props.className, isEmpty && "whitespace-pre-line")}>
      {isEmpty ? placeholder : props.children}
    </div>
  );
}
