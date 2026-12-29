import { RESUME_LABELS } from "@lanjut/resume/labels";
import { A, O } from "@mobily/ts-belt";
import {
  type PageTextPlace,
  pageTextAddress,
  pageTextId,
  plainText,
} from "@/lib/page-text";
import type { PageTextPage } from "./page-text-context";
import { PageText } from "./page-text-slot";
import { usePageTextWords } from "./use-page-text-label";

const FIRST = { blockId: "header", part: "firstName" } as const;
const LAST = { blockId: "header", part: "lastName" } as const;

/** Whether the person is at one half of the name, typing or with the focus. */
function isNameInUse(page: PageTextPage): boolean {
  const ids = A.map([FIRST, LAST], pageTextId);
  return A.some(ids, (id) => page.open?.id === id || page.restingId === id);
}

/**
 * The name as two texts, because the résumé stores its two halves. They stand
 * where the one printed name does, in the order of the résumé's language. An
 * empty half shows its placeholder only while the person is at the name.
 */
export function PageName(props: { page: PageTextPage }) {
  const { page } = props;
  const { header, language } = page.resume;
  const isOpen = (place: PageTextPlace) => page.open?.id === pageTextId(place);
  const first = plainText(header.fields.firstName);
  const last = plainText(header.fields.lastName);
  const isBlank = first === "" && last === "";
  const hasFirst = isBlank || first !== "" || isOpen(FIRST);
  const hasLast = isBlank || last !== "" || isOpen(LAST);
  const { familyNameFirst } = RESUME_LABELS[language];
  const isInUse = isNameInUse(page);
  const firstPart = hasFirst && (
    <NameHalf
      page={page}
      place={FIRST}
      value={first}
      isLast={Boolean(familyNameFirst) || !hasLast}
    />
  );
  const lastPart = hasLast && (
    <NameHalf
      page={page}
      place={LAST}
      value={last}
      isLast={!familyNameFirst || !hasFirst}
    />
  );
  const missingFirst = !hasFirst && isInUse && (
    <MissingHalf page={page} place={FIRST} />
  );
  const missingLast = !hasLast && isInUse && (
    <MissingHalf page={page} place={LAST} />
  );

  // The frame of a missing half, which stands at the end of the whole name.
  return (
    <span className="relative">
      {familyNameFirst ? lastPart || missingLast : firstPart || missingFirst}
      {hasFirst && hasLast && (isBlank || !familyNameFirst) && " "}
      {familyNameFirst ? firstPart || missingFirst : lastPart || missingLast}
    </span>
  );
}

/**
 * An empty half, in its reading order for the arrow keys. On the screen it
 * stands after the name, where it covers no printed text.
 */
function MissingHalf(props: { page: PageTextPage; place: PageTextPlace }) {
  return (
    <NameHalf
      page={props.page}
      place={props.place}
      value=""
      isLast={false}
      className="page-text-aside"
    />
  );
}

interface NameHalfProps {
  page: PageTextPage;
  place: PageTextPlace;
  value: string;
  /** Nothing stands after it, so its placeholder covers no text. */
  isLast: boolean;
  className?: string;
}

function NameHalf(props: NameHalfProps) {
  const { page, place, value } = props;
  const words = usePageTextWords();
  const address = pageTextAddress(page.resume, place);
  if (O.isNone(address)) return value;
  const { label } = words(page.resume, place, address);

  return (
    <PageText
      page={page}
      target={{
        id: pageTextId(place),
        place,
        address,
        label,
        placeholder: props.isLast ? label : undefined,
      }}
      className={props.className ?? ""}
      isLine
      ghost={value === "" ? label : undefined}
    >
      {value}
    </PageText>
  );
}
