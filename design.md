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

- Marketing pages (`/`): **Two Readers**. One résumé is read twice: by a person, and
  by the parser that pulls text out of its PDF. The page has its own world, documented
  in "Landing world: Two Readers" below. Masthead nav (hides on scroll down and returns
  as a floating pill on scroll up). On mobile a floating bottom bar holds the logo on the left, and the theme toggle, the
  settings menu, and a Menu button on the right. Menu opens a drawer with the desktop
  links in the same order, then GitHub and the "Build your CV" action
  (`landing-mobile-menu.tsx`). The hero sets the headline,
  the deck, and the actions over a picture of the editor. Then a row of real numbers
  from the build (GitHub stars, contributors, templates, languages, and zero paid
  plans), the three pillars (free, open source, local-first), the four steps of the
  app on a rail that fills as it scrolls, Looks, a plain answer to "what does an ATS
  do with my CV", the read-back demo with the reader sheet, Features, a template per
  kind of job, résumé or CV, Local, FAQ, the guides, a statement close, and a footer
  of titled link groups (Product, Project, Support). Sections rise into place on a
  CSS view timeline (`landing-reveal`), so no script runs and a browser without view
  timelines shows them at rest. No kickers or eyebrows.
- The download page (`/download`): the same frame as the privacy page, at full width,
  with the `/guide` header: the headline with one accent word and the lead beside it.
  A head script marks the visitor's system on `<html>` (`data-os`), and CSS shows one
  card with the installer for that system, or a card that sends phones and tablets to
  the editor. Every installer follows in a list by system, then the first-launch steps.
  Each link points at a stable file name on the latest release (`desktop-files.json`).
  A plain click on any installer link (`data-download`) also opens a thank-you dialog
  (`download-thanks.tsx`): a confetti burst unless motion is reduced, the file name, a
  Try again link to the same file, and a link to the first-launch steps. The link
  itself starts the download, so the dialog only listens, and a click that opens a
  new tab or window opens no dialog.
- The privacy page (`/privacy`) and the guides (`/guide`, `/guide/<slug>`): the same
  world, navbar, and footer as `/`, with one prose column under them
  (`landing-prose-page.astro`). A guide opens with a link back to all guides, the
  heading, a byline with its date, and a lead, and closes with a card that links to
  the editor and the templates. The examples guide draws the sample in the five
  showcase templates. A click opens one at full size, every page, in a sheet from the
  right (a drawer on phones), with a link to pick it on the template page.
  From `xl`, a guide's table of contents sits in a sticky rail on the right, and the
  column and the rail share the navbar's container. The `/guide` index uses the
  landing grids: the hero's headline with one accent phrase and the lead beside it,
  then a section with a sticky heading on the left and a row per guide on the right
  (reading time and date in the machine font, the title in the accent on hover).
- App pages (`/workspace`, `/template`, `/profile`, `/tracker`): **Workbench-minimal**. They load
  client-only, and their first paint is the app's shell as static HTML, around the
  skeleton of the page, so the page reads the same before and after the script runs.
  `/workspace` and
  `/workspace/<id>` are one file with a static shell for each, and the head script shows
  the one for the address. A saved collapsed sidebar is the icon rail from the first
  paint. The editor sidebar's résumé list loads as the number of rows it had on the last
  visit, so the groups under it stay in place, and it stays out on a first visit.
  The library loads on the block it had on the last visit, the résumé collection or
  the empty state, and the empty state shows its message only after the app reads the
  résumés.
  Only the desktop app's root file still opens on the full-page
  loader (see Motion). Moving
  between them keeps the shell. While a page's code loads, the content area shows a
  skeleton of that page: the library, the template tiles beside a blank sheet, the
  profiles, or the editor's blank sheet and side panel. Each skeleton is the loading
  state that the page itself shows next, so the two hand over without a jump. A
  skeleton keeps real whatever needs no data (headings, toolbars, template names), follows the shape the data will take when it is already known,
  and draws a loading résumé page as white paper with faint lines, never a grey
  block. The avatar is a grey circle until the profiles load. Creating a résumé
  opens a wide Sheet in two steps (Template, Content). The look comes first, so
  the person sees the résumé before choosing a sample, a blank start, or an
  import. The résumé takes the default name "Untitled resume" (or the imported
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
  the panel's `data-navigated`); a document load does not play it. Collapsed on
  desktop, the sidebar folds to a rail of icons with tooltips. The résumé list hides
  there, and a create button takes its place. Open, the sidebar is as wide as the
  viewport allows: 13rem on a small laptop up to 18rem on a wide screen. Drag its
  edge to widen it, up to a quarter of the window (30rem at most), or drag it past
  its smallest width to fold it.
- The active sidebar item, a page or the open résumé, sits on a raised mark: the
  white in light (8% white in dark) with a faint ring and a small shadow, its icon in
  `primary-ink` (`PlatformSidebarActiveMark`). Every item shares one motion layout
  id, so the mark slides to the next item with a spring.
- The sidebar is one column of labeled groups. On the library and the template
  page: the wordmark, then Pages (Workspace and Templates). Profiles has no sidebar item, because the navbar's profile menu covers it.
  In the editor the sidebar narrows to the task: "My Resume" with every résumé of the active profile, newest first. With no résumé
  saved, that list is left out, not shown empty. Under them, in the same flow:
  Other (Guide and Send feedback). A résumé's menu
  offers Delete even while it is open; deleting the open résumé returns to the
  library first.
- The sidebar footer holds Settings on every page (`PlatformSidebarSettings`): a
  large `SidebarMenuButton` with a primary gear tile, "Settings", the version under
  it, and a vertical dots icon. It opens a popover to its right (above it in the
  phone sheet), built like the profile menu (`w-80`, no padding, groups parted by a
  `Separator`). The head repeats the block, with a Latest badge in the desktop app
  when its last update check found nothing newer. Then come a Dark theme switch,
  Language, More settings, and Changelog (it opens the public page in a new tab,
  with an arrow up-right icon after its text, and the website's page in the desktop app),
  then Support with the donation links. More settings opens the settings sheet on
  Preferences, which holds every setting: Theme (the three theme cards),
  Language, Animation, Developer mode, and in the desktop app the AI assistant.
- In the desktop app, the sidebar footer shows "AI assistant connected" while an
  assistant is connected: a `SidebarMenuButton` with the plugs icon and a primary
  dot at its right end. On the icon rail, the dot sits at the icon's top right.
  It opens the AI assistant settings. With no assistant connected, the footer is
  empty, and the web app has no footer.
- Guide starts the tour of the page on screen: the library, the templates, the
  profiles, or the editor. Each tour also starts by itself the first time its page
  opens. A tour only points. The spotlight blocks clicks on its target, and the page
  under the card is inert, sheets included, so no step can open a sheet or a menu.
  Focus moves to the card's primary button on each step. The editor tour walks the
  preview, the readiness bar, then the four tabs; below `xl` it shows the Edit
  button before the tabs. Below `md`, where the
  sidebar is a sheet, the library tour's two sidebar steps point at the menu
  button in the navbar and leave the sheet closed. The profiles tour walks the
  list, Add new profile, Import profile, the Backup box, and the avatar menu.
  Below `lg`, where a profile's details sit in a drawer, its Backup step points at
  the list and says where Backup is (a step's `narrow` form, beside its `phone`
  form below `md`). Below `sm` the two header buttons split the row, so every
  card stays on screen.
- The navbar holds the sidebar trigger, the breadcrumb, and the save state on the
  left; below `md` the breadcrumb hides. On the right it holds two 36px controls only: the GitHub link, a ghost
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
  switching it changes the library, the editor's résumé list, and the template preview to that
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
  tokens of each theme, System split diagonally), Language, Animation, Developer
  mode, and in the desktop app the AI assistant. The Settings popover of the
  sidebar repeats Dark theme and Language as shortcuts.
- The same surface holds the AI assistant settings in the desktop app only.
  It is a heading, then one `Switch` row, "Work with an AI assistant", off by
  default. Turning it on opens a `ResponsiveDialog` first, with what the assistant
  gets (it reads and changes the résumés of the active profile, its provider can
  receive the text, the photo never goes, each change is one undo step, and the
  switch closes every connection) and Cancel and Turn on. With the switch on, a
  status line with a dot (muted while it waits, primary while an assistant is
  connected) says how many are connected. Under it, "Connect your assistant" lists
  one row for each assistant: Claude Code, Codex, Cursor, LM Studio, Claude
  Desktop, and Another assistant. A row is the name, one line on what to do, and
  the action: a copy block (the command or the `mcpServers` entry, with a Copy
  button) or an outline button that opens the assistant. When the helper is
  missing, a destructive `Alert` takes the place of the rows. When macOS
  quarantines it, an `Alert` with the `xattr` command to copy takes their place.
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
  résumé, and the three links, each opening its page once valid), Match (the job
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
  share files (not in the desktop app). It sits high so a person finds it without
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
- The editor is `/workspace/<id>` on web and desktop, served by the same page as the
  library. It shows the **Workbench-minimal** editor surface inside the platform
  shell. When the résumé does not exist, the not-found message takes the whole
  panel, with no side panel, edit sheet, or undo keys. From `xl`, the side panel
  holds a width in rem, so a wide screen gives its extra room to the page preview.
  It opens at 29% of the window, from 22rem to 28rem, and drags from 22rem to 40rem.
  It keeps its width when the window resizes. The tabs are Content, Layout,
  Styling, and Document, and fill the panel's width.
- With Developer mode on, the editor has a code mode. A Form/Code `SegmentedControl`
  is the first item of the bar at the top left of the editor: the preview bar in the
  forms, and the code toolbar in the code mode. It is never in the navbar, and
  nothing that changes width comes before it, so it does not move. The code toolbar
  spans the editor. After the Form/Code switch it holds the view switch, three icon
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
  error, so the code does not move as the person types. The page follows a valid
  text at once and keeps the last valid version while the text has an error. A
  format change or the switch back to Form asks first when it drops a text with an
  error. Layout, Styling, and Document stay in Form.
- In the desktop app, the editor shows when an AI assistant works on the open
  résumé, while a call runs and for 30 seconds after the last one. A chip sits
  centered at the top of the preview, sticky, and takes no room: a `rounded-full`
  pill, 28px tall, with the assistant's mark (the Claude mark in its orange, the
  OpenAI logo for Codex, or a robot for any other), "<name> is working on this
  resume" (or "An AI assistant is working on this resume" when it gives no name),
  and a primary dot.
  Each page shows a glow inside its edge, a 2px primary ring and a soft inner
  shadow, over the page and never in the PDF. The dot and the glow pulse while a
  call runs. After a write, the changed blocks keep a primary tint for 3 seconds,
  drawn as a background and a shadow so the page keeps its size, and the first of
  them scrolls into view. A toast says what changed, with Undo, for 8 seconds, and
  leaves as soon as the résumé changes again. Reduced motion stops the pulse and
  the smooth scroll.
- An assistant that asks to delete a résumé gets the library's own delete dialog,
  the same `AlertDialog` (a `Drawer` on a phone) with Cancel and a destructive
  Delete. An assistant that asks to save a file gets the system save dialog. It
  has no Lanjut surface of its own, and both wait for the person.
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
- The Content tab lists the sections as accordion rows (`SECTION_ROW`): an icon,
  the title, the readiness mark, the eye toggle, and one caret that turns 180°
  as the row opens. A row does not underline on hover. The open section's icon
  takes `primary-ink`. A section hidden from the résumé greys its title. A
  dragged row lifts on a shadow and a hairline ring and folds to its header.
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
  the person switches back. A Website or Other link that holds a bare word shows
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
- A bar above the page preview holds the readiness meter: a label ("60%
  ready", then "Ready to send"; "60%" alone on a phone) beside a thin `Progress`
  bar that fills the preview's width. At its right edge, on every screen, sit undo,
  redo, a rule, and the Section order menu (Experience first, Skills first). The
  undo and redo tooltips show their keys in `Kbd` (⌘Z and ⇧⌘Z on Apple systems,
  Ctrl+Z and Ctrl+Shift+Z elsewhere, from `shortcutKeys`). The
  menu marks the order the sections follow, and none after a manual drag. They
  live only there; in the edit sheet
  below `xl`, the tabs start under the close button, with a gap. The bar stays in
  place, and only the page scrolls under it. The four tabs (Content, Layout,
  Styling, Document) use the `slide` tab list: the active tab's background is a
  `TabsIndicator` that slides to the next tab, and reduced motion moves it at once.
  The label opens a popover with ten checks. Each check opens its section on the
  Content tab and focuses its field. Below `xl`, it opens the edit sheet first. Personal
  Information, Summary, Experience, Education, and Skills carry a mark beside
  their title: a filled check when their checks pass, a dashed circle when not.
- Feedback is one guided flow in three steps (Kind, Details, Send), on two
  surfaces: in the app, a sheet from `lg` and a drawer below it, opened from
  "Send feedback" in the sidebar; and the `/feedback` page (**Workbench-minimal**,
  single column, capped at `max-w-2xl`), which the desktop app opens in a window
  with `kind`, `area`, `app`, `os`, `template`, `font`, and `doclang` as search
  params (older builds still send `client`, and the page reads it).
  - Kind: three radio cards, each with an icon and an example: something is
    broken, an idea, a wrong word or translation. Under them, "Do you have a
    GitHub account?" decides the delivery. "No, send it for me": Lanjut posts it
    through the Worker. "Yes, I'll post it myself": the flow opens the issue
    prefilled on GitHub, where GitHub tells them about replies. With direct
    sending off, the question hides and every report takes the GitHub path.
  - Details: required fields carry the red asterisk from the start, and an error
    clears as soon as the field is fixed. Long answers use the minimal rich-text
    editor (lists, bold, italic, underline, links) and reach GitHub as Markdown.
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

- `--background` oklch(0.985 0 0), `--card` / `--popover` oklch(1 0 0)
- `--foreground` oklch(0.2 0 0), `--muted-foreground` oklch(0.5 0 0)
- `--accent` / `--muted` / `--secondary` oklch(0.955 to 0.965 0 0) — grey washes
- `--border` / `--input` oklch(0.92 0 0)
- `--primary` oklch(0.55 0.2 262) — cobalt (#2867e4), white text on it at 5.0:1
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

### Logo

The mark is a slanted L that holds a sheet of paper with one clipped corner. The gap
between the two is the winding lane of the earlier road mark. The corners are
smoothed after the slant, so each one is a true curve. `favicon.svg` is the cobalt
tile with the white mark (the small-size cut, with crisper page corners), and every
place that shows the logo uses it beside "Lanjut" set in Plus Jakarta Sans bold. The
desktop app icon is the same tile on the macOS icon grid.

## Typography

- Display: **Fraunces** (variable roman serif), weight ~600, style normal, via the
  `font-display` utility. The 404 page uses it. The landing page does not; its faces
  are in "Landing world: Two Readers". Never italic on headings.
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
  `.landing-rise` plays once on load on the hero headline, deck, and reader, staggered
  120ms with `--rise`. It rises 16px and does not fade, because a fade from opacity 0
  holds back the largest contentful paint until it ends. Reduced motion turns it off.
  It lives in `apps/web/src/styles/globals.css`. The sections below the hero rise
  into place on a CSS scroll timeline (`.landing-reveal`), and every word stays in
  the HTML. Where the browser has no scroll timeline, they show at rest.
- The reader sheet's intro sweep is the landing page's one authored motion. It is
  described under "Landing world: Two Readers".
- Inside React islands and the app, `motion/react` carries the motion.
- The desktop app's full-page loader (`platform-loading.astro`), which its root file
  shows, is SVG and CSS, so it plays before any JavaScript. A sheet writes its lines, a scan beam reads them and turns
  them blue, and the Lanjut mark stamps the corner while its page drops into place. The loop is 3.2s. Every element
  rests on the finished sheet, so reduced motion shows that sheet and only fades
  the lines.
- The animation setting (System, On, Off) lives in the navbar settings menu on the
  landing page (`SiteSettingsMenu`) and under More settings in the app. The head
  script and `useMotionStore` write it to `data-motion` on `<html>`. System follows
  `prefers-reduced-motion`.
- Reduced motion collapses spatial motion to opacity only. CSS reads `data-motion`
  (the `motion-safe` and `motion-reduce` variants follow it), and `motion/react`
  reads `useReducedMotionPreference`.

## Microinteractions stance

- Silent success over celebratory toasts. A toast is for something the person must
  act on: Undo after a delete, closing another tab so a database upgrade can run,
  or refreshing a tab that a newer build took over.
- The editor navbar carries the save state of the open résumé: "Saved on this device",
  "Saving…", or a destructive "Not saved" button whose popover names the recovery.
  No toast, no animation beyond a 150ms fade.
- Focus is a first-class state: visible ring, shown instantly, never animated.
- Hover tooltips delay ~800ms; focus tooltips 0ms.

## CTA voice

- Primary CTA: the default `Button` with its depth (see Theme, Depth), trailing `ArrowRightIcon`.
- The primary hover lights the gradient top. The secondary variant mixes its fill 5% toward
  `--foreground` (`color-mix` in oklch). Do not fade a fill with an alpha such as
  `bg-primary/80`: it lowers the contrast of the white text on it.
- Secondary CTA: `Button variant="outline"`, leading `MagnifyingGlassIcon`.
- Copy is verb-led and drawn from `packages/i18n/messages/*.json` (i18n); never hard-code English.

## Per-page allowances

- Marketing pages MAY use the Two Readers world: its own faces, the dark `--ink`
  panels, and live résumé renders on a white sheet with a 1px ring. No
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

## Landing world: Two Readers

The landing page (`/`, `apps/web/src/pages/[...lang]/index.astro`) wraps its content in
`<body data-world="readers">` (the `world` prop of `RootLayout`). That attribute
adds the machine tokens and the landing fonts on that page only. The colors are the
app's. The page has one subject: the same résumé, read by a person and
by a machine.

### Palette

The landing pages use the app's palette (`:root` and `.dark` above), so the site
and the app share one neutral background and one cobalt accent. `[data-world="readers"]` in
`apps/web/src/styles/globals.css` adds only the machine tokens below, and the
landing fonts.

Machine tokens. These name the parser's side of the page:

- `--ink` oklch(0.17 0.03 262) light, oklch(0.12 0.025 262) dark: the panel a
  parser's output sits on. It stays dark in both themes.
- `--ink-line` oklch(0.3 0.035 262) light, oklch(0.28 0.03 262) dark: rules on ink.
- `--machine` oklch(0.86 0.09 235): machine text and headings on ink.
- `--machine-muted` oklch(0.66 0.05 245): body machine text on ink.
- `--scanner` oklch(0.72 0.15 245): the scanner line and handle only, with no glow.

`--machine`, `--machine-muted`, and `--scanner` are set once, in the light block. Dark
inherits them, because they only ever sit on `--ink`.

### Faces

The landing world uses the app's faces, plus the machine face.

- **Plus Jakarta Sans** (`--font-brand`, weights 600 to 800, preloaded on the landing
  world by `RootLayout`) sets every `h1`, `h2`, and `h3` inside `[data-world="readers"]`,
  so the wordmark and the headlines share one voice. Body copy is Inter. Headings use
  `font-extrabold` with negative tracking: the hero and the close at
  `text-[clamp(2.75rem,7.4vw,6rem)]` (close `8vw`), leading 0.95, tracking -0.035em.
  Section headings at `text-[clamp(2rem,4vw,3rem)]`, leading 1.02, tracking -0.03em.
- **Martian Mono** (`--font-machine`, the `font-machine` utility). It is for text a
  machine reads or writes, and nothing else: the parser's extracted lines, the
  machine label, the read checks, file extensions (`.pdf`, `.docx`), import file types,
  IndexedDB store names, build metadata. Never for human labels or headings.
- The wordmark keeps Plus Jakarta Sans bold (`font-brand`).

### Signature: the reader sheet

`apps/web/src/components/landing/landing-reader-sheet.tsx` is the page's one signature
component. The read-back section is two columns from `md`: on the left the heading,
the draft fields (first and last name side by side, then the role and the look), the
read checks, and Continue in the editor; on the right the sheet, over both rows of
the left column. On a phone the sheet sits between the fields and the checks.

- One white sheet (`bg-white` in both themes, `rounded-xl`, `ring-1 ring-black/10`, a
  soft drop shadow, a bottom fade mask). Aspect 3/4 on mobile, 4/5 from `sm`.
- Left of the scanner: the live résumé render (`ResumeThumbnail`) in the chosen
  template. It is in the static HTML, so the page shows at the first paint. Right of it: an `--ink` panel in `font-machine` with the text a parser
  pulled out of that page's PDF. Lines in all caps read as headings in `--machine`;
  the rest use `--machine-muted`.
- The read is real. `apps/web/src/hooks/use-landing-read.ts` renders the draft to a PDF and
  reads it back through `runParserProof`, in the PDF worker, so the page never waits for it. It starts when the sheet comes within 120px
  of the viewport, and runs again 900ms after typing pauses. A newer run supersedes an
  older one. Until a read lands, the panel shows the plain text export of the draft.
- The scanner is a plain 2px `--scanner` line, and a 44px round handle with
  `role="slider"`. Arrow keys move it 4%, Page Up and Page Down 12%, Home and End to
  the edges. A mouse can drag anywhere on the sheet. Touch drags from the handle, or
  from anywhere on the sheet once the finger moves sideways. An up or down swipe still
  scrolls the page.
- The intro sweep waits 700ms, moves the scanner from 40% to 34%, then back to 40%,
  with the ease-out curve. Any key or drag stops it. Under reduced motion it never
  plays, and the scanner rests at 40%.
- Status ("reading", the character count, or the fallback) sits in `font-machine`.
  The read checks ("What the software found") are four ruled rows: a primary check, a
  red x, a spinner while a read runs, and a dash when no PDF read was possible, so no
  mark claims a check that did not run. Labels on the sheet fade out when
  the scanner covers them, and hide below `sm`, where a plain caption row replaces
  them.

### Composition

Every section is a `<section>` on `mx-auto w-11/12 max-w-6xl`, with bottom padding
`pb-24 md:pb-36` (the close uses `pb-28 md:pb-40`). Sections build on a 12-column grid
from `md`. No section carries a kicker, eyebrow, or number above its heading. A
section heading (`landing-section-heading.astro`) is large
(`clamp(2.375rem,5.2vw,4.25rem)`, `max-w-[18ch]`), with its line of body text under
it at `56ch`.

- Numbers (`landing-stats.astro`): a full-width strip right under the hero, closed by
  a hairline. Large numerals in the brand face over a short label. Only "0 paid
  plans" is blue, the one accent.
- Pillars (`landing-pillars.astro`): free, open source, and local-first as three
  statement rows between hairlines. Each row is a large heading on the left and one
  sentence on the right. No icons.
- Steps (`landing-steps.astro`): four steps in columns. Each starts with a large blue
  numeral that sits on a 2px line, and the line fills with the primary as the
  section scrolls into view.
- Hero (`landing-hero.astro`): a full-width primary band that fills the first
  screen (`min-h-svh`) and starts behind the navbar. On it the navbar is white, with
  a white logo tile (`onBrand` on `LandingNavbar`, `public/logo-on-primary.svg`),
  until it turns into the pill. The band runs from `--band-top` to `--band`: the
  primary in light mode, a deeper blue in dark mode, because the fill blue at screen
  size is too bright on a dark page. Left: the headline in white with its last phrase
  at 70% white, the deck, a white "Build your CV" button, and a ghost "Browse
  templates" link. Right: three real sample pages (Klasik, Kode, Tebal) drawn with
  `ResumeThumbnail`, stacked at angles and cut by the band's bottom edge. Below `lg`
  the pages follow the text.
- Templates (`landing-marquee.astro`, `landing-marquee-card.astro`): the heading
  and deck, then every template in two full-width rows of cards. Each card is the
  top of a real sample page (`ResumeThumbnail`, cut to the first section to keep the
  page light) over the template name, and links to `/template?template=<id>`. A
  script repeats each row once and moves the top row left and the bottom row right,
  90 seconds per loop (`landing-marquee` in `globals.css`). Hover or focus on a row
  pauses it, and an outline Pause button pauses both. With no script or with reduced
  motion, nothing moves and the button stays hidden: each row is a strip that
  scrolls sideways, lined up with the page's left edge.
- ATS (`landing-ats.astro`): the section heading, then the three paragraphs at
  reading size on 7 columns, the first in the foreground color. On the right, what
  an ATS needs: three rules as rows between hairlines, each a heading in the brand
  face over one sentence. No icons and no card.
- Read-back (`landing-read-back.astro`): heading over 6 columns beside the deck, then
  the draft row (first name, last name, role, look, primary action) and the reader
  sheet (`landing-readers.tsx`).
- Features (`landing-features.astro`, `landing-feature-card.astro`): the section
  heading, then a spec sheet on three columns from `lg` (two from `sm`), with no
  cards and no icons. Each feature sits under a hairline: a heading in the brand face,
  written as the phrase people search for, and one or two sentences. Profiles opens
  the sheet two columns wide with three example profile chips. Offline closes it
  across the full row with the download action for the visitor's system and the
  three system logos.
- Roles (`landing-roles.astro`, `landing-role-row.astro`): six roles as rows
  between hairlines on 7 columns. Each row links to its template: a large heading
  in the brand face, one sentence, and the template name with an arrow. From `lg`, a
  sticky page on the right shows the first role's template, and switches to a row's
  template while that row is hovered or focused (`[data-roles]` with `:has()` in
  `globals.css`, no script). Below `lg`, each row shows its own small page.
- Résumé or CV (`landing-cv-resume.astro`): the section heading with the note, then
  the two words set very large side by side, split by a hairline, each over its
  explanation. One column below `md`.
- Local (`landing-local.astro`): the one dark band on the page, full width, on
  `--ink` in both themes, so it stays dark in the dark theme too. The section heading
  size in white, the body at 70% white, then three facts under white hairlines (no
  account, no upload, your own backup), each a heading in the brand face over one
  sentence, then a link to `/privacy`. It is static HTML, with no island.
- FAQ (`landing-faq.astro`, `landing-faq.tsx`): the section heading with the GitHub
  issues link under it, then the questions in two columns from `lg`, each its own
  `Accordion` at `rounded-xl`: the first half, then the rest. Each answer says only
  what ships. Panels use `hiddenUntilFound`, so closed answers stay in the HTML for
  search and find-in-page.
- Close (`landing-closure.astro`): first "Built in the open" under a hairline, with
  the contributors row (`landing-contributors.tsx`): the contributors' faces (from
  the build, then refreshed from the Worker's daily list), an invitation to
  translate, fix a bug, or build a feature, and a plain "Contribute on GitHub" link.
  Then the last push: a full-width primary band on `--band-top` to `--band`, the same
  as the hero, so the page ends where it starts. A very large white heading, the body
  at 80% white, and the actions (`landing-closure-actions.tsx`): a white primary
  button that carries any draft typed in the read-back demo into the editor, and the
  templates and download icon buttons in white on a faint white fill (`onBrand` on
  `landing-secondary-actions.tsx`).
- Footer (`landing-footer.astro`): over a top hairline, a brand column of 4 (wordmark,
  tagline, the three pillars as outline chips, a GitHub button with the star count
  (from the build, then refreshed from the Worker's hourly count), and the byline), beside four link groups: Product (editor,
  templates, download, changelog), Resources (all guides, each guide by its heading,
  privacy), Open source (GitHub, contributing, bug report, feature request), and
  Support Lanjut (a one-line note over the donation links). A bottom row under a second hairline holds the copyright and plain
  links to the home page in English and Bahasa Indonesia, the current one marked.

Surfaces are four: `bg-secondary` fills, 1px `border-border` outlines, `--ink` panels,
and the one inverted band of the Local section. `--ink` marks machine content only.
Never put human copy on it.

### Controls

- Read-back controls are 44px tall (`h-11`): the draft fields, the look select, and
  the primary action. The scanner handle is 44px (`size-11`).
- Every landing action button is `size="lg"` at `h-11 px-5`: the hero actions, the
  import link, the download action, the close actions, the guide card, and the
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
- Ink plates, the reader sheet, and the FAQ use `rounded-xl`. Chips and template
  thumbnails use `rounded-md`, and the sheet labels `rounded-sm`. The scanner handle
  stays a circle.
- `data-world` sits on `<body>` (the `world` prop of `RootLayout`), so popups that
  portal out of the page (select, dropdown, tooltip) share the same tokens.

### Accent budget

- The logo cobalt (`--primary`) fills the primary actions, takes the one accent word
  in the hero headline, the file icons of the export card, marks the focus ring, and rings the picked look with its
  check. Link hover may use it.
- Everything else stays neutral: the desktop nav is all ghost buttons, in this
  order: Guides, Templates, Download, "Build your CV", the GitHub link
  with the star count, a hairline, then the theme toggle and the settings menu. The
  parser check icons are `--foreground`.
- GitHub and Linux use their usual marks from Simple Icons
  (`apps/web/src/components/shared/brand-icons.tsx`), not Phosphor's versions.
  Apple and Windows keep Phosphor's filled logos.
- `--scanner` is the brighter blue. It belongs to the scanner line and handle only.
- No section is carpeted in blue. The large color fields on the page are `--ink`,
  not cobalt.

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
  --background: oklch(0.985 0.004 250);
  --foreground: oklch(0.21 0.02 260);
  --primary: oklch(0.55 0.2 262);
  --primary-foreground: oklch(0.99 0.005 250);
  --muted: oklch(0.965 0.008 250);
  --muted-foreground: oklch(0.5 0.02 255);
  --border: oklch(0.91 0.01 250);
  --ring: oklch(0.55 0.2 262);
  --radius: 1rem;
}
```

### Fonts

```css
--font-display: "Fraunces", ui-serif, Georgia, serif; /* marketing headings */
--font-sans: "Inter", ui-sans-serif, system-ui, sans-serif;
--font-mono: "Geist Mono", ui-monospace, monospace;
```
