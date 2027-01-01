/**
 * Builds the Mac app and its download: a disk image with Lanjut Desktop.app.
 * It uses only the tools of macOS, and it signs ad hoc, without an Apple account.
 *
 * Run from the root on a Mac: bun apps/desktop/scripts/mac-package.ts
 *
 *   --no-build     take the build that is there (cargo build --profile ship)
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  mkdirSync,
  readFileSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";

const DESKTOP = resolve("apps/desktop");
const LOGO = resolve("apps/web/public/favicon.svg");
/** The file is not "Lanjut.app", because the older Lanjut app has that name. */
const NAME = "Lanjut Desktop";
const PROFILE = "ship";
const EXE = join(DESKTOP, "target", PROFILE, "lanjut");
const TRIPLE = "aarch64-apple-darwin";
const OUTPUT = join(DESKTOP, "target/package");
const IMAGE = join(OUTPUT, "image");
const APP = join(IMAGE, `${NAME}.app`);
const CONTENTS = join(APP, "Contents");
const RESOURCES = join(CONTENTS, "Resources");
const ICON = join(OUTPUT, "icon.svg");
const ICON_SET = join(OUTPUT, "Lanjut.iconset");
/** macOS draws an icon of 824 points on a canvas of 1024. */
const MARGIN = (1024 / 824 - 1) / 2;

function run(program: string, args: ReadonlyArray<string>): void {
  execFileSync(program, [...args], { stdio: ["ignore", "ignore", "inherit"] });
}

/** Draws the logo of the web app with the margin that macOS wants. */
function writeIcon(): void {
  const logo = readFileSync(LOGO, "utf8");
  const size = Number(/viewBox="0 0 (\d+) \1"/.exec(logo)?.[1]);
  if (!size) throw new Error(`${LOGO} is not a square from 0 0.`);
  const edge = -size * MARGIN;
  const whole = size * (1 + 2 * MARGIN);
  writeFileSync(
    ICON,
    logo.replace(
      /viewBox="[^"]+"/,
      `viewBox="${edge} ${edge} ${whole} ${whole}"`,
    ),
  );
  mkdirSync(ICON_SET);
  for (const points of [16, 32, 128, 256, 512]) {
    for (const scale of [1, 2]) {
      const pixels = String(points * scale);
      const name = `icon_${points}x${points}${scale === 2 ? "@2x" : ""}.png`;
      run("sips", [
        ...["-s", "format", "png", "-z", pixels, pixels, ICON],
        ...["--out", join(ICON_SET, name)],
      ]);
    }
  }
  run("iconutil", [
    "-c",
    "icns",
    ICON_SET,
    "-o",
    join(RESOURCES, "Lanjut.icns"),
  ]);
}

function writePlist(version: string): void {
  const plist = join(CONTENTS, "Info.plist");
  copyFileSync(join(DESKTOP, "macos/Info.plist"), plist);
  for (const key of ["CFBundleShortVersionString", "CFBundleVersion"]) {
    run("plutil", ["-insert", key, "-string", version, plist]);
  }
  run("plutil", ["-lint", plist]);
}

if (process.platform !== "darwin" || process.arch !== "arm64") {
  throw new Error("Run this on a Mac with Apple silicon.");
}
const version = /^version = "(.+)"$/m.exec(
  readFileSync(join(DESKTOP, "Cargo.toml"), "utf8"),
)?.[1];
if (!version) throw new Error("apps/desktop/Cargo.toml has no version.");

if (!process.argv.includes("--no-build")) {
  execFileSync("cargo", ["build", "--profile", PROFILE, "--locked"], {
    cwd: DESKTOP,
    stdio: "inherit",
  });
}
rmSync(OUTPUT, { recursive: true, force: true });
mkdirSync(RESOURCES, { recursive: true });
mkdirSync(join(CONTENTS, "MacOS"));
copyFileSync(EXE, join(CONTENTS, "MacOS/lanjut"));
writeIcon();
writePlist(version);
execFileSync(
  "bun",
  [
    "apps/desktop/scripts/licenses.ts",
    join(RESOURCES, "THIRD-PARTY-LICENSES.txt"),
    TRIPLE,
  ],
  { stdio: "inherit" },
);
// The hardened runtime is what a notarization asks for later.
run("codesign", ["--force", "--options", "runtime", "--sign", "-", APP]);
run("codesign", ["--verify", "--strict", "--deep", APP]);

symlinkSync("/Applications", join(IMAGE, "Applications"));
const file = join(OUTPUT, `Lanjut-Desktop-${version}-arm64.dmg`);
run("hdiutil", [
  ...["create", "-quiet", "-volname", NAME, "-fs", "HFS+"],
  ...["-format", "ULMO", "-srcfolder", IMAGE, file],
]);
run("hdiutil", ["verify", "-quiet", file]);
// A second copy of the app on the disk can open in place of the installed one.
for (const rest of [IMAGE, ICON, ICON_SET]) {
  rmSync(rest, { recursive: true });
}
const hash = createHash("sha256").update(readFileSync(file)).digest("hex");
console.log(`${file}\n${statSync(file).size} bytes, SHA-256 ${hash}`);
