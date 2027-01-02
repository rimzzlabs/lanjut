/**
 * Writes one text file with the license of everything that the desktop app
 * carries: the crates in the exe, the Rust standard library, the icons, the
 * lists that come from other projects, and the phone data. A release puts it
 * beside the exe. It stops when a part has no license text.
 *
 * Run from the root: bun apps/desktop/scripts/licenses.ts <file> [target]
 */
import { execFileSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";

type Package = {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly license: string | null;
  readonly authors: ReadonlyArray<string>;
  readonly repository: string | null;
  readonly manifest_path: string;
};
type Node = {
  readonly id: string;
  readonly deps: ReadonlyArray<{
    readonly pkg: string;
    readonly dep_kinds: ReadonlyArray<{ readonly kind: string | null }>;
  }>;
};
type Metadata = {
  readonly packages: ReadonlyArray<Package>;
  readonly resolve: { readonly nodes: ReadonlyArray<Node> };
};
/** A license text, and one line for the part that it belongs to. */
type Notice = { readonly part: string; readonly text: string };

const APP = "lanjut-desktop";
const OWN = new Set([APP, "lanjut-core"]);
const WINDOWS = "x86_64-pc-windows-msvc";
const MODULES = "node_modules/.pnpm";
const PHONE = "apps/desktop/crates/app/assets/phone";
const LICENSE_FILE = /^(licen[sc]e|copying|copyright|notice|unlicense)/i;
const LINE = "=".repeat(80);

const [target, triple = WINDOWS] = process.argv.slice(2);
if (!target) throw new Error("Name the file to write.");

function run(program: string, args: ReadonlyArray<string>): string {
  return execFileSync(program, [...args], {
    cwd: "apps/desktop",
    encoding: "utf8",
    maxBuffer: 1 << 28,
  });
}

function readText(path: string): string {
  const text = readFileSync(path, "utf8").replace(/\r\n?/g, "\n");
  return text.replace(/[ \t]+$/gm, "").replace(/^\n+|\s+$/g, "");
}

/** The packages that the app needs when it runs, with those of its macros. */
function shipped(metadata: Metadata): ReadonlyArray<Package> {
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const app = metadata.packages.find((one) => one.name === APP);
  if (!app) throw new Error(`cargo does not know ${APP}`);
  const seen = new Set([app.id]);
  for (const id of seen) {
    for (const dep of nodes.get(id)?.deps ?? []) {
      if (dep.dep_kinds.some((one) => one.kind === null)) seen.add(dep.pkg);
    }
  }
  return metadata.packages
    .filter((one) => seen.has(one.id) && !OWN.has(one.name))
    .sort((a, b) => a.name.localeCompare(b.name, "en"));
}

function licenseFiles(folder: string): ReadonlyArray<string> {
  return readdirSync(folder, { withFileTypes: true })
    .filter((file) => file.isFile() && LICENSE_FILE.test(file.name))
    .map((file) => readText(join(folder, file.name)));
}

const MIT_TERMS = `Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`;

/** A few crates name their license, and leave its text out of the package. */
function standardText(one: Package, all: ReadonlyArray<Package>): string {
  const license = one.license ?? "";
  if (/\bApache-2\.0\b/.test(license)) return apacheText(all);
  if (!/\bMIT\b/.test(license)) {
    throw new Error(`${one.name} ${one.version} has no license text`);
  }
  const sibling = all.find(
    (other) => other.repository === one.repository && other.authors.length > 0,
  );
  const authors = (sibling ?? one).authors
    .map((author) => author.replace(/\s*<.*>$/, ""))
    .join(", ");
  if (!authors) {
    const release = all.find(
      (other) =>
        other.name === one.name &&
        licenseFiles(dirname(other.manifest_path)).length > 0,
    );
    if (!release) throw new Error(`${one.name} names no author`);
    const text = licenseFiles(dirname(release.manifest_path)).join("\n\n");
    return `The package has no license file. This one is from ${release.name} ${release.version}.\n\n${text}`;
  }
  return `The MIT License (MIT)\n\nThe package has no license file. Its authors: ${authors}.\n\n${MIT_TERMS}`;
}

function apacheText(all: ReadonlyArray<Package>): string {
  const texts = all.flatMap((one) => licenseFiles(dirname(one.manifest_path)));
  const text = texts.find(
    (one) =>
      /^\s*Apache License\n\s*Version 2\.0/.test(one) &&
      one.includes("END OF TERMS AND CONDITIONS"),
  );
  if (!text) throw new Error("no package holds the text of Apache-2.0");
  return text;
}

function ofCrate(one: Package, all: ReadonlyArray<Package>) {
  const part = `${one.name} ${one.version} (${one.license ?? "see the text"})${one.repository ? `, ${one.repository}` : ""}`;
  const own = licenseFiles(dirname(one.manifest_path));
  // The kit of the icons brings the license of the icons only.
  const lacksOwn =
    one.license === "Apache-2.0" && !own.some((text) => /apache/i.test(text));
  const texts =
    own.length === 0 || lacksOwn ? [...own, standardText(one, all)] : own;
  return texts.map((text): Notice => ({ part, text }));
}

/** The crate brings the source of SQLite, and only names its own license. */
function ofSqlite(all: ReadonlyArray<Package>): ReadonlyArray<Notice> {
  const crate = all.find((one) => one.name === "libsqlite3-sys");
  if (!crate) return [];
  const folder = join(dirname(crate.manifest_path), "sqlite3");
  const source = readText(join(folder, "sqlite3.h"));
  const version = /^#define SQLITE_VERSION\s+"(.+)"$/m.exec(source)?.[1];
  const words = /The author disclaims copyright[\s\S]*?\n\*\*\n\*{20}/.exec(
    source,
  );
  if (!version || !words) throw new Error(`${folder} names no license`);
  return [
    {
      part: `SQLite ${version} (public domain), https://sqlite.org`,
      text: words[0]
        .replace(/\n\*{20}$/, "")
        .replace(/^\*\* ?/gm, "")
        .trim(),
    },
  ];
}

function decode(html: string): string {
  return html
    .replace(/<[^>]*>/g, "")
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&#(\d+);/g, (_, code) => String.fromCodePoint(Number(code)))
    .replace(/&#x([\da-f]+);/gi, (_, code) =>
      String.fromCodePoint(Number.parseInt(code, 16)),
    )
    .replace(/&amp;/g, "&");
}

/** The toolchain brings the notices of the library that it puts in each exe. */
function ofRust(): ReadonlyArray<Notice> {
  const root = run("rustc", ["--print", "sysroot"]).trim();
  const page = join(root, "share/doc/rust/COPYRIGHT-library.html");
  const texts = readText(page).match(/<pre>[\s\S]*?<\/pre>/g) ?? [];
  if (texts.length === 0) throw new Error(`${page} holds no license`);
  const part = `${run("rustc", ["--version"]).trim()}, the standard library (MIT OR Apache-2.0)`;
  return texts.map((text) => ({
    part,
    text: decode(text)
      .replace(/[ \t]+$/gm, "")
      .replace(/^\n+|\s+$/g, ""),
  }));
}

function ofModule(name: string, what: string): Notice {
  const scoped = name.replace("/", "+");
  const folder = readdirSync(MODULES).find((one) =>
    one.startsWith(`${scoped}@`),
  );
  if (!folder) throw new Error(`run pnpm install: ${name} is missing`);
  const [text] = licenseFiles(join(MODULES, folder, "node_modules", name));
  if (!text) throw new Error(`${name} has no license text`);
  return { part: `${name}: ${what}`, text };
}

/** The phone data came later than this script, so it can be missing. */
function ofPhone(): ReadonlyArray<Notice> {
  if (!existsSync(PHONE)) return [];
  const texts = licenseFiles(PHONE);
  if (texts.length === 0) throw new Error(`${PHONE} has no license text`);
  return texts.map((text) => ({
    part: "the numbering plans of the phone field",
    text,
  }));
}

/** Each text once, under all the parts that it belongs to. */
function grouped(notices: ReadonlyArray<Notice>): ReadonlyArray<string> {
  const groups = new Map<string, { parts: Set<string>; text: string }>();
  for (const notice of notices) {
    const key = notice.text.replace(/\s+/g, " ").toLowerCase();
    const group = groups.get(key) ?? { parts: new Set(), text: notice.text };
    group.parts.add(notice.part);
    groups.set(key, group);
  }
  return [...groups.values()].map(
    (group) =>
      `${LINE}\n${[...group.parts].map((part) => `* ${part}`).join("\n")}\n${LINE}\n\n${group.text}`,
  );
}

const metadata: Metadata = JSON.parse(
  run("cargo", [
    "metadata",
    "--format-version=1",
    "--locked",
    `--filter-platform=${triple}`,
  ]),
);
const crates = shipped(metadata);
const [pdfFonts] = readText(
  "apps/desktop/crates/core/assets/pdf-fonts.txt",
).split("\n");

const notices = [
  ofModule("@phosphor-icons/react", "the icons of the app and of a résumé"),
  ofModule("linkifyjs", "the list of top-level domains"),
  ofModule("date-fns", "the words of the calendar"),
  {
    part: (pdfFonts ?? "").replace(/^#\s*/, "pdf-fonts.txt: "),
    text: apacheText(crates),
  },
  ...ofPhone(),
  ...ofRust(),
  ...ofSqlite(crates),
  ...crates.flatMap((one) => ofCrate(one, crates)),
];

const intro = `Lanjut is free software under the GNU Affero General Public License, version 3
(LICENSE.txt). Its source code is at https://github.com/rimzzlabs/lanjut.

The fonts are under the SIL Open Font License (OFL.txt).

Lanjut also carries the parts below. The source code of each crate is at the
address beside its name, and at https://crates.io.`;

const file = `${[intro, ...grouped(notices)].join("\n\n\n")}\n`;
mkdirSync(dirname(target), { recursive: true });
// Old versions of Notepad join the lines without a carriage return.
writeFileSync(target, `\uFEFF${file.replace(/\n/g, "\r\n")}`);
console.log(
  `${target}: ${crates.length} crates, ${Math.round(file.length / 1024)} KB`,
);
