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
  const hasFirst = first !== "" || isOpen(FIRST);
  const hasLast = last !== "" || isOpen(LAST);
  const firstPart = hasFirst && (
    <NameHalf page={page} place={FIRST} value={first} />
  );
  const lastPart = hasLast && (
    <NameHalf page={page} place={LAST} value={last} />
  );
  // After the name in each language, where it covers no printed text.
  const missing = isNameInUse(page) && !(hasFirst && hasLast) && (
    <span className="relative">
      <NameHalf page={page} place={hasFirst ? LAST : FIRST} value="" />
    </span>
  );

  if (RESUME_LABELS[language].familyNameFirst) {
    return (
      <>
        {lastPart}
        {firstPart}
        {missing}
      </>
    );
  }
  return (
    <>
      {firstPart}
      {hasFirst && hasLast && " "}
      {lastPart}
      {missing}
    </>
  );
}

interface NameHalfProps {
  page: PageTextPage;
  place: PageTextPlace;
  value: string;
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
        placeholder: label,
      }}
      className=""
      isLine
      isEmpty={value === ""}
    >
      {value}
    </PageText>
  );
}
