/**
 * Writes the top-level domains that the web app's editor knows, from linkifyjs
 * (MIT). The desktop editor turns an address into a link by the same list.
 *
 * Run from the root: bun apps/desktop/scripts/generate-tlds.ts
 */
import { readdirSync, readFileSync, writeFileSync } from "node:fs";

const STORE = "node_modules/.pnpm";
const TARGET = "apps/desktop/crates/core/assets/tlds.txt";

/** A digit ends a word and takes that many letters off the stack. */
function decode(encoded: string): ReadonlyArray<string> {
  const parts = encoded.match(/\d+|\D+/gu) ?? [];
  let stack: ReadonlyArray<string> = [];
  return parts.flatMap((part) => {
    if (!/^\d/.test(part)) {
      stack = [...stack, ...part.split("")];
      return [];
    }
    const word = stack.join("");
    stack = stack.slice(0, stack.length - Number(part));
    return [word];
  });
}

const folder = readdirSync(STORE).find((name) => name.startsWith("linkifyjs@"));
const source = readFileSync(
  `${STORE}/${folder}/node_modules/linkifyjs/dist/linkify.mjs`,
  "utf8",
);
const words = ["encodedTlds", "encodedUtlds"].flatMap((name) => {
  const found = source.match(new RegExp(`${name} = '([^']+)'`));
  return decode(found?.[1] ?? "");
});
writeFileSync(TARGET, `${words.join("\n")}\n`);
console.log(`${words.length} domains`);
