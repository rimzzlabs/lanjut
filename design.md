# Design — Lanjut

A locked design system for this app. Every page redesign reads this file before
emitting code. Do not regenerate per page; extend or amend this file when the
system needs to grow.

The canonical token source is [`apps/web/src/styles/globals.css`](apps/web/src/styles/globals.css) (shadcn
base-ui variables under `:root` / `.dark`). This file documents the intent behind
those values and the structural rules that CSS cannot encode. Where a value and this
file disagree, fix one to match the other; they must not drift.

## Genre

editorial

## Macrostructure family

- Marketing pages (`/`): **Paper on cobalt**. The page is for job seekers in every
  field, not for developers: its subject is the résumé page itself, white paper on
  the cobalt band. The page has its own world, documented in "Landing world: Paper
  on cobalt" below. Masthead nav (hides on scroll down and returns as a floating pill
  on scroll up): the wordmark on the left, three links in the center, and the
  actions on the right. On mobile a floating bottom bar holds the logo on the left, and the theme toggle, the
  settings menu, and a Menu button on the right. Menu opens a drawer with the desktop
  links in the same order, then GitHub and the "Build your CV" action
  (`landing-mobile-menu.tsx`). The page tells one story in six sections, and each
  idea gets one home. The centered hero sets the headline, the deck, the actions, and
  one line of real numbers from the build, over a fan of five sample pages. Then a
  sample CV per field of work, what "free" covers with the open-source strip and its contributors, Local, the
  FAQ, and the close, then the footer, a dark sheet on the cobalt band. Longer explainers (what an ATS does, résumé or CV, a template per kind of
  job) live in the guides, not on the page. Sections rise into place as they come
  into view (`landing-reveal`, see Motion), and without the script they show at
  rest. No kickers or eyebrows.
- The download page (`/download`): the same frame as the privacy page. The desktop
  app is retired, so it says how to move résumés to the web in three steps, with a
  button to the editor. It is `noindex`, and nothing in the site links to it.
- The privacy page (`/privacy`) and the guides (`/guide`, `/guide/<slug>`): the same
  world, navbar, and footer as `/`, with one prose column under them
  (`landing-prose-page.astro`). A guide opens with a header across the container:
  a link back to all guides, the heading, the lead, and a byline with its date and
  reading time, over a rule. Under it, from `lg`, a 44rem text column, and the
  table of contents in a sticky rail on the right, under the navbar's last button. Below `lg` the contents fold
  into a disclosure above the text. Each second-level heading of the text opens a
  section under a rule, and a quote (a line of the sample résumé) sits on a card.
  The examples guide draws the sample in the five showcase templates. A click opens
  one at full size, every page, in a sheet from the right (a drawer on phones),
  with a link to pick it on the template page. A guide closes with a card that links
  to the editor and the templates, with the sample page peeking in from its right
  edge, then the other guides as rows. The `/guide` index follows a blog
  index: the page title and its description, then one post card per guide, the
  picture on the left and the text on the right (a stack on phones). The picture is
  the sample the guide works from: the page for the examples guide, the parsed text
  for the how-to. A chip on it gives the reading time. The text side holds the
  title, whose link covers the card, the description, the author and date, and a
  "Read the guide" button that only shows the way. The same closing card follows.
  A guide's "More guides" rows are the title and the reading time, in one panel.
- App pages (`/workspace`, `/template`, `/profile`, `/tracker`): **Workbench-minimal**. They load
  client-only, and their first paint is the app's shell as static HTML, around the
  skeleton of the page, so the page reads the same before and after the script runs.
  `/workspace`,
  `/workspace/<id>`, and the cover letters under it are one file with a static shell for
  each of the three, and the head script shows
  the one for the address. A saved collapsed sidebar is the icon rail from the first
  paint.
  The library loads on the block it had on the last visit, the résumé collection or
  the empty state, and the empty state shows its message only after the app reads the
  résumés.
  Moving
  between them keeps the shell. While a page's code loads, the content area shows a
  skeleton of that page: the library, the template tiles beside a blank sheet, the
  profiles, or the editor's blank sheet and side panel. Each skeleton is the loading
  state that the page itself shows next, so the two hand over without a jump. A
  skeleton keeps real whatever needs no data (headings, toolbars, template names), follows the shape the data will take when it is already known,
  and draws a loading résumé page as white paper with faint lines, never a grey
  block. The avatar is a grey circle until the profiles load. Creating a résumé
  opens a wide Sheet in two steps (Template, Content). The look comes first, so
  the person sees the résumé before choosing a sample, a blank start, or an
  import. The résumé takes the default name "Untitled résumé" (or the imported
  file's name), so no text field stands before the editor. From `lg` small
  template pages on a muted desk sit beside a preview of every page of the
  résumé being created, so the person browses and reads the detail at once,
  including an imported file; below `lg` the Template step is a
  carousel of page-wide previews, and a tap on a slide opens every page of that
  template in a drawer. Function
  carries the page; no enrichment, no display serif.
- The app shell: from `md` the sidebar and the page fill the window edge to edge,
  with no outer padding, border, or rounding. The sidebar is on `--sidebar`, and
  a 1px border line, the resize handle, parts it from the page column. It stays a neutral grey and lightens a little on hover, drag, or keyboard focus. The navbar heads the page column
  with a bottom border and holds the sidebar toggle. Its height follows the viewport, from 3rem up to 4rem on a 2560px screen. Below `md` the page fills the
  screen, and the toggle opens the sidebar sheet. The page scrolls
  inside the panel (`PlatformPageScroll`), not the window. After a move inside the
  app, the new page rises 6px and fades in over `--motion-3` (`app-page-enter`, on
  the panel's `data-navigated`); a document load does not play it, and a move from one
  résumé to another does not either. Collapsed on
  desktop, the sidebar folds to a rail of icons with tooltips, the same items as the open
  sidebar. Open, the sidebar is as wide as the
  viewport allows: 13rem on a small laptop up to 18rem on a wide screen. Drag its
  edge to widen it, up to a quarter of the window (30rem at most), or drag it past
  its smallest width to fold it.
- The active sidebar item sits on a raised mark: the
  white in light (8% white in dark) with a faint ring and a small shadow, its icon in
  `primary-ink` (`PlatformSidebarActiveMark`). Every item shares one motion layout
  id, so the mark slides to the next item with a spring.
- The sidebar is one column of labeled groups, the same on every page: the wordmark,
  then Pages (Workspace, Browse Template, and Job tracker), then Other (Guide and Send feedback). Profiles has no sidebar item, because the navbar's profile menu covers it.
  In the editor the Workspace item stays active, because the résumé's address is under
  it, and it leads back to the library, on the icon rail and in the phone sheet too.
  Its `aria-current` is `true` there, not `page`: the tab of the résumé is the page. The
  sidebar lists no résumés. The tabs hold the open ones, and the library holds all.
- The open sidebar has one left line at 16px: the wordmark, the group labels, the icons, and
  the settings tile. Below `lg` the icon of the menu button is on it, and the wordmark follows.
- The sidebar footer holds Settings on every page (`PlatformSidebarSettings`): a
  large `SidebarMenuButton` with a primary gear tile, "Settings", the version under
  it, and a vertical dots icon. It opens a popover to its right (above it in the
  phone sheet), built like the profile menu (`w-80`, no padding, groups parted by a
  `Separator`). The head repeats the block. Then come a Dark theme switch,
  Language, More settings, and Changelog (it opens the public page in a new tab,
  with an arrow up-right icon after its text),
  then Support with the donation links. More settings opens the settings sheet on
  Preferences, which holds every setting: Theme (the three theme cards),
  Language, Animation, and Developer mode.
- Guide starts the tour of the page on screen: the library, the templates, the
  profiles, or the editor. Each tour also starts by itself the first time its page
  opens. A tour only points. The spotlight blocks clicks on its target, and the page
  under the card is inert, sheets included, so no step can open a sheet or a menu.
  Focus moves to the card's primary button on each step. A card always stays in the
  window, 8px from its edge (`useTourCardShift`). The editor tour walks the
  preview, the résumé tabs, the floating bar with the readiness, then the four tabs of the side panel; below `xl` it shows the Edit
  button before the tabs. Below `md`, where the
  sidebar is a sheet, the library tour's two sidebar steps point at the menu
  button in the navbar and leave the sheet closed. The profiles tour walks the
  list, Add new profile, Import profile, the Backup box, and the avatar menu.
  Below `lg`, where a profile's details sit in a drawer, its Backup step points at
  the list and says where Backup is (a step's `narrow` form, beside its `phone`
  form below `md`). Below `sm` the two header buttons split the row, so every
  card stays on screen.
- The navbar holds the sidebar trigger and the breadcrumb on the left; below `md` the
  breadcrumb hides. On the right it holds two 36px controls only: the GitHub link, a ghost
  button in muted text (icon only below `md`), and the profile menu. The profile menu is the active profile's avatar
  (photo or initials) with a small round switch badge (two arrows) at its lower
  right; its name, "Guest" until the person saves a profile, is for screen
  readers. It opens a `Popover` (w-80). The top shows the active profile in full:
  the 40px avatar with a small pen badge (a click edits the profile in the
  profile sheet; a tooltip says "Edit profile" after 100ms, and the badge turns
  cobalt on hover), the person's name with the job title under it, and at the
  row's end a ghost trash button (shown when another profile exists, with a
  "Delete profile" tooltip). Then one row per fact it holds, each with an icon
  (email, place, résumé count). Every row always shows, so each profile's card
  has the same shape: an empty fact, and an empty job title, shows a faint
  placeholder (`text-muted-foreground/60`), such as "No email". An outline
  Export profile button ends the card. It opens `ProfileExportDialog`, which
  says the profile downloads as one backup file and lists each résumé in it by
  title (past five it scrolls), then Download saves it through
  `triggerDownload`. Under it, "Switch to" lists every
  other profile (32px avatar, name, résumé count, 48px rows; past five rows the
  list scrolls), and a click on the row makes that profile active. The avatar is
  a toggle button that selects the profile, as in a mail inbox: a pointer over
  it, or keyboard focus, blurs the avatar to a soft silhouette under a round box, a selected row keeps a checked
  cobalt box and a faint cobalt tint, and every other row keeps its avatar.
  While any profile is selected, a row tap selects too, and the "Switch to"
  heading turns into a bar: clear, "2 selected", and Delete. Both deletes open
  `ProfileDeleteDialog` outside the popover, which closes first. The dialog
  lists every profile it takes (avatar, name, résumé count; past four it
  scrolls), says that their information is lost with no undo, and, when they
  hold résumés, picks the profile those résumés move to (by default the one that
  becomes active). A deleted active profile hands over to the next profile in
  the list, else the one before it (`nextActiveId`). With one profile, the list
  does not show. Add new profile sits last. Every action closes the popover. A profile is a workspace:
  switching it changes the library, the editor's résumé tabs, and the template preview to that
  profile's résumés, and a new résumé joins it.
- A profile has no name field: the person's first and last name name it
  (`profileDisplayName`), and the first name is required. A profile saved
  before keeps its own name until it holds a person's name. When the typed name
  is another profile's (case and spaces ignored, `findSameNamedProfile`), an
  `Alert` under the name says so and offers "Keep this name". A form with a
  button asks in an `AlertDialog` first (Change name, Save anyway), and an
  auto-saved form holds its save until the person keeps the name or changes it.
  Closing the sheet still saves, so nothing typed is lost.
- The profile sheet edits one profile at a time, always the active one. In the
  avatar popover, Edit profile opens it with that profile's form and
  delete box. A delete from the box uses the same dialog and closes the sheet. To edit another profile, the person switches to it first.
  The form has no button: it saves 1.5 seconds after the last change, and once
  more when the sheet closes. Each save shows a toast, "Saving your profile…",
  then "Profile saved on this device". Add new profile opens the sheet with an
  empty form and an Add profile button, and saving it makes the new profile
  active, closes the sheet, and shows the same saved toast. If the person closes the sheet with changes and no
  save, the new profile saves itself (with no first name, it is named "New
  profile") and a toast says it is saved and kept on this device. It is a Sheet from `lg` (44rem wide) and a
  Drawer below `lg`, and each section draws its own heading. The Preferences
  section holds every setting: Theme (three mockups of the app drawn with the real
  tokens of each theme, System split diagonally), Language, Animation, and Developer
  mode. The Settings popover of the
  sidebar repeats Dark theme and Language as shortcuts.
- The cover letters of a résumé live in its editor, and the frame is the same for all of them:
  the tab strip, the desk, the floating bar, and the side panel keep their places and their
  sizes. Only the paper and the content of the panel change. No page lists the letters.
- At the end of the tab strip, one control chooses the document of the open résumé
  (`DocumentMenu`). A 16px high rule at 12% of the foreground sets it apart from the tabs and
  the "+". The rule is not the border token, because the light strip has that color.
  - The button is an icon, the name, and a small caret. The name has the foreground color and
    the size and weight of a tab title. The icon and the caret are muted. It has no border and
    no fill at rest, and the hover of the "+". It sits on the center line of the tabs.
  - A résumé has the document icon of its tab, and a letter has the envelope
    (`DOCUMENT_ICONS`). Nothing else in this control has these two icons.
  - With no letter, the same button has the envelope and "Add cover letter", with no caret.
    The "+" beside the tabs is the only plus of the strip. One click opens a new letter with
    the focus in the first field of the recipient.
  - The control keeps the room of its longest name, up to 13.5rem (8rem below `sm`), at the
    end of the strip. A longer name is cut, and the icon stays. For a finger its target is
    44px tall.
  - The menu lists Resume, then "Cover letters" over the letters with the newest first. After
    a rule: New cover letter, and on a letter also Duplicate for another company, Rename, and
    Delete. Every row has its icon in one column, and the group label starts at the text
    column. The check of the current document is at the end of its row.
  - Each letter that is not on screen shows Rename and Delete at the end of its row
    (`DocumentMenuLetter`), while the pointer is on the row or the arrow keys are at it. They
    are 24px buttons with muted icons and a tooltip. Each has its own hover fill, and Delete
    turns to the destructive color. Their room is always there, so the name does not move,
    and the last one is in line with the check. A press closes the menu and opens the dialog,
    and the document on screen stays. On a row, F2 renames and Delete deletes. A screen with
    no hover does not show them.
  - A letter with no name and no company shows as "Cover letter". When a résumé has more of
    them, they are numbered from the oldest one (`letterNumber`). This name is on the screen
    only, in the menu, the tracker, and the dialogs.
- A letter (`/workspace/<id>/letter/<letterId>`) has the four tabs of the résumé in the same
  order. Content holds its text, and Document its downloads. Layout and Styling are the ones
  of the résumé, and a change there shows in both. Two sliders that a letter does not print
  (between sections, section titles) are disabled, and so is the section order.
  - The floating bar has the width that it has on the résumé. In the place of the readiness
    it says how many pages the letter has. Past one page, that is a button with a short note.
  - The tab of the résumé shows the save state of the letter too.
  - The header of the page cannot be edited here. The Content tab says that it comes from the
    résumé, with a button that opens the résumé.
  - The Document tab downloads the letter, the résumé, or both. Both makes two files of one
    format and lists their names.
  - Letter text is 11pt at a line height of 1.5 in full ink (`letter-text`), in all templates.
    The header block comes from the template. The date is muted, and the subject is semibold.
  - The date opens a `Calendar` in an end-aligned popover, over Today and Remove date. A
    missing date shows as "Add date".
  - The empty lines of the recipient share one row of placeholders. That row, and the
    placeholder of an empty subject, show while the pointer or the focus is at that part, and
    always on a touch screen. With no recipient at all, the row always shows.
  - A new letter starts with a template of three short paragraphs. Each fact that the person
    must fill in stands in square brackets, on a background of 16% of `--primary`
    (`letter-placeholder`), on the page and in the side panel. The mark never prints. A click
    in a placeholder selects all of it, and an arrow key puts a caret in it.
  - A download with placeholders left asks first. The dialog says how many there are, and
    offers "Go back" and "Download anyway".
  - An emptied body shows what each paragraph is for, in neutral-500, in the room that it takes.
- The job tracker (`/tracker`) has no visible page header, as the library has none:
  its `h1` is for screen readers. One toolbar row heads it: search (role or
  company, the `q` param) on the left, then a Stage dropdown (one group, each
  stage with its icon and count) and New application on the right. Applications show as cards in an auto-fit grid
  (`repeat(auto-fit, minmax(min(100%, 26rem), 1fr))`): one card fills the row,
  and more cards wrap into as many columns as fit. Each card reads top to bottom in the order they matter: the company's
  mark (its website's icon on a white tile, or its first letter) and name, quiet,
  with icon shortcuts to the posting and the portal; the role, large in the brand
  face, which is the card's button stretched over the card; the résumé sent; and
  last a four-step track (Saved to Offer, filled in primary; muted red when
  rejected) beside the stage and how long ago it got there.
  Cards move to their next place when the filter changes and fade on add or delete
  (`PlatformResumeMotionItem`). A row opens the application in a right sheet
  (`max-w-xl`). Its header is the company's mark, the role, and the company. Under it, the stage is one
  slim row of five steps on a muted track: the raised mark slides to the chosen
  step (a shared `layoutId`), and one line under it says what the stage means.
  Then three `line` tabs, one concern at a time: Details (role, company, the
  résumé, a cover letter of that résumé with a button that opens it or writes one, and the three links, each opening its page once valid), Match (the job
  description, then a `ProgressRing` score that counts up, Missing terms as
  outline badges, Found terms as secondary badges; the tab label carries the
  score), and Notes. The sheet has no Save button: like the profile page, it
  saves a pause after each change and once more on close (`useFormAutoSave`),
  with the same loading and saved toasts. A new application saves first once it
  has a role and a company; closed without them, a toast says it was not saved.
  Once saved, the footer holds Delete (ghost, destructive text, with an undo
  toast). Reduced motion keeps the fades and drops the movement.
- The Profiles page (`/profile`) lists every profile (avatar, name, job
  title, résumé count, an "Active" badge). From `lg` the list stays in view beside
  the chosen profile's card: who it is, Use this profile or Active, the form, and
  Delete. The card stops at `56rem`, so the fields keep a usable width on a wide
  screen. The chosen row takes a soft primary edge and tint, the card names the
  profile in the brand face, and opening another profile fades its card in
  (`PlatformProfilesFade`, never on the first load). Below `lg` a row opens the
  same card in a drawer. Add new profile sits in
  the page header; while its form shows, a dashed "New profile, not saved yet" row
  is the current row in the list, and the form has Cancel. Delete shows only when
  more than one profile exists, and its confirmation picks where the résumés move.
- Under a profile's header, above its form, a Backup box (muted, no ring) says
  what the file holds and offers Download backup, plus Share where the system can
  share files. It sits high so a person finds it without
  scrolling past the form, and so the tour can point at it with room for its card.
  If a browser refuses the share, the backup downloads instead, with a toast that
  says so. The page header holds Import profile (outline) beside Add new profile.
  Import opens an alert dialog before anything changes: a line on the profile (new
  here, the same details, replaced by the newer file, or kept), three counts (new
  résumés, newer than the copy here, already up to date), and the note that nothing
  is deleted and Lanjut switches to the profile.
- The template page (`/template`) and the library (`/workspace`) have no visible
  page title, no intro text, and no rules. The page title is for screen readers
  only. The template page opens on the gallery, with no search: about 100
  presets in eight sections, one per field of work, each with its field name as
  a heading and one line that names whose résumé the pages show. The grid has
  two columns on a phone, three from `sm`, and four from `xl`. The library opens on the collection's own header
  (see below). Both fill the page panel, so a wide
  screen gets more columns, not wider margins.
- The changelog (`/changelog`) is a public page in the landing frame
  (`landing-prose-page.astro`), outside the app shell. It is static HTML, and only
  the Versions list is an island. It is one release history: the
  title and a subtitle over a hairline rule, then one row per release. On the left
  of a row: the version in mono, which links to its GitHub release, the date, and
  Latest on the newest. On the right: each highlight as a
  title over its description. From `lg` the version column stays in view while its
  release scrolls past. From `xl` a Versions list stays in view on the right, marks
  the release being read, and scrolls on its own, keeping that release in view. Below `md` the version sits over the
  highlights. The same history is Markdown at `/changelog.md`, and the
  changelog page answers with it when a request accepts `text/markdown`.
- A résumé item is one link: its title stretches over the whole item
  (`CARD_LINK`), so there is no button inside it to compete. Its actions sit in a
  "…" menu (Rename, Duplicate, Download, Delete) that lifts above the link.
- The library is one collection: every résumé of the active profile, sorted by
  last edit (the default, so the one edited last is on top) or by name. Every
  control that acts on it sits in one row over it: search on the left (up to
  `max-w-sm`), and on the right the View menu (an outline button with a sliders
  icon; its label hides below `sm`) beside "New resume", the one primary action.
  All three share the button's 36px height and `rounded-md` radius. The View menu
  holds two submenus, "Sort by" and "Layout", with no current choice beside them: the
  submenu marks it (Last edited or Name (A–Z), and Grid or List). The collection's name
  and count ("All resumes (3)") are a visually hidden heading. With no résumé, the
  row stays out and the empty state leads. The résumé edited last carries a "Last edited" label
  (a primary dot and text, after the title) under any sort. Neither view draws a
  card, a tray, or a rule: the page itself is the object (`PlatformResumePaper`,
  white, 3px paper corners, a hairline edge, a soft shadow; in dark mode at 90%
  brightness, full on hover). The grid sets its columns on its own width (a container query), not the
  window: 2, then 3 from 42rem, 4 from 56rem (a laptop with the sidebar open), and
  5 from 88rem. A grid item is the full first page, then the title, the template and edit time, and the readiness
  as a 16px ring with "60% ready". On hover the page lifts and its shadow deepens.
  A list row is a 44px page, the title, the template and edit time, the readiness
  from `md`, and the menu; a hover fills the row. Focus outlines the whole item. A new sort or search moves each card or row to its next place, and the
  ones a search drops fade out (`PlatformResumeMotionItem`, motion layout); reduced
  motion keeps the fade and drops the movement. Last, a thank-you band (a card
  with no ring) that keeps to the bottom of the page when the content is short, shows the
  contributors' avatars (from GitHub, refreshed daily at 00:00 UTC) beside an
  invitation and a "Contribute on GitHub" link; without the list, the invitation
  stands alone. A search shows only the matches. An empty library shows one centered
  block: two blank résumé pages, fanned (`PlatformEmptyPaper`, the still form of
  `PlatformPaperSkeleton`), a title in the brand face, the description, then two
  actions. "Start from an example" (primary) opens the create Sheet with the sample
  chosen, on the Template step, so the first résumé is the sample filled with the
  active profile, not a blank page, and "Browse templates" (outline) goes to the templates. On a
  device with nothing saved, a quiet line under them offers "Restore from backup",
  and a backup file dropped anywhere on the block restores it (a dashed outline
  shows while a file is over it).
- From `lg`, once a preset is open, the template page is the presets of its
  field beside a preview, the same tiles as the create Sheet's Template step
  (`platform-template-tile/`). Above the tiles, one row holds an outline Back
  button and a select of the fields. The button shows "Back", and screen readers
  hear "Back to all templates". The select opens another field on its first
  preset. The tiles are a radio group in two columns: each is the template's first page
  with a soft shadow and no card, with the name under it (the description is for
  screen readers only). The
  choice gets a thin primary outline 4px out and a check by the name. The column
  takes a third of the page, from 17rem to 28rem. The page fills its track, as
  the editor does: the tiles and the preview scroll on their own, side by side,
  over the bar, so nothing depends on the navbar's height. The preview stands on the page
  with no card and no visible title (the tile and the Use button name it): the chosen
  template at full size, every page, on the sample or on one saved résumé. All
  the controls sit in one bar at the bottom of the page, as in the create
  Sheet: "Preview with" on the left, the actions on the right, one main button
  and at most one outline button beside it. The pages sit
  straight on the page, with no padding and no backdrop, and keep the editor
  desk's edge and shadow (`data-paper-desk`). They fade and rise 6px
  when another template is picked (`PlatformTemplatePreviewFade`). Paper backdrops
  are plain muted surfaces, never a dot grid. Below `lg` the page keeps the
  gallery, and a tile opens the same preview in a bottom drawer that rises to near the top of the screen.
  The drawer has the name and the close button at the top, the pages in the
  middle, and the same bottom bar, stacked on a phone with the main action on
  top. With the sample,
  the action is Use, which opens the create Sheet on the Content step, with that
  template chosen. With a saved résumé, Use steps back to an outline button and
  the main action is Apply to that résumé: it opens the résumé and changes its template as one edit, so
  Undo in the editor brings the old template back.
- Corners in the app follow the Vega radii, and a nested corner is always
  concentric: its radius is the outer radius less the gap between the two edges.
  Cards are `rounded-xl` (22.4px). A tray 6px in (`p-1.5`) takes `rounded-lg`
  (16px). A thumbnail or icon box 12px to 13px in (`p-3`, plus a 1px border) takes
  `rounded-sm` (9.6px). Controls are `rounded-md`. Résumé paper that floats in a
  tray, away from its edges, keeps a small radius (`rounded-xs` to `rounded`),
  because it stands for a sheet of paper. A picture card whose width changes a
  lot (the theme picker) sets its radii in container units of its own width, so a
  narrow card is less round than a wide one and the nested corners stay concentric.
- The editor is `/workspace/<id>`, served by the same page as the
  library. It shows the **Workbench-minimal** editor surface inside the platform
  shell. When the résumé does not exist, the not-found message sits under
  the tabs, with no side panel, edit sheet, or undo keys. From `xl`, the side panel
  holds a width in rem, so a wide screen gives its extra room to the page preview.
  It opens at 29% of the window, from 22rem to 28rem, and drags from 22rem to 40rem.
  It keeps its width when the window resizes. The tabs are Content, Layout,
  Styling, and Document. They share the panel's width equally, each with its label in the
  middle, and only a label longer than its share takes more.
  A wide row in a tab never makes the panel wider.
- The résumé tabs (`ResumeTabStrip`) are a 40px strip above the document, with 36px tabs at its bottom. In the forms
  from `xl` it is as wide as the preview, and the side panel stands beside it at full
  height. In the code mode it spans the editor. The strip is the darker surface
  (`border` in light, `background` in dark). The tab on screen has the exact color of
  the surface under it (`muted` for the desk, `card` for the code toolbar) and joins it
  with no line: round top corners, and a small concave curve at each bottom corner
  (`.resume-tab-joined`). A band of the desk's color stays under the strip, so the paper
  never scrolls up against the tab. Under the scrim of a frozen résumé the tab takes
  the scrim's mix. The other tabs have no box: muted text, with a soft fill on hover.
- A tab is a document icon and the title in one color (the joined shape alone marks the
  tab on screen, so the icon takes no accent), as wide as the title up to 14rem (10rem below
  `sm`), then the title truncates. It is a link in a labeled `nav`, with `aria-current`
  on the one on screen, because each résumé has an address. Its close button sits
  beside the link, never inside it. It shows on the active tab. On another tab it shows
  on hover and on keyboard focus, in space that is always kept, and a touch screen
  shows none until the tab is active. A middle click closes a tab. The row scrolls
  sideways with no scroll bar (a plain mouse wheel moves it too), and the active tab
  scrolls into view, at once under reduced motion. The "+" follows the last tab: a plain
  muted icon in a 28px rounded square, on the center line of the titles, 9px after the side of the
  tab in every state. The square has no fill at rest, one soft shade on hover, on keyboard focus,
  and while its menu is open (6% of the text color, as on an inactive tab). It stays visible. The active tab always shows whole, with both curves
  (`useTabRowScroll`): after a move, and after each change of a width (the strip, a title, a
  new or closed tab). A scroll by hand stays where the person leaves it. Where the row goes
  on, it fades out over 16px (`.resume-tab-row`), and at the end it stops 9px before the "+". On
  a strip with less room than a tab, the tab gets narrower. The Form/Code switch, the icons, the titles, the close buttons, and the "+"
  share one center line. After a close the focus goes to the neighbor, right first, then
  left, and to the page after the last tab. The static shell and the loading state
  show one blank tab, after the Form/Code switch when Developer mode is on.
- A drag moves a tab along the row (`ResumeTabSortable`). It starts after 5px sideways, with the
  mouse only, because a finger scrolls the row and a long press opens the menu. The tab stays in the
  row, clear of the fades and the "+", and the others move aside once its front edge passes their
  middle. It keeps its look and lies on top: the tab on screen with both curves, another tab with its
  hover fill, opaque. No shadow, no tilt. It follows the pointer with no delay, and after the drop or
  Escape it glides to its place on top of the others (`useTabGlide`). All tabs move over
  `--motion-2` with `--ease-snappy`, by transform only, from where they are at that moment. At an end of the row, the row scrolls. A drag opens no
  résumé, and Escape puts the tab back. Without a mouse, "Move left" and "Move right" in the tab menu, or
  Alt+Shift+Left and Right on a tab, move it one place with the same glide. The focus stays on it, and a screen reader
  hears the new position. Under reduced motion the tabs change places at once.
- The "+" opens a popover under it (`ResumeTabAdd`), with the quiet look of the tab menu: one
  surface, one inset, the same groups and separators (`DropdownMenuGroup`: 4px on each side of a group), and no accent but the focus ring. It
  holds "New résumé", which opens the create sheet, then the saved résumés of the active profile that
  have no tab, the last edited first: a document icon, the title, and
  "Last edited 28m ago" under it in small muted text, 44px for the two lines. A click opens one in
  a new tab at the end. With more than seven to choose from, a search field comes first. A search
  finds open résumés too, with "Open" in the second line, and a click goes to their tab. One muted line says when
  nothing matches. When every résumé is open, or none is saved, there is no popover: a click
  opens the create sheet, and the name of the "+" says "New résumé". The popover is 14rem wide. The list shows five rows and a half, then it scrolls. The arrow keys
  move through the field and the rows. After a pick the focus goes to the tab of the résumé, and
  Escape gives it back to the "+". The "+" works while the résumé is frozen or missing.
- A switch between résumés changes the document and nothing around it. The navbar, the strip, the
  floating bar, and the side panel keep their place, and the panel keeps its width, its tab,
  and its scroll position. The old résumé stays on screen, inert, until the new one is read, and
  the new one takes its place in one frame, with no slide and no fade. It starts at its
  top. Skeletons show only after 300ms. The first résumé of a visit still rises onto the desk.
- A double click on a tab, or F2 on a focused one, turns its title into a text field with
  all of it selected (`ResumeTabRename`). The tab is the field: the text keeps its place,
  font, and color, with no box and no ring. A 1px `muted-foreground` line under it marks
  the edit, and turns `destructive` for a name that breaks a rule. The old title under the
  field keeps the tab's width. Enter or a click outside saves, and Escape
  cancels. An empty or unchanged name brings the old title back. A name that breaks a
  rule says why in a toast, and Enter leaves the field open. A right click, a long press,
  or the menu key opens a `ContextMenu`: Rename and Duplicate, a rule, Close, a rule,
  Delete. It does not open the résumé. A copy opens in a tab beside its original.
  Delete uses the library's dialog and Undo toast, and the next tab takes over.
- Unsaved work opens an `AlertDialog` (`EditorLeaveDialog`): when its tab closes, or
  when the person goes to another document or page and the save failed. A reload or a
  close of the window then gets the browser's own warning. The first button keeps
  the work and has the focus, then a destructive one drops the edits, then the
  primary one saves and goes on. The save button stays out where a save cannot work.
  One line says why the work is not saved, and a failed save says so in the dialog.
- With Developer mode on, the editor has a code mode. A Form/Code `SegmentedControl`
  is the first item of the tab strip, before the tabs, in both modes. Nothing comes
  before it, so it does not move. The code toolbar lies under the strip, on `card`, and
  spans the editor. It holds the view switch, three icon
  segments with a tooltip each (code, split, preview), and at its right edge the
  format `Select` (Markdown, YAML, JSON). In a split the code is the main panel on
  the left and the page is on the right, each from 30% of the width. Below `xl` a
  split has no room, so the views are code and preview. The code is a
  `CodeTextarea` that fills its panel, with no border and no ring: the caret shows
  focus, and the line under the code shows an error. The code, the toolbar, and
  that line share one left edge. Tab and Shift+Tab change the indent, and Escape,
  then Tab, leaves the code: from `lg` the right end of the line says so in `Kbd`
  keys. One
  line of fixed height under it says "Applied", or "Not applied" with the first
  error, or a note when a part of the text does not reach the page (a block with
  no field, or another title on a standard section), so the code does not move as the person types. The page follows a valid
  text at once and keeps the last valid version while the text has an error. A
  format change or the switch back to Form asks first when it drops a text with an
  error. Layout, Styling, and Document stay in Form.
- The Styling and Document tabs group their controls by intent. Each group is an
  `EditorPanelSection`: an icon in a muted square, a title, one line on what the
  group is for, an optional action beside the title, then the controls.
  - Styling: General (résumé language, contact icons) first, then Typography
    (font, name, heading, and body size), Spacing (a Density choice of Compact,
    Balanced, or Airy, then between sections, lines, and letters), Contact labels
    (a short text in place of each filled email or link address), and Colors
    (name, section headings, lines, and links) last. Density sets the
    space between sections and the line height, as an offset from the
    template's own line height. Letter spacing is not density, so it stays. No
    segment shows as chosen once a slider moves off every preset. Typography, Spacing, Colors, and Contact labels each have their own reset, turned off while
    the group has its defaults. A color row offers the template's color, eight
    swatches, and a hex field with the contrast ratio and WCAG level beside the
    label. A color below AA on white (4.5:1 for text, 3:1 for lines) stays in the
    field with an error and never reaches the résumé. While a label is set, an
    `Alert` says that most applicant tracking systems read only the visible text. Language is content, so no reset touches it.
    In the language row, the label keeps the width of its longest word. The seven
    buttons get narrower together, from 36px to 24px each, and in a narrower sheet
    they go under the label. The Density buttons go under theirs in the same way.
    Each slider row shows its value beside its label: a percent for sizes, a
    signed px offset or "Default" for spacing, and the line height to two
    decimals.
  - Document: Download (PDF, DOCX, or TXT, with a line on when to use the chosen
    format and a "Download PDF" button), Backup (a JSON or YAML switch, then Copy
    and Download), and Import (the file drop area, an "or" rule, the paste
    button, and the import disclaimer). The library's download dialog shows the
    same format hints for all five formats.
- The editor's preview sets each page on a desk (`data-paper-desk`): a hairline
  edge and a soft lift replace the page border, in light and dark. The border
  stays transparent, so the page keeps its measured width. While the résumé
  loads, the preview shows `PlatformPaperSkeleton` in the same sheet.
- From `xl`, every text of the person on the preview is editable in place. The
  headings of the core sections are not: they stay plain headings.
  - Texts (names, titles, companies, locations, descriptions) show the text cursor,
    and a click puts the caret at that place. The text cursor covers the whole page,
    and a click beside the texts goes to the nearest one. A text in use shows the caret only: no
    border, no ring, no background, and no change of its line breaks or height.
  - The caret is drawn: 2.5px wide at every page scale, 1.2 times the letter size, in
    `--primary`. It blinks, and stays solid with reduced motion.
  - Dates and levels print as before. Under the pointer or the keyboard focus they
    take a quiet fill and a small chevron, outside the line, so no text moves. The
    chevron of a start date stands before it and leaves the dash free. Their lists are
    end-aligned and hold the paper still.
  - Contacts show the hand and the quiet fill, and open a popover with the fields of the
    side panel. A company, project, or certificate name shows a small link button
    under it while it is open.
  - Placeholders (`neutral-500`) stand in for an empty name, job title, or title. "Add
    date" and "Add level" show while the person is at the entry.
  - Selecting rich text opens the bubble menu of the side panel, on `body`, so the
    scale and the clip of the page do not reach it.
  - Each block is one Tab stop, and the arrow keys move inside it. Enter opens a text,
    and Escape closes it and keeps the focus on it. The focus ring shows for keyboard
    users only.
  - Each text is a named text box, such as "Company, Senior Software Engineer", and
    each value is a button that names its value, such as "Proficiency, English:
    Native". A text that the page does not print is edited in the panel.
- The Content tab lists the sections as accordion rows (`SECTION_ROW`): an icon,
  the title, the readiness mark, the eye toggle, and one caret that turns 180°
  as the row opens. A row does not underline on hover. The open section's icon
  takes `primary-ink`. A section hidden from the résumé greys its title. A
  dragged row lifts on a shadow and a hairline ring and folds to its header.
  The section icons and the Custom Section button share one 1rem inset. A row
  drags by its whole header, open or closed. The form, the eye toggle, and the
  section menu never start a drag. The grip takes the exact place of the section
  icon on hover of the header, on keyboard focus of the grip, and in a drag, with
  a short fade, or at once under reduced motion. The mouse drags after 8px. A
  finger drags after a hold of 250ms, so a swipe scrolls and a tap opens, and at
  rest a touch screen shows the section icon. The grip is a button of its own for
  the keyboard and screen readers, and the pointer goes through it to the header.
  Personal Information and Summary are pinned: they do not drag and show no grip.
  The header of a row that drags shows the grab cursor. The caret, the eye toggle,
  the section menu, and the header of a pinned row show the pointer. From the
  press to the release or Escape, the whole page shows the grabbing cursor,
  whatever is under the pointer.
- The Content tab's forms follow the panel's width, not the window's. When a
  form is 28rem wide or more (the panel at about 30rem), paired fields sit side
  by side: company and location, context and website, and issuer and
  certificate URL. A title with its remove button, dates, and rich text stay
  full width.
- Personal information, in the editor and in the profile form, runs in this
  order: the photo, the name, the job title, the email at full width, then
  Links, then the place (one "City / State" field beside Country; the form
  saves the whole value as the city and clears the province, so the printed
  place reads the same), and the phone last with an "Optional" hint. Phone is not
  a readiness check. Links (`HeaderLinksField`) is a list of up to five rows:
  a platform `Select` (the trigger shows the platform's icon alone; the list,
  15rem wide and below the trigger, shows icon and name, grouped by priority
  as General (LinkedIn, Website), Software and data, Design and creative,
  Writing and media, Research and academia, and Other (Other link) last), the address, and a ghost remove button. A platform with a fixed
  profile address shows its start as a prefix (`linkPrefix`, such as
  `github.com/` or `linkedin.com/in/`), so the person types only their handle,
  and the stored address is the whole one. Website, Substack, and Other link
  have no prefix and take the whole address in a `UrlInput`. A pasted full
  address keeps only its handle, a pasted address of another site switches the
  platform or stays whole, and an address saved before its platform had a
  prefix shows whole. A platform switch (`switchLinkPlatform`) carries the
  handle between two prefixed platforms and the address between Website and
  Other link. It clears a value that means nothing on the new platform, such as
  a handle as a website, and the row brings back what it held on a platform when
  the person switches back. The platform select has the ground of the "Add link"
  button (`SELECT_ON_GREY`), because its light edge is weak on the grey of an open
  section. The level selects of the skills and the languages have it too. A Website or Other link that holds a bare word shows
  "Enter a full address" after the field loses focus. An outline
  "Add link" button adds a row with LinkedIn, then Website, then Other link, and
  at five links it reads "5 links added" and is disabled. A row on Website or
  Other link takes the platform of an address pasted into it, such as GitHub for
  a `github.com` address. The résumé shows each link with its platform's icon
  (`LINK_PLATFORM_ICONS`: the logo where Phosphor has one, else a glyph) when
  contact icons are on.
- The paste dialog (`EditorDocumentPaste`) shows the pasted JSON or YAML in color
  in a `CodeTextarea` and checks it as the person types. It shows "Ready to
  import", the parser's syntax error, or the first three fields that do not match.
  On a blank résumé it offers Import. Otherwise it offers Replace this resume and
  Create a new resume, as a file import does.
- A floating bar over the preview, at its bottom center, holds the readiness: a label
  ("60% ready", then "Ready to send"; "60%" alone where the preview is narrow) beside a short
  `Progress` bar, then undo, redo, a rule, and the Section order menu (Experience first,
  Skills first). It is a raised pill on `card` (`EditorFloatingBar`), 40px high like the
  Edit button, with the hairline ring of the popovers. Its popovers open upward. The undo and redo tooltips show their keys in `Kbd` (⌘Z and ⇧⌘Z on Apple
  systems, Ctrl+Z and Ctrl+Shift+Z elsewhere, from `shortcutKeys`). The
  menu marks the order the sections follow, and none after a manual drag. They
  live only there. The bar stays in place while the pages scroll, and 6rem of desk under
  the last page keep it clear of the résumé. It follows the width of the preview, not of the window: the meter and the long
  label go below 36rem. Below `xl` the Edit button shares its row, and the bar moves
  left where the two would meet. Dialogs, sheets, and the scrim of a frozen résumé lie
  over it. The four tabs of the side panel (Content, Layout, Styling, Document) use the `slide`
  tab list: a 40px bar from edge to edge, directly under the navbar, with a hairline
  whose lower edge meets the lower edge of the résumé tabs. The tabs share the width, and a long
  label takes more than its share before it is cut. The active tab has the normal text
  color and a 2px `foreground` line (`TabsIndicator`) that slides to the next tab, and
  reduced motion moves it at once. These tabs change the tools, so they never take the
  joined look of the résumé tabs. In the edit sheet, the bar starts 8px under the close
  button. The bar is always the first row of the panel. An
  import notice shows under it on every tab, and only the content below makes room.
  The label opens a popover with ten checks. Each check opens its section on the
  Content tab and focuses its field. Below `xl`, it opens the edit sheet first. Personal
  Information, Summary, Experience, Education, and Skills carry a mark beside
  their title: a filled check when their checks pass, a dashed circle when not.
- Feedback is one guided flow in three steps (Kind, Details, Send), on two
  surfaces: in the app, a sheet from `lg` and a drawer below it, opened from
  "Send feedback" in the sidebar; and the `/feedback` page (**Workbench-minimal**,
  single column, capped at `max-w-2xl`), which a link can open with `kind` and
  `area` as search params.
  - Kind: three radio cards, each with an icon and an example: something is
    broken, an idea, a wrong word or translation. Under them, "Do you have a
    GitHub account?" decides the delivery. "No, send it for me": Lanjut posts it
    through the Worker. "Yes, I'll post it myself": the flow opens the issue
    prefilled on GitHub, where GitHub tells them about replies. With direct
    sending off, the question hides and every report takes the GitHub path.
  - Details: required fields carry the red asterisk from the start, and an error
    clears as soon as the field is fixed. Long answers use the minimal rich-text
    editor (lists, bold, italic, underline, links). In the issue, a link shows
    as its label and its address, and a mention or an address is in code type.
    A bug asks for a short title, the area, what was done, what was
    expected, what happened instead, and how often. An idea asks for the
    situation first, then what would help, how it is handled today, and how much
    it matters, under a scope note. A wording fix asks for the language, the text
    as it is, and the better wording. Under a title, similar GitHub issues appear
    as the reporter types, so they can add to one instead of filing it twice.
  - Send: the report as it goes to GitHub and the technical details listed in
    full behind a switch that leaves them out. When Lanjut posts it, an optional
    public name and the bot check join them, and the primary action is Send; on
    the GitHub path it is Open on GitHub, with no name and no bot check.
  - After sending, a confirmation links to the issue, where the reporter can add a
    screenshot.
- Content pages: none currently.

## Theme — "cobalt"

Neutral greys with no tint, in both modes, and one cobalt accent. Mapped onto the
existing shadcn variable names so every primitive inherits it. Every text color
passes WCAG AA (4.5:1) on every surface in both modes.

Light:

- `--background` oklch(0.975 0 0), `--card` / `--popover` oklch(1 0 0), so a white card stands off the page
- `--foreground` oklch(0.2 0 0), `--muted-foreground` oklch(0.48 0 0), 5.4:1 or more on every grey surface
- `--muted` oklch(0.95 0 0), `--accent` / `--secondary` oklch(0.935 0 0): grey washes that read on the page and on a card
- `--border` oklch(0.89 0 0): hairlines, and the edge of a control that you press (a button, a select, a joined toggle), because its text or icon already shows it
- `--input` oklch(0.64 0 0): the edge of a control that you type in or check (a text field, a checkbox, a radio, a switch). Empty or off, it has no other mark, so its edge keeps 3:1 on the page (WCAG 1.4.11). In dark mode both kinds take `--input` (`border-border dark:border-input`)
- `--primary` oklch(0.52 0.2 262): cobalt (#1f5ed9), white text on it at 5.7:1. The default button's 8% lighter top keeps white text at 4.8:1. The logo and favicon keep the brand cobalt #2867e4, which is artwork, not a fill under text
- `--primary-ink` — the same cobalt, for blue text

Dark:

- `--background` oklch(0.17 0 0) — plain near-black, never navy
- `--card` / `--popover` oklch(0.205 0 0), `--muted` / `--accent` oklch(0.269 0 0)
- `--foreground` oklch(0.97 0 0), `--muted-foreground` oklch(0.71 0 0)
- `--primary` oklch(0.52 0.195 262) — a slightly deeper cobalt, still with white text
  (5.7:1), as Kumo darkens its brand in dark mode
- `--primary-ink` oklch(0.72 0.14 258) — a lighter blue for text (7.7:1 on the page)

Two blues, because white text on a fill and blue text on a near-black page cannot
share one shade at AA. Fills (`bg-primary`, with `text-primary-foreground`) use
`--primary`. Blue text (`text-primary-ink`: links, the highlighted headline word, the
active menu item) uses `--primary-ink`. Never write `text-primary`.

Accent footprint stays under ~5% per viewport: one wordmark link, CTA fills, active
state, focus ring, a single highlighted headline word. Never carpet a section in it.

### Depth

Only the default `Button` carries depth, and it stays faint. No border and no ring:
an outline of any kind reads as a stock browser button. The fill is a vertical
gradient from `--primary-top` (the primary with 15% white) to `--primary`, with a
1px inner top line of `--primary-shine` (20% white) and a small `--button-drop`
shadow. Hover moves the gradient top to the shine, faded through the registered
`--tw-gradient-from`. Outline and secondary keep the plain `shadow-xs`, and ghost,
link, and destructive stay flat. The `--primary-*` mixes are declared on `:root`,
`.light`, and `.dark`, so a `.light` preview inside a dark page mixes its own
primary.

### Dialogs

`Dialog` and `AlertDialog` share one look, taken from coss UI (`dialog.tsx` and
`alert-dialog.tsx` in `packages/ui`).

- The overlay is 32% black with a small blur, and fades over 200ms.
- The popup sits a little above the center of the window: a quarter of the free height
  is above it. It has `rounded-xl`, a 1px border, and a faint shadow. A dialog is
  `max-w-md` and an alert dialog is `max-w-lg`, unless the caller sets a width.
- The header has 24px of padding. The title is `text-xl` bold. The footer is a bar with
  a top border on `muted` at 72%, and it holds the buttons.
- Content between the two goes in `DialogPanel` or `AlertDialogPanel`, which sets the
  padding. The popup is never taller than the window: the panel scrolls, and the header
  and the footer stay in view. With no panel, the header scrolls. A form around the
  panel and the footer takes `className="contents"`, or the panel cannot scroll.
- It opens and closes over 200ms with a fade and a 2% scale. A dialog that opens another
  one shrinks by 10% and fades out behind it. Reduced motion keeps the fade only.
- Below `sm` it is a full-width panel at the bottom edge, with square corners, a top
  border only, and a 16px slide. `ResponsiveDialog` never shows this panel, because it
  is a drawer below `md`.
- The command palette opts out of the bottom panel, and its top edge stays at a third of
  the window.

### Logo

The mark is a slanted L that holds a sheet of paper with one clipped corner. The gap
between the two is the winding lane of the earlier road mark. The corners are
smoothed after the slant, so each one is a true curve. `favicon.svg` is the cobalt
tile with the white mark (the small-size cut, with crisper page corners), and every
place that shows the logo uses it beside "Lanjut" set in Plus Jakarta Sans bold.

## Typography

- Display: **Fraunces** (variable roman serif), weight ~600, style normal, via the
  `font-display` utility. The 404 page uses it. The landing page does not; its faces
  are in "Landing world: Paper on cobalt". Never italic on headings.
- Brand wordmark: **Plus Jakarta Sans** bold, scoped via the `font-brand` utility.
- Body / app UI: **Inter** (`--font-sans`).
- Mono: **Geist Mono** (`--font-mono`) for measured values, captions, and the parser
  specimen. Never for labels above headings.
- The résumé document keeps its own independent font system; do not couple it to these.

## Spacing

4-point Tailwind scale. Use named utilities, never raw pixel values. Marketing content
column is `w-11/12 max-w-5xl` centered.

## Motion

- Easing `[0.16, 1, 0.3, 1]` (ease-out) on entrances.
- The landing entrance is CSS, so the static sections ship no JavaScript.
  `.landing-rise` plays once on load on the hero headline, deck, actions, and facts,
  staggered 90ms with `--rise`. It rises 16px and does not fade, because a fade from opacity 0
  holds back the largest contentful paint until it ends. Reduced motion turns it off.
  It lives in `apps/web/src/styles/globals.css`.
- The landing page has two authored motions, both described under "Landing world:
  Paper on cobalt": the hero fan, which rises on load and opens on scroll, and the
  field rows, which drift and speed up with the scroll.
- The blocks below the hero play on a clock when they come into view, not on the
  scroll, so a block is at rest before the visitor reads it. `landing-motion.astro`
  marks each `.landing-reveal` and `.landing-scene` below the fold
  `data-reveal="wait"`, then `"in"` when it crosses a line 12% above the window's
  bottom edge. A block that shows at load is never marked, so nothing on screen
  blinks. Without the script, every block shows at rest, and every word stays in
  the HTML. The keyframes are CSS in `globals.css`.
- A `.landing-reveal` block fades up 24px over `--motion-4`. `--stagger` delays
  siblings by 90ms: the section headings, the "free" tiles and the smaller features
  under them, the open-source strip, the Local facts, the ATS panel, the Markdown
  pane, and the FAQ list.
- The pictures inside a revealed block play after it: `--cue` orders their parts
  80ms apart (`landing-cue-rise`, `-slide`, `-pop`, `-fill`, `-page`, `-stage`). The
  download tile's page swings in and its three files slide in. The import tile
  sorts its sections in one by one. The readiness bar fills, then its check pops in.
  The tracker's stage lights up, then the keywords pop in. The profiles slide in.
- In the Local band the CV form slides up over the account form, which tilts back,
  when the picture comes into view (`.landing-scene`).
  A scene stays visible while it waits, so its parts hide until it plays.
- The close is the one motion on a view timeline: it opens from an inset card to the
  window's edges as it scrolls in, and stays open once it has opened. Both ends of
  that clip are an `inset()`, because a browser cannot blend `inset()` into `none`
  and would jump halfway. A browser without view timelines shows it open.
- Reduced motion turns all of them off, and a block that waits shows at once.
- Inside React islands and the app, `motion/react` carries the motion.
- The animation setting (System, On, Off) lives in the navbar settings menu on the
  landing page (`SiteSettingsMenu`, where Language is a submenu whose row names the
  current language) and under More settings in the app. The head
  script and `useMotionStore` write it to `data-motion` on `<html>`. System follows
  `prefers-reduced-motion`.
- Reduced motion collapses spatial motion to opacity only. CSS reads `data-motion`
  (the `motion-safe` and `motion-reduce` variants follow it), and `motion/react`
  reads `useReducedMotionPreference`.

## Microinteractions stance

- Silent success over celebratory toasts. A toast is for something the person must
  act on: Undo after a delete, closing another tab so a database upgrade can run,
  or refreshing a tab that a newer build took over.
- The editor saves by itself, so a save that lands gets no text and no toast. The tab of the
  open résumé carries the state in its icon (`ResumeTabIcon`): the document icon at rest, a
  spinner from an edit until its write lands, then a check for 2 seconds. A write that does
  not land gives a destructive warning. Only then does the navbar show a destructive
  "Not saved" button on every page, before the GitHub link, whose popover names the recovery.
- Focus is a first-class state: visible ring, shown instantly, never animated.
- Hover tooltips delay ~800ms; focus tooltips 0ms.

## CTA voice

- Primary CTA: the default `Button` with its depth (see Theme, Depth), trailing `ArrowRightIcon`.
- The primary hover lights the gradient top. The secondary variant mixes its fill 5% toward
  `--foreground` (`color-mix` in oklch). Do not fade a fill with an alpha such as
  `bg-primary/80`: it lowers the contrast of the white text on it.
- Secondary CTA: `Button variant="outline"`, leading `MagnifyingGlassIcon`.
- Copy is verb-led and drawn from `packages/i18n/messages/*.json` (i18n); never hard-code English.

## Spelling: résumé

- The English text of the app writes résumé, résumés, Résumé, and Résumés, with the accents.
  This covers the workspace, the editor, the letters, the tracker, the profiles, the tour, the
  feedback, and the downloads.
- The text that search engines read keeps "resume": the meta titles and descriptions, the
  landing page, and the guides. People search without accents.
- Released changelog entries, message keys, select values, and code keep "resume".
- Each other language keeps its own word (CV, Lebenslauf, currículo, 简历).
- A search ignores accents and case (`searchable`), so "resume" also finds "Résumé".

## Per-page allowances

- Marketing pages MAY use the Paper on cobalt world: its own faces, the cobalt
  bands, the dark `--ink` band, and live résumé renders on white paper. No
  dotted-glow cards, no gradient clip-text, no pulsing badges.
- App pages MUST NOT use the display serif or enrichment. Restraint carries them.

## What pages MUST share

- The wordmark (the L-and-sheet mark + "Lanjut" set in Plus Jakarta Sans bold, everywhere via `font-brand`).
- The palette: the neutral greys and the cobalt accent at ≤5% placement.
  The landing world takes them from the app.
- The Inter body / Geist Mono pairing, on every page except the landing page.
- The CTA voice (button shape, radius `--radius` 1rem with `rounded-md` controls, icon placement).
- Hairline rules (`border-foreground/15`) as the divider language, not card borders.

## What pages MAY differ on

- Section composition within the page-type family.
- Hero archetype on marketing.

## Landing world: Paper on cobalt

The landing page (`/`, `apps/web/src/pages/[...lang]/index.astro`) wraps its content in
`<body data-world="readers">` (the `world` prop of `RootLayout`; the attribute keeps
its first name). That attribute adds the landing faces on that page only. The colors
are the app's. The page has one subject: the résumé page, shown as real white paper,
for every kind of job.

### Palette

The landing pages use the app's palette (`:root` and `.dark` above), so the site
and the app share one neutral background and one cobalt accent. `[data-world="readers"]` in
`apps/web/src/styles/globals.css` adds `--ink` and `--ink-line` for the Local band,
and the machine tokens (`--machine`, `--machine-muted`, `--scanner`) that the guides'
sample gallery uses.

- `--ink` oklch(0.17 0 0) light, oklch(0.225 0.018 262) dark: the Local band. It stays
  dark in both themes. In dark mode it steps up from the page, with a trace of the
  brand blue, so it still reads as a band.
- `--band-top` to `--band`: the cobalt gradient of the hero and the close.

### Faces

- **Plus Jakarta Sans** (`--font-brand`, weights 600 to 800, preloaded on the landing
  world by `RootLayout`) sets every `h1`, `h2`, and `h3` inside `[data-world="readers"]`,
  so the wordmark and the headlines share one voice. Body copy is Inter. Headings use
  `font-extrabold` with negative tracking: the hero at
  `text-[clamp(2.75rem,7vw,5.75rem)]`, the close at `8vw`, leading 0.95, tracking
  -0.04em. Section headings at `clamp(2.375rem,5.2vw,4.25rem)`.
- The landing page loads no mono face. **Martian Mono** (`--font-machine`) stays on
  the guide pages, for commands and file metadata.
- The wordmark keeps Plus Jakarta Sans bold (`font-brand`).

### Signature: the paper

Every visual on the page is a real sample page drawn with `ResumeThumbnail`, in the
static HTML, never a screenshot or an illustration.

- The hero fan (`landing-hero.astro`): five sample people from five fields
  (education, healthcare, business, creative, software), each in the first colored
  look of their field (`presetsOfField`), cut to three sections and cut again by the
  band's bottom edge. Each page sits in a slot from -2 to 2. On load the pages rise
  from the band's edge, the middle one first (`landing-fan-rise`, 80ms per slot). As
  the page scrolls through its first screen, a scroll timeline runs `--fan` from 0 to
  1, which opens the fan wider and lower (`landing-fan`). A browser without scroll
  timelines keeps the closed fan.
- The field rows (`landing-marquee.astro`, `landing-field-card.astro`,
  `landing-velocity-row.tsx`, `landing-velocity-track.tsx`): two rows of sample
  CVs, one card per field of work in each. The first row takes each field's first
  colored look, and the second takes the next look on another layout, with the
  fields shifted by half so the same person never passes right above. Each card
  shows the top four fifths of the page at 16rem to 22rem wide, then the person's
  role, the field, and the layout name. The rows drift in opposite directions at 2%
  of their width per second, and the page scroll adds speed (motion's `useVelocity`
  on `scrollY`, through a spring: 1000px/s of scroll makes them six times faster).
  Scrolling up turns both around. They keep moving under the pointer, and every
  card stays a link, the copied half included (it is `aria-hidden` and out of the
  tab order, not `inert`). Keyboard focus on a card holds both still. Once a row moves, its thumbnails drop
  `content-visibility: auto` one per idle moment (`landing-track-warmup.ts`), so no
  page lays out mid-frame and no single frame lays out all 32. Off screen, a row
  stops moving. Under reduced motion the
  rows never move, make no copy, and scroll sideways instead.

### Composition

Every section is a `<section>` on `mx-auto w-11/12 max-w-6xl`, with bottom padding
`pb-24 md:pb-36` (the close uses `pb-28 md:pb-40`). Sections build on a 12-column grid
from `md`. No section carries a kicker, eyebrow, or number above its heading. A
section heading (`landing-section-heading.astro`) is large
(`clamp(2.375rem,5.2vw,4.25rem)`, `max-w-[18ch]`), with its line of body text under
it at `56ch`.

- Hero (`landing-hero.astro`): a full-width primary band that starts behind the
  navbar, everything centered. On it the navbar is white, with
  a white logo tile (`onBrand` on `LandingNavbar`, `public/logo-on-primary.svg`),
  until it turns into the pill. The band runs from `--band-top` to `--band`: a
  cobalt one step darker than the primary in light mode, so body text at 85% white
  passes AA over the whole gradient, and a deeper blue in dark mode, because the fill
  blue at screen size is too bright on a dark page. The headline in white with
  its second line at 70% white (large text, 3.9:1 or more), the deck at 85% white, a
  white "Build your CV" button, and a ghost "Browse templates" link, then one line of
  facts: the template count, the language count, and "No account needed". The star
  count lives in the navbar and the open-source strip only. Under them, the fan of
  five sample pages (see "Signature: the paper").
- Fields (`landing-marquee.astro`): right under the hero, so it takes top and
  bottom padding. The section heading and its body, centered over the full-width
  rows, with no button: each card links to its template (see "Signature: the paper").
- What hiring software reads (`landing-ats-read.astro`): one sample person drawn
  twice in one muted panel, the page on the left and, on the right, the text that the
  `.txt` export writes for that same page (`resumeToText`), in mono. Both halves fade
  out at the same height. This is the ATS promise shown, not claimed.
- Features (`landing-features.astro`, `landing-feature-*.astro`): what "free"
  covers, as five tiles in two sizes (`landing-feature-tile.astro`), then a plain row,
  then the open-source strip.
  The order of size is the order of doubt. The lead tile (4 of 6 columns, two rows
  tall, the cobalt band gradient, a heading at `clamp(1.875rem,3.4vw,2.75rem)`)
  promises the free download, with the creative sample person's page tilting out of
  its corner and the three file cards (named after her) in front. Four mid tiles (`bg-muted/60`, a ring, a heading at
  `text-2xl`): import, the checklist, the tracker with its keyword match, and
  profiles. Each tile ends in a small picture of the feature drawn from the app's own
  parts, never a skeleton. Below `lg` the tiles stack in two columns, the lead tile
  across both. Under the tiles, the smaller features as one row of plain text with
  rules between them, no cards (`landing-feature-extras.astro`): offline (a no-connection mark and what
  still works, with no download), languages (the first three by their own names, the page's first in
  `primary-ink`, then "+N" for the rest), and the photo. Last, the open-source strip
  (`landing-open-source.astro`): on the left the claim, a filled GitHub button, the
  star count, and the license, each fact with its icon (a star, the scales); on the right "Built in the open" with the
  contributors row (`landing-contributors.tsx`): faces from the build, then
  refreshed from the Worker's daily list, and an invitation. The strip has one
  GitHub call, its button. Every picture frame on the page takes
  `pointer-events-none select-none`, so a drawn switch, tab, or field never takes a
  click.
- Compare (`landing-compare.astro`): Lanjut beside "typical paid builders", with
  no company named. The heading is centered, and a centered heading balances its
  body lines. Under it, one framed block in two halves (`landing-compare-way.astro`):
  the same job done with a typical paid builder, on a muted surface with dash
  markers and muted text, and with Lanjut, on the card surface with a blue check
  per line. Every claim about the others is hedged ("often", "usually"). Under the
  block (`landing-compare-footer.astro`), three figures in mono (0 accounts, 3 file
  formats, 7 languages) and an outline "Build your CV" link. A centered note says
  that plans differ.
- Local (`landing-local.astro`): the one dark band on the page, full width, on
  `--ink` in both themes. On the left the promise ("The only sign-up form is your
  CV."), its body at 70% white, and an outline button to `/privacy` with no icon. On
  the right, two forms drawn from the app's parts (`landing-local-forms.astro`):
  behind, a faint "Create an account" form (email, password, card number, Sign up),
  tilted back; in front, the editor's Personal Information card filled with the
  business sample person, which ends in "Saved on this device" where the other form
  has its sign-up button. Under both, across the band, three facts in the ruled row
  of the smaller features (`landing-local-facts.astro`): saved as you type, moves in
  one file, no account to delete. It is static HTML, with no island.
- Markdown (`landing-markdown.astro`): the code mode's split view, drawn from its parts:
  the Form/Code switch, the format tabs, Markdown with line numbers from the code
  mode's own writer (`interchangeToMarkdown`), and the same person's page beside it.
  Below `sm` the page drops out and the code shows alone, as in the editor.
- Guides (`landing-guides.astro`, `landing-guide-item.astro`): the heading, body, and
  All guides button on 5 columns, and the guides as rows of one soft rounded panel on 7
  (`bg-muted`, a faint ring, no hard rule and no cards). Each row has an icon tile, the
  heading, and the full `description` from the content collection, with no date and
  no clamp. The heading's link covers the row. Below `lg` the panel sits under the heading.
- The landing page has no underlined text links in its sections. A link that leads
  somewhere is a button (`buttonVariants`, outline or secondary), with an icon only
  where the icon names the place: GitHub, a guide, the privacy page, a download.
- FAQ (`landing-faq.astro`, `landing-faq-item.astro`): one boxed accordion drawn like
  the app's `Accordion`, the first question open. Each question is a native
  `<details>` with a shared `name`, so it needs no script, one answer opens at a time,
  and every answer stays in the HTML for search and find-in-page. It opens by height
  where the browser can animate to `auto` (`.landing-faq-item` in `globals.css`).
  The section is one centered column (`max-w-3xl`): the heading on top, the
  questions in one soft rounded panel like the guides, and the GitHub issues link under
  the last question. The open question lifts to the page color. An answer that a
  guide covers ends with a link to it (`FAQ_GUIDES`). Each answer says only what ships.
- Close (`landing-closure.astro`): the last push, a full-width primary band on `--band-top` to `--band`, centered
  like the hero, so the page ends where it starts. The heading is the name itself as
  a question, "Lanjut?", at `clamp(4.5rem,14vw,10rem)`, then one line that says what
  the word means, the body at 85% white, a white "Build your CV" link that opens the workspace's create
  sheet, and a ghost download link that names the visitor's system
  (`landing-download-button.astro`). The close is static HTML, with no island.
- Footer (`landing-footer.astro`): a dark sheet on the cobalt band, in the `--ink` of
  the Local band, so the page keeps one dark. The footer is `--band`, so on the home
  page the close runs straight into it. From `md` the sheet is inset with a rounded
  top. Below `md` it runs edge to edge with square corners. Space groups its parts,
  never a rule. The left holds the name in the brand font, one line on what Lanjut
  does, and the donation ask with Saweria and SociaBuzz as two filled chips. The
  right holds three link groups under sentence-case labels: Product (editor,
  templates, download, changelog), Resources (all guides and privacy: the Guides
  section names each guide), and Open source (GitHub, contributing, bug report,
  feature request). The foot holds the copyright and plain links to the home page
  in each language (`landing-footer-languages.astro`): the current one first and
  marked, two more, then "+N", a native `<details>` that holds the rest. It opens in
  the flow below `lg`, and upward as a small two-column panel from `lg`. An arrow marks a link that leaves the
  site. Below `sm` the groups stack in one column, and every link spans the full
  width; below `lg` every link is 44px tall.

Surfaces are four: white paper, the cobalt bands (the hero, the lead tile, the close, and the footer), the muted tiles, and the `--ink` of the Local band and the footer.

### Controls

- The hero and close actions are `size="lg"` at `h-12 px-6 text-base`. Every other
  landing action button is `size="lg"` at `h-11 px-5`: the guide card and the
  download page.
- The desktop nav is 56px tall (`h-14`). Its buttons are 40px (`h-10`, `size-10`).
  The logo takes no hover fill while the nav floats as a pill.
- The primary action is the filled `Button` with a trailing `ArrowRightIcon`. The
  secondary is `variant="outline"` with a leading `MagnifyingGlassIcon`.

### Corners

- The landing page uses the app's `--radius: 1rem` and the Vega primitives, so its
  controls take `rounded-md` (12.8px), as on rimzzlabs.com.
- The nav bars use `rounded-[calc(var(--radius-md)+0.5rem)]`. Their buttons sit 8px
  inside the edge, so the two curves stay concentric: the desktop pill is `h-14`
  around 40px buttons, and the mobile bar is `h-12.5` around 36px buttons.
- The bento tiles use `rounded-xl`. The cards inside them use `rounded-lg`. Chips and template
  thumbnails use `rounded-md`, and the hero pages round only their top corners.
- `data-world` sits on `<body>` (the `world` prop of `RootLayout`), so popups that
  portal out of the page (select, dropdown, tooltip) share the same tokens.

### Accent budget

- The logo cobalt (`--primary`) fills the bands, the lead tile, and the primary
  actions, fills the checklist bar and checks, rings the active profile, marks the
  matched keywords, and marks the focus ring. Link hover may use it.
- The desktop nav is a three-column grid: the wordmark on the left; Guides,
  Templates, and Download as ghost buttons in the center; and the GitHub link (its
  star count from `lg`), the theme toggle, the settings menu, and a filled "Build your
  CV" button on the right. On the hero band that button is white, and in the pill it
  is the primary fill.
- GitHub and Linux use their usual marks from Simple Icons
  (`apps/web/src/components/shared/brand-icons.tsx`), not Phosphor's versions.
  Apple and Windows keep Phosphor's filled logos.
- Only the hero and the close are carpeted in blue. Every section between them sits
  on the page background, with the one `--ink` band of Local.

## Constraints inherited from AGENTS.md

These override any generic design guidance:

- Never restructure the résumé schema, IndexedDB layer, or export pipeline for looks.
- Compose `packages/ui/src/components/*` primitives; do not hand-roll their equivalents.
- Named exports and named function declarations only. Props destructuring capped at 3.
- No em-dashes in authored copy. Lean comments. Format with Biome.

## Exports

### shadcn/ui CSS variables (light)

The live values are in [`apps/web/src/styles/globals.css`](apps/web/src/styles/globals.css). Mirror:

```css
:root {
  --background: oklch(0.975 0 0);
  --foreground: oklch(0.2 0 0);
  --card: oklch(1 0 0);
  --primary: oklch(0.52 0.2 262);
  --primary-foreground: oklch(1 0 0);
  --muted: oklch(0.95 0 0);
  --muted-foreground: oklch(0.48 0 0);
  --border: oklch(0.89 0 0);
  --input: oklch(0.64 0 0);
  --ring: oklch(0.52 0.2 262);
  --radius: 1rem;
}
```

### Fonts

```css
--font-display: "Fraunces", ui-serif, Georgia, serif; /* marketing headings */
--font-sans: "Inter", ui-sans-serif, system-ui, sans-serif;
--font-mono: "Geist Mono", ui-monospace, monospace;
```
