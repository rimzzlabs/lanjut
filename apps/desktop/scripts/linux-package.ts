/**
 * Builds the Linux app and its package for Debian and Ubuntu, for amd64. The
 * build runs in a container of Ubuntu 22.04, so it needs Docker. The files of
 * the build are in target/linux, and the package is in target/package.
 *
 * Run from the root: bun apps/desktop/scripts/linux-package.ts
 *
 *   --no-build     take the build that is there
 *   --again=2      add "+2" to the version, so that apt takes the package as an
 *                  upgrade of an earlier one with the same version
 *
 * `build` and `stage` know no package format. The next format takes the folder
 * that `stage` makes, as `deb` does.
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  chmodSync,
  copyFileSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { gzipSync } from "node:zlib";

const ROOT = resolve(".");
const DESKTOP = join(ROOT, "apps/desktop");
const PARTS = join(DESKTOP, "linux");
const PUBLIC = join(ROOT, "apps/web/public");
const WORK = join(DESKTOP, "target/linux");
const OUTPUT = join(DESKTOP, "target/package");
/** What the package puts on the disk of a person. */
const TREE = join(WORK, "tree");
const DOC = `usr/share/doc`;
const PROFILE = "ship";
const TRIPLE = "x86_64-unknown-linux-gnu";
const IMAGE = "lanjut-linux-build";
/**
 * The package, the program, and the icon. The app before this one (up to 1.8)
 * has the same names, and the same desktop entry, so this package replaces it.
 */
const NAME = "lanjut";
const ENTRY = "Lanjut.desktop";
const CRATE = "lanjut-desktop";
const PROGRAM = `usr/bin/${NAME}`;
const MAINTAINER = "Rizki Citra <rimzzlabs@proton.me>";
/** The glibc of Ubuntu 22.04. */
const GLIBC = [2, 35] as const;
const ICONS = [16, 24, 32, 48, 64, 128, 256, 512];

/**
 * Libraries that come with the package. The older app updates with `dpkg -i`,
 * which installs no missing library, and a new Ubuntu 26.04 has none for the
 * keyboard of X11. The three must be of one version, because they share memory.
 */
const OWN_LIBRARIES = `usr/lib/${NAME}`;
const CARRIED = [
  ["libxkbcommon.so.0", "libxkbcommon0"],
  ["libxkbcommon-x11.so.0", "libxkbcommon-x11-0"],
  ["libxcb-xkb.so.1", "libxcb-xkb1"],
] as const;

/** What the program opens when it runs, so dpkg-shlibdeps does not see it. */
const OPENS = ["libegl1", "libwayland-client0", "libwayland-egl1"];
/** GPUI ends with a panic on a system with no font. */
const FONT = "fonts-dejavu-core | fonts-noto-core | fonts-liberation";
/** The names of the keys, for the keyboard library that we carry. */
const KEYS = "xkb-data";
const RECOMMENDS = [
  // The driver of a graphics card. Each desktop has the first, but a plain
  // Ubuntu 22.04 with the older app does not. In Depends it would stop `dpkg -i`.
  "libvulkan1",
  "mesa-vulkan-drivers | vulkan-icd",
  "libgl1-mesa-dri",
  // The file dialogs.
  "xdg-desktop-portal",
  "xdg-desktop-portal-gtk | xdg-desktop-portal-backend",
  // The links and the feedback form.
  "xdg-utils",
  "ca-certificates",
];

function read(path: string): string {
  return readFileSync(path, "utf8");
}

function run(program: string, args: ReadonlyArray<string>): string {
  return execFileSync(program, [...args], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "inherit"],
  }).trim();
}

const numbered = /^version = "(.+)"$/m.exec(
  read(join(DESKTOP, "Cargo.toml")),
)?.[1];
if (!numbered) throw new Error("apps/desktop/Cargo.toml has no version.");
const again = process.argv.find((value) => value.startsWith("--again="));
if (again && !/^--again=[1-9]\d*$/.test(again)) {
  throw new Error("--again takes a number, such as --again=2.");
}
const version = again ? `${numbered}+${again.split("=")[1]}` : numbered;
const commit = run("git", ["log", "-1", "--format=%h"]);
/** The same commit gives the same package. */
const time = Number(run("git", ["log", "-1", "--format=%ct"]));

/** Runs a program in the container, as the person, so no file is of root. */
function inside(
  args: ReadonlyArray<string>,
  folder = "/work",
  shows = false,
): string {
  const user = `${process.getuid?.()}:${process.getgid?.()}`;
  const registry = join(
    process.env.CARGO_HOME ?? join(homedir(), ".cargo"),
    "registry",
  );
  // Docker makes a missing folder as root.
  mkdirSync(registry, { recursive: true });
  mkdirSync(join(WORK, "cargo/registry"), { recursive: true });
  const command = [
    ...["run", "--rm", "--init", "--user", user, "--workdir", folder],
    ...["--volume", `${ROOT}:/source:ro`, "--volume", `${WORK}:/work`],
    ...["--volume", `${registry}:/work/cargo/registry`],
    ...["--env", "HOME=/work", "--env", "CARGO_HOME=/work/cargo"],
    ...["--env", "CARGO_TARGET_DIR=/work/target"],
    ...["--env", `SOURCE_DATE_EPOCH=${time}`],
    ...[IMAGE, ...args],
  ];
  if (!shows) return run("docker", command);
  execFileSync("docker", command, { stdio: "inherit" });
  return "";
}

function prepare(): void {
  const rust = /^channel = "(.+)"$/m.exec(
    read(join(DESKTOP, "rust-toolchain.toml")),
  )?.[1];
  if (!rust) throw new Error("rust-toolchain.toml has no channel.");
  execFileSync(
    "docker",
    ["build", "--tag", IMAGE, "--build-arg", `RUST=${rust}`, PARTS],
    { stdio: "inherit" },
  );
}

function build(): void {
  // The old kind of path also counts for what a library of ours needs.
  const path = `-Wl,--disable-new-dtags,-rpath,$ORIGIN/../lib/${NAME}`;
  inside(
    [
      ...["cargo", "rustc", "--profile", PROFILE, "--locked", "-p", CRATE],
      ...["--bin", "lanjut", "--", "-C", `link-arg=${path}`],
    ],
    "/source/apps/desktop",
    true,
  );
}

/** The program must start on the oldest system, and hold no smoke test. */
function checkProgram(): void {
  const program = `/work/tree/${PROGRAM}`;
  if (!readFileSync(join(TREE, PROGRAM)).includes("has no smoke test")) {
    throw new Error("The program holds the smoke test.");
  }
  const symbols = inside(["objdump", "-T", program]);
  const versions = [...symbols.matchAll(/GLIBC_(\d+)\.(\d+)/g)].map(
    (one) => [Number(one[1]), Number(one[2])] as const,
  );
  const [major, minor] = versions.reduce((a, b) =>
    b[0] > a[0] || (b[0] === a[0] && b[1] > a[1]) ? b : a,
  );
  console.log(`The program needs glibc ${major}.${minor}.`);
  if (major !== GLIBC[0] || minor > GLIBC[1]) {
    throw new Error(`It must need glibc ${GLIBC.join(".")} at most.`);
  }
  if (/\s\.symtab\s/.test(inside(["readelf", "-SW", program]))) {
    throw new Error("The program is not stripped.");
  }
}

function put(path: string, content: string | Uint8Array): void {
  const file = join(TREE, path);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
}

/** Puts the libraries of Ubuntu 22.04 in, and gives their licenses. */
function carry(): ReadonlyArray<readonly [string, string]> {
  mkdirSync(join(TREE, OWN_LIBRARIES), { recursive: true });
  return CARRIED.map(([file, name]) => {
    const from = `/usr/lib/x86_64-linux-gnu/${file}`;
    inside(["cp", "--dereference", from, `/work/tree/${OWN_LIBRARIES}/`]);
    return [file, inside(["cat", `/usr/share/doc/${name}/copyright`])];
  });
}

/** Each library is there, and ours are the ones that the program takes. */
function checkLibraries(): void {
  const found = inside(["ldd", `/work/tree/${PROGRAM}`]);
  for (const [file] of CARRIED) {
    const line = found.split("\n").find((one) => one.includes(`${file} =>`));
    if (!line?.includes(`/lib/${NAME}/${file}`)) {
      throw new Error(`The program does not take our ${file}:\n${found}`);
    }
  }
}

/** The license of Lanjut, of its fonts, and of all that it carries. */
function writeLicenses(carried: ReturnType<typeof carry>): void {
  const file = join(WORK, "THIRD-PARTY-LICENSES.txt");
  execFileSync("bun", ["apps/desktop/scripts/licenses.ts", file, TRIPLE], {
    stdio: "inherit",
  });
  const others = read(file)
    .replace(/^\uFEFF/, "")
    .replace(/\r\n/g, "\n");
  const line = "=".repeat(80);
  const part = (name: string, text: string) =>
    `${line}\n${name}\n${line}\n\n${text.trim()}\n`;
  const text = [
    `Lanjut\nCopyright: 2026-2027 Rizki Citra\nLicense: AGPL-3.0-only\nSource: https://github.com/rimzzlabs/lanjut\n`,
    others,
    part("LICENSE.txt", read(join(ROOT, "LICENSE"))),
    part("OFL.txt", read(join(PUBLIC, "fonts/OFL.txt"))),
    ...carried.map(([name, license]) => part(name, license)),
  ];
  put(`${DOC}/${NAME}/copyright`, text.join("\n"));
}

/** Files that a package of any format holds. */
function stage(): void {
  rmSync(TREE, { recursive: true, force: true });
  put(PROGRAM, readFileSync(join(WORK, "target", PROFILE, "lanjut")));
  checkProgram();
  const carried = carry();
  checkLibraries();
  for (const [name, folder] of [
    [ENTRY, "applications"],
    ["org.lanjut.Lanjut.metainfo.xml", "metainfo"],
  ] as const) {
    put(`usr/share/${folder}/${name}`, readFileSync(join(PARTS, name)));
    const path = `/work/tree/usr/share/${folder}/${name}`;
    if (folder === "applications") inside(["desktop-file-validate", path]);
    else inside(["appstreamcli", "validate", "--no-net", path]);
  }
  const icons = "usr/share/icons/hicolor";
  const logo = `${icons}/scalable/apps/${NAME}.svg`;
  put(logo, readFileSync(join(PUBLIC, "favicon.svg")));
  for (const size of ICONS.map(String)) {
    const icon = `${icons}/${size}x${size}/apps/${NAME}.png`;
    put(icon, "");
    inside([
      ...["rsvg-convert", "--width", size, "--height", size],
      ...["--output", `/work/tree/${icon}`, `/work/tree/${logo}`],
    ]);
  }
  writeLicenses(carried);
}

function filesOf(folder: string): ReadonlyArray<string> {
  return readdirSync(folder, { withFileTypes: true }).flatMap((one) => {
    const path = join(folder, one.name);
    return one.isDirectory() ? filesOf(path) : [path];
  });
}

/** The modes of the files do not come from the umask of the person. */
function setModes(folder: string): void {
  chmodSync(folder, 0o755);
  for (const one of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, one.name);
    if (one.isDirectory()) setModes(path);
    else chmodSync(path, path === join(TREE, PROGRAM) ? 0o755 : 0o644);
  }
}

/** The libraries that the program names, as packages of Ubuntu 22.04. */
function linked(): ReadonlyArray<string> {
  mkdirSync(join(WORK, "debian"), { recursive: true });
  writeFileSync(
    join(WORK, "debian/control"),
    `Source: ${NAME}\n\nPackage: ${NAME}\nArchitecture: amd64\n`,
  );
  const found = inside([
    ...["dpkg-shlibdeps", "-O", `tree/${PROGRAM}`],
    ...CARRIED.map(([file]) => `tree/${OWN_LIBRARIES}/${file}`),
  ]);
  const list = /^shlibs:Depends=(.+)$/m.exec(found)?.[1];
  if (!list) throw new Error("dpkg-shlibdeps found no library.");
  const own = CARRIED.map(([, name]) => name as string);
  return list.split(", ").filter((one) => !own.includes(one.split(" ")[0]));
}

function deb(): string {
  const date = new Date(time * 1000).toUTCString().replace("GMT", "+0000");
  const changelog = `${NAME} (${version}) unstable; urgency=medium\n\n  * Build of the commit ${commit}.\n\n -- ${MAINTAINER}  ${date}\n`;
  put(`${DOC}/${NAME}/changelog.gz`, gzipSync(changelog, { level: 9 }));
  const files = filesOf(TREE).toSorted();
  const size = files.reduce((sum, file) => sum + statSync(file).size, 0);
  const names = linked().map((one) => one.split(" ")[0]);
  const depends = [
    ...linked(),
    ...OPENS.filter((one) => !names.includes(one)),
    KEYS,
    FONT,
  ];
  const control = `Package: ${NAME}
Version: ${version}
Architecture: amd64
Maintainer: ${MAINTAINER}
Installed-Size: ${Math.ceil(size / 1024)}
Depends: ${depends.join(", ")}
Recommends: ${RECOMMENDS.join(", ")}
Section: editors
Priority: optional
Homepage: https://lanjut.org
Description: résumé builder that hiring software can read
 Lanjut is a free résumé builder. You write on the page that you print, and
 your résumés stay on your computer. There is no account.
 .
 It exports to PDF, Word, and plain text, and it holds cover letters and a
 tracker for job applications.
`;
  const sums = files.map((file) => {
    const sum = createHash("md5").update(readFileSync(file)).digest("hex");
    return `${sum}  ${relative(TREE, file)}\n`;
  });
  put("DEBIAN/control", control);
  put("DEBIAN/md5sums", sums.join(""));
  setModes(TREE);
  const name = `${NAME}_${version}_amd64.deb`;
  inside([
    ...["dpkg-deb", "--root-owner-group", "-Zxz", "--build"],
    ...["/work/tree", `/work/${name}`],
  ]);
  rmSync(join(TREE, "DEBIAN"), { recursive: true });
  mkdirSync(OUTPUT, { recursive: true });
  copyFileSync(join(WORK, name), join(OUTPUT, name));
  rmSync(join(WORK, name));
  console.log(control);
  return join(OUTPUT, name);
}

if (process.platform !== "linux" || process.arch !== "x64") {
  throw new Error("Run this on Linux with an amd64 processor.");
}
prepare();
if (!process.argv.includes("--no-build")) build();
stage();
const file = deb();
const hash = createHash("sha256").update(readFileSync(file)).digest("hex");
console.log(`${file}\n${statSync(file).size} bytes, SHA-256 ${hash}`);
