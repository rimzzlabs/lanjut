import { TEMPLATE_PRESETS } from "@lanjut/resume/template-presets";
import { A } from "@mobily/ts-belt";

/**
 * The gallery's size, rounded down to the tens with a "+", such as "100+",
 * so the copy stays true as presets are added.
 */
export function templateCountLabel(locale: string): string {
  const tens = Math.floor(A.length(TEMPLATE_PRESETS) / 10) * 10;
  return `${new Intl.NumberFormat(locale).format(tens)}+`;
}
