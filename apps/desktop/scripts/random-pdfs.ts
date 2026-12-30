/**
 * Small PDFs that no Lanjut template prints: each one is written by hand, with
 * the text operators, the gaps, and the kinds of fonts that other apps use.
 */
import { createRandom } from "./parity-files";

const random = createRandom(23);
const pick = <T>(values: ReadonlyArray<T>): T => values[random(values.length)];
const chance = (percent: number) => random(100) < percent;
const real = (least: number, most: number, digits = 2) =>
  (least + ((most - least) * random(10_001)) / 10_000).toFixed(digits);

const WORDS = [
  "Senior",
  "Engineer",
  "2019",
  "-",
  "Present",
  "Acme",
  "(Corp)",
  "caf\\351",
  "\\223quoted\\224",
  "\\225",
  "a\\\\b",
  "f\\336 n",
  " ",
  "  ",
  "\\240",
  "\\255",
  "me@example.com",
  "x\\012y",
  "ABC",
  "\\200\\201",
].map((word) => word.replace(/^\((.*)\)$/, "\\($1\\)"));

const DIFFERENCES = [
  "[32 /space 65 /Eacute /uni20AC /u0041 /g0042 /C67 /c1a /f_t /G43 /.notdef /Lslash]",
  "[65 /fi /fl /Aring 97 /bullet /afii10017 /unknownname /c120]",
  "[1 /one /two 200 /germandbls 0 /zero]",
];

const CMAPS = [
  "2 beginbfrange <0041> <0050> <0061> <0051> <0053> [<00660069> <D83CDF89> <00E9>] endbfrange",
  "3 beginbfchar <0041> <0660> <0042> <05D0> <0043> <0301> endbfchar 1 beginbfrange <0044> <0060> <20> endbfrange",
  "1 beginbfrange <0041> <0060> <00F8> endbfrange 1 beginbfchar <0061> <> endbfchar",
  "1 beginbfrange <41> <5A> <0031> endbfrange 1 beginbfchar <0061> 65 endbfchar",
  "2 beginbfchar <0041> <00AD> <0042> <0020> endbfchar 1 beginbfrange <0043> <0050> <FB00> endbfrange",
];
const cmapOf = (body: string) =>
  `/CIDInit /ProcSet findresource begin begincmap /CMapName /X def % note
1 begincodespacerange <0000> <FFFF> endcodespacerange ${body} endcmap end`;

interface Parts {
  objects: string[];
  add: (body: string) => number;
}

const streamOf = (body: string, extra = "") =>
  `<< /Length ${body.length} ${extra}>>\nstream\n${body}\nendstream`;

const widths = (count: number) =>
  `[${Array.from({ length: count }, () => pick([0, 250, 278, 333.5, 500, 556, 600, 722, 1000])).join(" ")}]`;

function simpleFont(parts: Parts): string {
  const name = pick([
    "Helvetica",
    "Times-Roman",
    "Courier",
    "Arial,Bold",
    "TimesNewRomanPSMT",
    "ABCDEF+Garamond",
    "Symbol",
    "ZapfDingbats",
    "Wingdings",
    "Some_Sans",
  ]);
  const type = pick(["Type1", "TrueType", "Type1"]);
  const base = pick(["", "/WinAnsiEncoding", "/MacRomanEncoding", "/Odd"]);
  const encoding = chance(30)
    ? `<< ${base && `/BaseEncoding ${base}`} /Differences ${pick(DIFFERENCES)} >>`
    : base;
  const own = [`/Type /Font /Subtype /${type} /BaseFont /${name}`];
  if (encoding) own.push(`/Encoding ${encoding}`);
  if (chance(50))
    own.push(`/FirstChar 32 /LastChar 255 /Widths ${widths(224)}`);
  if (chance(60)) {
    const font = pick([name, name, name.slice(0, 5), "Other"]);
    const missing = chance(40) ? `/MissingWidth ${random(700)}` : "";
    own.push(
      `/FontDescriptor ${parts.add(`<< /Type /FontDescriptor /FontName /${font} /Flags ${pick([4, 32, 36, 0, 6])} ${missing} >>`)} 0 R`,
    );
  }
  if (chance(25)) {
    own.push(`/ToUnicode ${parts.add(streamOf(cmapOf(pick(CMAPS))))} 0 R`);
  }
  return `<< ${own.join(" ")} >>`;
}

function compositeFont(parts: Parts): string {
  const ordering = pick(["Identity", "Identity", "Identity", "GB1"]);
  const descriptor = chance(92)
    ? `/FontDescriptor ${parts.add("<< /Type /FontDescriptor /FontName /AAAAAA+Noto /Flags 4 >>")} 0 R`
    : "";
  const width = pick([
    "",
    `/W [65 ${widths(26)} 97 122 480.5]`,
    `/W [32 126 ${random(900)}] /DW 700.4`,
    "/DW 250",
  ]);
  const descendant = parts.add(
    `<< /Type /Font /Subtype /${pick(["CIDFontType2", "CIDFontType0"])} /BaseFont /AAAAAA+Noto /CIDSystemInfo << /Registry (Adobe) /Ordering (${ordering}) /Supplement 0 >> ${descriptor} ${width} >>`,
  );
  const encoding = pick(["Name", "Name", "Name", "Stream", "Known"]);
  const encodings = {
    Name: () => "/Identity-H",
    Known: () => "/UniGB-UCS2-H",
    Stream: () =>
      `${parts.add(
        streamOf(
          `begincmap 2 begincodespacerange <00> <40> <4100> <7AFF> endcodespacerange
1 begincidrange <4100> <4aff> 60 endcidrange 1 begincidchar <20> 32 endcidchar endcmap`,
        ),
      )} 0 R`,
  };
  const unicode = chance(75)
    ? `/ToUnicode ${chance(10) ? "/Identity-H" : `${parts.add(streamOf(cmapOf(pick(CMAPS))))} 0 R`}`
    : "";
  return `<< /Type /Font /Subtype /Type0 /BaseFont /AAAAAA+Noto /Encoding ${encodings[encoding as keyof typeof encodings]()} /DescendantFonts [${descendant} 0 R] ${unicode} >>`;
}

function drawnFont(parts: Parts): string {
  // A glyph with "d1" states its box. With "d0" it does not, and pdf.js then
  // guesses the box of a font that has none from the drawing. The desktop app
  // does not, so such a font has a box here.
  const isBoxed = chance(50);
  const glyph = parts.add(
    streamOf(
      isBoxed
        ? "500 0 0 0 90 110 d1 0 0 90 110 re f"
        : "500 0 d0 0 0 100 100 re f",
    ),
  );
  const side = () => (isBoxed ? random(3) : 1 + random(3));
  const matrix = pick([
    "[0.001 0 0 0.001 0 0]",
    "[0.01 0 0 0.01 0 0]",
    "[1 0 0 1 0 0]",
  ]);
  return `<< /Type /Font /Subtype /Type3 /FontBBox [0 0 ${side()} ${side()}] /FontMatrix ${matrix} /CharProcs << /A ${glyph} 0 R >> /Encoding << /Differences [65 /A /B /C] >> /FirstChar 65 /LastChar 70 /Widths ${widths(6)} /Resources << >> >>`;
}

const literal = () =>
  `(${Array.from({ length: 1 + random(3) }, () => pick(WORDS)).join(pick(["", " ", " "]))})`;
const wide = () =>
  `<${Array.from({ length: 1 + random(12) }, () =>
    pick([
      0x20, 0x41, 0x42, 0x43, 0x44, 0x4d, 0x50, 0x51, 0x52, 0x53, 0x5a, 0x61,
    ])
      .toString(16)
      .padStart(4, "0"),
  ).join("")}>`;

function operators(fonts: number, forms: ReadonlyArray<string>): string {
  const lines: string[] = [];
  const text = () => (chance(35) ? wide() : literal());
  const setFont = () =>
    lines.push(
      `/F${random(fonts + 1)} ${pick([8, 10, 10, 11.5, 12, 1, 24])} Tf`,
    );
  if (chance(25)) {
    lines.push(
      pick([
        "0.75 0 0 0.75 0 0 cm",
        "1 0 0 -1 0 792 cm",
        "0 1 -1 0 600 0 cm",
        "0.9 0.1 -0.1 0.9 5 5 cm",
      ]),
    );
  }
  lines.push("BT");
  setFont();
  lines.push(`1 0 0 1 ${real(20, 100)} ${real(600, 780)} Tm`);
  const count = 6 + random(40);
  for (let index = 0; index < count; index += 1) {
    const kind = random(24);
    if (kind < 6) lines.push(`${text()} Tj`);
    else if (kind < 10) {
      const parts = Array.from({ length: 1 + random(6) }, () =>
        chance(45)
          ? pick([
              -20,
              -80,
              -101,
              -102,
              -103,
              -250,
              -599,
              -600,
              -601,
              -900,
              30,
              199,
              200,
              201,
              700,
              0,
              real(-300, 300),
            ])
          : text(),
      );
      lines.push(`[${parts.join(" ")}] TJ`);
    } else if (kind === 10) lines.push(`${text()} '`);
    else if (kind === 11)
      lines.push(`${real(0, 4)} ${real(-1, 2)} ${text()} "`);
    else if (kind < 15)
      lines.push(
        `${pick(["0", "0", real(-30, 200)])} ${pick([-12, -14, -2, -3, 3, 0, -30])} ${pick(["Td", "Td", "TD"])}`,
      );
    else if (kind === 15)
      lines.push(pick(["T*", `${random(20)} TL`, `${random(20)} TL T*`]));
    else if (kind === 16) lines.push(`${pick([0, 0, 0.5, 2, -0.3])} Tc`);
    else if (kind === 17) lines.push(`${pick([0, 0, 3, -1, 6])} Tw`);
    else if (kind === 18) lines.push(`${pick([100, 100, 80, 120])} Tz`);
    else if (kind === 19) lines.push(`${pick([0, 0, 4, -3])} Ts`);
    else if (kind === 20) setFont();
    else if (kind === 21) {
      const turn = pick([
        "1 0 0 1",
        "1 0 0 1",
        "0 1 -1 0",
        "-1 0 0 -1",
        "0 -1 1 0",
        "0.8 0.6 -0.6 0.8",
        "2 0 0 2",
      ]);
      lines.push(`${turn} ${real(-50, 650)} ${real(-20, 820)} Tm`);
    } else if (kind === 22) {
      lines.push(
        pick([
          "/Span BMC",
          "/P << /MCID 0 >> BDC",
          "EMC",
          "q",
          "Q",
          "/G1 gs",
          "/G2 gs",
          "0.5 g 1 0 0 RG",
          "Tj",
          "7 Tm",
        ]),
      );
    } else if (forms.length > 0) {
      lines.push(
        `ET q 1 0 0 1 ${random(90)} ${random(90)} cm /${pick(forms)} Do Q BT`,
      );
      setFont();
      lines.push(`1 0 0 1 ${real(20, 300)} ${real(100, 780)} Tm`);
    }
  }
  lines.push("ET");
  return lines.join("\n");
}

const ADDRESSES = [
  "https://example.com/a?b=c",
  "HTTPS://Example.com",
  "www.example.com/x y",
  "mailto:me@example.com",
  "tel:+62 812",
  "ftp://a.b/c",
  "file:///etc",
  "github.com/x",
  "https://m\\303\\274nchen.de/\\303\\274",
  "https://caf\\351.fr",
  "",
];

function annotation(): string {
  const [x, y] = [random(300), random(780)];
  const action = pick([
    `/A << /S /URI /URI (${pick(ADDRESSES)}) >>`,
    `/A << /S /URI /URI (${pick(ADDRESSES)}) >>`,
    `/A << /S /GoTo /D [0 /Fit] >>`,
    `/A << /S /Launch /F (${pick(ADDRESSES)}) >>`,
    `/A << /S /JavaScript /JS (app.launchURL\\("${pick(ADDRESSES)}", true\\)) >>`,
    `/AA << /D << /S /URI /URI (${pick(ADDRESSES)}) >> >>`,
  ]);
  return `<< /Type /Annot /Subtype /${chance(90) ? "Link" : "Text"} /Rect [${x + random(300)} ${y} ${x} ${y + random(60)}] ${chance(20) ? `/F ${pick([1, 2, 4, 32])}` : ""} ${action} >>`;
}

/** One PDF of one or two pages. Every character of it is one byte. */
export function randomPdf(): string {
  const objects: string[] = ["", ""];
  const parts: Parts = {
    objects,
    add: (body) => objects.push(body),
  };
  const count = 1 + random(4);
  const fonts = Array.from({ length: count }, () => {
    const kind = random(10);
    if (kind < 5) return parts.add(simpleFont(parts));
    return parts.add(kind < 9 ? compositeFont(parts) : drawnFont(parts));
  });
  const fontList = `/Font << ${fonts.map((id, index) => `/F${index} ${id} 0 R`).join(" ")} >>`;
  const states = `/ExtGState << /G1 << /Font [${pick(fonts)} 0 R 9] >> /G2 << /CA 1 >> >>`;
  const forms = Array.from({ length: random(3) }, (_, index) => {
    const own = chance(50) ? `/Resources << ${fontList} >> ` : "";
    const turn = chance(50)
      ? `/Matrix [1 0 0 1 ${random(40)} ${random(40)}] `
      : "";
    const id = objects.length + 1;
    const inner = chance(30) ? [`X${index}`] : [];
    parts.add(
      streamOf(
        operators(count, inner),
        `/Type /XObject /Subtype /Form /BBox [0 0 600 800] ${own}${turn}`,
      ),
    );
    return id;
  });
  const formList = `/XObject << ${forms.map((id, index) => `/X${index} ${id} 0 R`).join(" ")} >>`;
  const pages = Array.from({ length: 1 + random(2) }, () => {
    const contents = Array.from({ length: 1 + random(2) }, () =>
      parts.add(
        streamOf(
          operators(
            count,
            forms.map((_, index) => `X${index}`),
          ),
        ),
      ),
    );
    const links = Array.from({ length: random(4) }, annotation).join(" ");
    const crop = chance(20) ? "/CropBox [50 50 400 700]" : "";
    return parts.add(
      `<< /Type /Page /Parent 2 0 R ${crop} /Annots [${links}] /Contents [${contents.map((id) => `${id} 0 R`).join(" ")}] >>`,
    );
  });
  objects[0] = "<< /Type /Catalog /Pages 2 0 R >>";
  objects[1] = `<< /Type /Pages /Count ${pages.length} /Kids [${pages.map((id) => `${id} 0 R`).join(" ")}] /MediaBox [0 0 612 792] /Resources << ${fontList} ${states} ${formList} >> >>`;
  const creator = pick([
    "Lanjut \\(ketat\\)",
    "Lanjut \\(nothing\\)",
    "Word",
    "\\376\\377\\000W",
  ]);
  const info = parts.add(`<< /Creator (${creator}) >>`);

  const bodies = objects.map(
    (body, index) => `${index + 1} 0 obj\n${body}\nendobj\n`,
  );
  const head = "%PDF-1.7\n";
  let at = head.length;
  const places = bodies.map((body) => {
    const place = at;
    at += body.length;
    return `${String(place).padStart(10, "0")} 00000 n \n`;
  });
  return `${head}${bodies.join("")}xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${places.join("")}trailer << /Size ${objects.length + 1} /Root 1 0 R /Info ${info} 0 R >>\nstartxref\n${at}\n%%EOF\n`;
}
