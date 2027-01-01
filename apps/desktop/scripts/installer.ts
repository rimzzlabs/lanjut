/**
 * Builds the Windows app and its installer: one file that a person downloads
 * and opens. It needs Inno Setup 7 (https://jrsoftware.org/isinfo.php).
 *
 * Run from the root: bun apps/desktop/scripts/installer.ts
 *
 *   --no-build     take the build that is there (cargo build --profile ship)
 *   --sign=<tool>  sign the app, the installer, and the uninstaller. The tool is
 *                  a command, with $f for the file and $q for a quote
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

const TARGET = resolve("apps/desktop/target");
const TRIPLE = "x86_64-pc-windows-msvc";
const PROFILE = "ship";
const EXE = join(TARGET, PROFILE, "lanjut.exe");
const LICENSES = join(TARGET, "licenses/THIRD-PARTY-LICENSES.txt");
const OUTPUT = join(TARGET, "installer");
const SCRIPT = resolve("apps/desktop/installer/lanjut.iss");
const SIGN = "--sign=";

function run(program: string, args: ReadonlyArray<string>, cwd = "."): void {
  execFileSync(program, [...args], { cwd, stdio: "inherit" });
}

function compiler(): string {
  const { ISCC, LOCALAPPDATA = "", ProgramFiles = "" } = process.env;
  const places = [
    ISCC ?? "",
    join(LOCALAPPDATA, "Programs/Inno Setup 7/ISCC.exe"),
    join(ProgramFiles, "Inno Setup 7/ISCC.exe"),
  ];
  const found = places.find((place) => place && existsSync(place));
  if (!found) throw new Error("Install Inno Setup 7, or set ISCC to its path.");
  return found;
}

/** A clean PC has no Visual C++ runtime, and the app does not start then. */
function checkRuntime(): void {
  const imports = readFileSync(EXE).toString("latin1");
  if (/VCRUNTIME\d+|MSVCP\d+/i.test(imports)) {
    throw new Error(
      "The app needs the Visual C++ runtime. Unset RUSTFLAGS, because it replaces apps/desktop/.cargo/config.toml.",
    );
  }
}

/** A build with the smoke test lands at the same place, and is not for people. */
function checkHasNoSmokeTest(): void {
  if (!readFileSync(EXE).includes("this build has no smoke test")) {
    throw new Error(
      "The app holds the smoke test. Run this script without --no-build.",
    );
  }
}

const args = process.argv.slice(2);
const sign = args.find((one) => one.startsWith(SIGN))?.slice(SIGN.length);
const iscc = compiler();
if (!args.includes("--no-build")) {
  run("cargo", ["build", "--profile", PROFILE, "--locked"], "apps/desktop");
}
checkRuntime();
checkHasNoSmokeTest();
run("bun", ["apps/desktop/scripts/licenses.ts", LICENSES, TRIPLE]);
run(iscc, [
  "/Qp",
  `/DExe=${EXE}`,
  `/DLicenses=${LICENSES}`,
  `/DOutput=${OUTPUT}`,
  ...(sign ? ["/DSign=lanjut", `/Slanjut=${sign}`] : []),
  SCRIPT,
]);

const version = /^version = "(.+)"$/m.exec(
  readFileSync("apps/desktop/Cargo.toml", "utf8"),
)?.[1];
const file = join(OUTPUT, `Lanjut-${version}-x64-setup.exe`);
const hash = createHash("sha256").update(readFileSync(file)).digest("hex");
console.log(`${file}\n${statSync(file).size} bytes, SHA-256 ${hash}`);
