/**
 * Writes the Phosphor icons of the interface from the package that the web app
 * draws with, so both apps show the same shapes. Run from the repository root:
 * `bun apps/desktop/scripts/generate-interface.ts`.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { GithubMarkIcon } from "../../web/src/components/shared/brand-icons";

const OUT = join(import.meta.dirname, "../crates/app/assets/icons");
const webRequire = createRequire(
  join(import.meta.dirname, "../../web/package.json"),
);
const { createElement } = webRequire("react");
const { renderToStaticMarkup } = webRequire("react-dom/server");
const phosphor = webRequire("@phosphor-icons/react");

const REGULAR =
  "ArrowCounterClockwise ArrowLeft ArrowRight ArrowSquareOut ArrowUUpLeft ArrowUUpRight ArrowUpRight ArrowsDownUp ArrowsLeftRight ArrowsOutLineVertical Backpack BookmarkSimple Briefcase Browsers Bug CalendarBlank CaretDown CaretLeft CaretRight CaretUp Certificate ChatCircleText ChatsCircle Check CheckCircle CircleDashed CircleHalf CircleNotch ClipboardText Clock Code Compass Copy CursorClick DotsSixVertical DotsThree DownloadSimple EnvelopeSimple EnvelopeSimpleOpen Eye EyeClosed FileArrowUp FileDashed FilePlus FileText FloppyDisk FloppyDiskBack FolderSimple FunnelSimple GearSix Globe GlobeSimple GraduationCap Handshake IdentificationCard Image Info Kanban Laptop Layout Lightbulb Lightning Link LinkSimpleHorizontal LinkSimpleHorizontalBreak ListBullets ListNumbers MagnifyingGlass MapPin Minus Moon Newspaper Palette PaperPlaneTilt PencilSimple Plus Prohibit Question Scroll Shapes ShareNetwork SidebarSimple SlidersHorizontal Sparkle SquareSplitHorizontal SquaresFour Stack Sun Tag TextAa TextB TextItalic TextT TextUnderline Translate Trash Tray TrayArrowDown TrayArrowUp UploadSimple User UserCircle UserPlus Users Warning WarningCircle X XCircle".split(
    " ",
  );
const BOLD = [
  "Check",
  "DotsThreeVertical",
  "ArrowsLeftRight",
  "PencilSimple",
  "GearSix",
];

const FILL =
  "CheckCircle SealCheck BookmarkSimple PaperPlaneTilt ChatsCircle Handshake XCircle".split(
    " ",
  );

const fileName = (name: string) =>
  name.replace(/(?<!^)([A-Z])/g, "-$1").toLowerCase();

function write(name: string, icon: unknown, props: object) {
  const svg = renderToStaticMarkup(createElement(icon, props)).replaceAll(
    "currentColor",
    "#000000",
  );
  writeFileSync(join(OUT, `${name}.svg`), `${svg}\n`);
}

mkdirSync(OUT, { recursive: true });
for (const name of REGULAR) {
  const icon = phosphor[`${name}Icon`];
  if (!icon) throw new Error(`Phosphor has no ${name}`);
  write(fileName(name), icon, { size: 16 });
}
for (const name of BOLD) {
  write(`${fileName(name)}-bold`, phosphor[`${name}Icon`], {
    size: 16,
    weight: "bold",
  });
}
for (const name of FILL) {
  write(`${fileName(name)}-fill`, phosphor[`${name}Icon`], {
    size: 16,
    weight: "fill",
  });
}
write("github-mark", GithubMarkIcon, { width: 16, height: 16 });
