import { A, G, pipe, S } from "@mobily/ts-belt";

export interface PersonName {
  firstName: string;
  lastName: string;
}

/** The first word is the first name, and all the other words are the last name. */
export function splitName(fullName: string): PersonName {
  const [firstName = "", ...rest] = pipe(
    fullName,
    S.trim,
    S.splitByRe(/\s+/),
    A.filter(G.isString),
    A.reject(S.isEmpty),
  );
  return { firstName, lastName: A.join(rest, " ") };
}

// Two-character Chinese family names. Every other family name is one character.
const CHINESE_DOUBLE_SURNAMES: ReadonlySet<string> = new Set([
  "欧阳",
  "司马",
  "上官",
  "诸葛",
  "东方",
  "皇甫",
  "令狐",
  "慕容",
  "尉迟",
  "长孙",
  "宇文",
  "司徒",
]);

/** A Chinese name prints the family name first, with no space: "林晓雯". */
export function splitChineseName(name: string): PersonName {
  const characters = Array.from(name);
  const isDouble = CHINESE_DOUBLE_SURNAMES.has(
    A.join(A.take(characters, 2), ""),
  );
  const cut = isDouble ? 2 : 1;
  return {
    firstName: A.join(A.drop(characters, cut), ""),
    lastName: A.join(A.take(characters, cut), ""),
  };
}

/** The two halves as the résumé prints them. */
export function joinName(name: PersonName, familyNameFirst: boolean): string {
  const firstName = S.trim(name.firstName);
  const lastName = S.trim(name.lastName);
  if (familyNameFirst) return `${lastName}${firstName}`;
  return S.trim(`${firstName} ${lastName}`);
}

interface RetypedName {
  text: string;
  /** The stored name before the person changed the text. */
  before: PersonName;
  familyNameFirst: boolean;
}

/**
 * The halves of a name that the person typed as one text. The same name keeps
 * the halves that it had, such as "Mary Jane" and "Smith".
 */
export function splitRetypedName(name: RetypedName): PersonName {
  const { before, familyNameFirst } = name;
  const text = S.trim(S.replaceByRe(name.text, /\s+/g, " "));
  if (text === joinName(before, familyNameFirst)) return before;
  if (!familyNameFirst) return splitName(text);

  const family = S.trim(before.lastName);
  if (S.isNotEmpty(family) && S.startsWith(text, family)) {
    const firstName = S.trim(S.sliceToEnd(text, S.length(family)));
    return { firstName, lastName: family };
  }
  if (S.includes(text, " ")) {
    const { firstName: lastName, lastName: firstName } = splitName(text);
    return { firstName, lastName };
  }
  return splitChineseName(text);
}
