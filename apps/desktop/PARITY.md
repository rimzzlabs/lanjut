# Parity with the web app

What the web app does, from its source, and where the desktop app stands. Keep it
true: change the row in the commit that changes the behavior.

- **same**: the same steps give the same result.
- **different**: it works in another way. The note says how.
- **missing**: it is not there, and no control for it shows.
- **to check**: built, but not compared with the web source yet.

## Frame

| Web behavior                                                                           | State      | Note                                                                                                                                                                                                                                                                                                                     |
| -------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Pages: Workspace, Browse Template                                                      | same       |                                                                                                                                                                                                                                                                                                                          |
| Page: Profiles                                                                         | not needed | Nothing in the web app links to `/profile`. It shows only to a person who types the address, and the avatar menu does all that it does, for the active profile.                                                                                                                                                          |
| Page: Job tracker                                                                      | same       |                                                                                                                                                                                                                                                                                                                          |
| Send feedback in the app                                                               | different  | A sheet over the page, or a drawer in a narrow window, as on the web. No search for similar issues, and plain text in the long answers. A report that is on its way as the form closes shows again with its answer. The site must have the desktop endpoint first.                                                       |
| Sidebar: drag, fold below the smallest width, saved width and state                    | same       |                                                                                                                                                                                                                                                                                                                          |
| Edges of the sidebar, of the side panel, and between code and page by the keyboard     | different  | The same keys, steps and bounds. The sidebar folds and unfolds with the motion of the app. A press of the mouse does not give an edge the focus, because undo works only while the focus is in the editor. F6, which goes from one edge to the next, is not there.                                                       |
| Settings popover: theme, More settings, changelog, support                             | same       | The changelog opens the browser, as a new tab does on the web.                                                                                                                                                                                                                                                           |
| Preferences: theme, animation                                                          | same       |                                                                                                                                                                                                                                                                                                                          |
| UI size, in Settings and Preferences                                                   | different  | Only here, because a browser has a zoom of its own. Its words are not from the web, and a native speaker still has to check all but the English and Indonesian ones. In Settings, Automatic shows without its percent, because the row has no room for it in French, Spanish, and Portuguese. Not on macOS (`MACOS.md`). |
| Template page, columns of the list beside a page                                       | different  | On a wide window the list takes three or four columns in the room that the page leaves. The web stays at two. It could use `repeat(auto-fill, minmax(min(100%, 12rem), 1fr))` in a wider list.                                                                                                                           |
| Preferences: language                                                                  | same       | A switch keeps the open résumé and its undo steps. The settings stay open, where the web loads the page again.                                                                                                                                                                                                           |
| Words of the buttons in a bar and at the foot of a dialog                              | different  | A much wider word than in English has a shorter one here, and the word of the web is its tooltip and its name for a screen reader. "Save", "Cancel" and the dialogs about work that can get lost show the whole word.                                                                                                    |
| Preferences: Developer mode                                                            | same       |                                                                                                                                                                                                                                                                                                                          |
| Star on GitHub, with the count                                                         | same       | The web app shows no count inside the app either.                                                                                                                                                                                                                                                                        |
| Skip link, static shell, offline cache, search tags                                    | not needed | They belong to a web page.                                                                                                                                                                                                                                                                                               |
| -------------------------------------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------                                                                                                                                                          |
| Toasts: place, look, pile, spread under the pointer, swipe, the ring of an undo, Alt+T | different  | The same, but they stand above the buttons over the page in a narrow window, where the web covers them. One that stays until it is closed has a close button.                                                                                                                                                            |

## Library

| Web behavior                                              | State   | Note                                                             |
| --------------------------------------------------------- | ------- | ---------------------------------------------------------------- |
| Grid and list, sort, search, saved view                   | same    | The search forgives typing errors and puts the best match first. |
| Readiness on each card                                    | same    |                                                                  |
| Rename, 3 to 100 characters                               | same    |                                                                  |
| Duplicate, download, delete with a question and an undo   | same    |                                                                  |
| Unreadable résumés: a notice, never overwritten           | same    |                                                                  |
| Empty state: sample, templates, restore by button or drop | same    | A file over the window marks the whole offer, as on the web.     |
| Contributors in the empty state                           | missing | The list comes from the network.                                 |
| Create sheet: template, then sample, blank, or a file     | same    | The title and the language follow the web rules.                 |

## Profiles

| Web behavior                                                                                      | State     | Note                                                              |
| ------------------------------------------------------------------------------------------------- | --------- | ----------------------------------------------------------------- |
| Menu: the active profile, switch, edit, delete, export, select several, add, back up all, restore | same      |                                                                   |
| Edit sheet: saves 1.5 seconds after a change, and as it closes                                    | same      |                                                                   |
| New profile: asks for a first name, keeps what is typed as it closes, offers to switch            | same      |                                                                   |
| Same-name rule: a notice, "Keep this name", a question before a save                              | same      |                                                                   |
| Delete moves résumés and applications to a profile that the person picks                          | same      |                                                                   |
| Export: pick the profiles, one file                                                               | same      |                                                                   |
| Share a backup                                                                                    | different | There is no share sheet. The file goes where the person saves it. |
| Restore: what each profile of the file changes, then switch to the first one                      | same      |                                                                   |
| Conflict of a profile: keep the other version, copy, restore, close                               | same      |                                                                   |
| A new résumé takes the header and summary of the profile                                          | same      |                                                                   |
| The guest stands in while no profile is saved, and goes when a restore replaces it                | same      |                                                                   |

## Editor

| Web behavior                                                  | State      | Note                                                                                                                                                                                                             |
| ------------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Forms of all sections, hide and show, order, drag             | same       | A dated section sorts by date as it opens. A date menu that closes with nothing chosen changes nothing; on the web it can swap two entries with the same dates.                                                  |
| Forms with the keyboard: dates, grips, sliders                | different  | Arrows, Home, End, Enter, and Escape. A letter does not jump to a month or a year.                                                                                                                               |
| Menus with the keyboard                                       | same       | Arrows, Home, End, Enter, Escape, and letters. The menu key and Shift+F10 open the menu of a tab.                                                                                                                |
| Undo inside a text field stays in that field                  | same       |                                                                                                                                                                                                                  |
| Long text: nested lists, Tab and Shift+Tab                    | same       | The page prints a nested item inside its parent, as the web page does.                                                                                                                                           |
| Long text: paste with formatting                              | different  | A paste keeps bold, italic, links, and lists. A copy gives other programs the plain text only.                                                                                                                   |
| Long text: typed lists, bold, and italic                      | same       | Backspace right after brings back the typed signs.                                                                                                                                                               |
| Long text: an address becomes a link                          | same       |                                                                                                                                                                                                                  |
| Phone field: digits only, formatted while typing              | different  | It keeps the digits and one "+", as the web stores them. It shows no spaces.                                                                                                                                     |
| Custom section name, at most 50 characters, with a message    | same       |                                                                                                                                                                                                                  |
| Undo and redo, grouped by pause, kept for each tab            | same       | A rename and a move to another profile keep the steps.                                                                                                                                                           |
| Autosave with the state in the tab                            | same       |                                                                                                                                                                                                                  |
| Tabs: open list, rename, duplicate, close, menu, drag         | same       |                                                                                                                                                                                                                  |
| Tabs of another profile stay hidden and come back             | same       |                                                                                                                                                                                                                  |
| F2 renames, Alt+Shift+Left and Right move a tab               | same       |                                                                                                                                                                                                                  |
| Tabs come back after a reload                                 | different  | They also come back after a restart. The app starts on the library.                                                                                                                                              |
| Leave and close guards, with save, drop, and stay             | different  | The save comes first, and the question only when it fails.                                                                                                                                                       |
| Conflict dialog: keep the other version, copy, restore, close | same       |                                                                                                                                                                                                                  |
| One window edits a résumé at a time                           | same       | Also a profile. Two running copies of the app take the place of two browser windows. A copy that hangs for more than 2 seconds loses the item, and what it did not save meets the revision check, as on the web. |
| Readiness meter and its jumps                                 | same       |                                                                                                                                                                                                                  |
| Résumé not found, with a suggestion                           | not needed | There is no address to mistype.                                                                                                                                                                                  |
| Edit the text on the page                                     | same       | From 1280 px, in all 20 templates. It is off beside the code, in a conflict, and in a frozen résumé.                                                                                                             |
| Page: a click beside the texts goes to the nearest one        | same       |                                                                                                                                                                                                                  |
| Page: dates, levels, and contacts open a list or their fields | different  | The pages cannot scroll while a form is open.                                                                                                                                                                    |
| Page: spaces in the middle of a line                          | different  | They show as one space while the person types, as the page prints them.                                                                                                                                          |
| Page: an input method                                         | different  | It cannot open a text by itself. A click or Enter opens it first.                                                                                                                                                |
| Page: a drag over several texts, to copy them                 | different  | It selects inside one text.                                                                                                                                                                                      |
| Code mode: Markdown, YAML, JSON                               | different  | A text that is still being read is applied before a switch, a save, or a close, not dropped. The words of a JSON or YAML error come from the Rust parsers.                                                       |
| Download: PDF, .txt                                           | same       |                                                                                                                                                                                                                  |
| Download: .docx                                               | same       | The title of a certificate has no link, as on the web.                                                                                                                                                           |
| Backup: JSON download and copy                                | same       |                                                                                                                                                                                                                  |
| Backup: YAML                                                  | same       |                                                                                                                                                                                                                  |
| Import: JSON, with replace or create new                      | same       | Replace takes the header and the sections only.                                                                                                                                                                  |
| Import: YAML                                                  | same       |                                                                                                                                                                                                                  |
| Import: PDF, with the leftovers                               | same       | A few PDFs can read differently. A toast confirms a copied leftover, not a check mark.                                                                                                                           |
| Paste a résumé                                                | different  | No syntax colors.                                                                                                                                                                                                |
| Paste dialog: a check while typing                            | different  | The same checks. The details of an error have other words.                                                                                                                                                       |
| Import limits and messages                                    | same       | The report link opens the feedback form over the sheet, as a bug about Import.                                                                                                                                   |
| Title and language of an imported résumé                      | same       |                                                                                                                                                                                                                  |
| Lists follow another window                                   | same       | The app looks at the disk every 200 ms. A rename from a frozen window shows at once in the window that edits, without a question if nothing waits there.                                                         |
| Styling: font, spacing, colors, labels, photo                 | same       | A photo of a phone turns as its file says.                                                                                                                                                                       |

## Templates

| Web behavior                                             | State | Note                |
| -------------------------------------------------------- | ----- | ------------------- |
| Gallery by field, split view, field select, Preview with | same  |                     |
| Use the template: new résumé or an open one              | same  |                     |
| Narrow window: the preview in a drawer                   | same  | See Narrow windows. |

## Narrow windows

The smallest window is 900 px wide, so only the web's `lg` (1024) and `xl` (1280) widths count.

| Web behavior                                                                                               | State     | Note                                                                                                                                                                                                          |
| ---------------------------------------------------------------------------------------------------------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Below 1024: a template opens in a drawer over the gallery                                                  | same      |                                                                                                                                                                                                               |
| Below 1024: the create sheet takes the whole width, with a carousel, dots, and the large pages in a drawer | same      | The arrow keys move the carousel too.                                                                                                                                                                         |
| Below 1024: the profile and the preferences are a drawer                                                   | same      | They have no close button, as on the web: Escape, a click beside it, or a drag closes them.                                                                                                                   |
| The close button of a sheet at the right                                                                   | different | It stands a little to the left, and every sheet begins under the buttons of the window, so that its x is never under the x of the window. Where the window has no such strip, it keeps the corner of the web. |
| Below 1280: no side panel; an Edit button opens the forms in a sheet                                       | same      | A readiness check opens the sheet at its form. It does not put the caret in the field.                                                                                                                        |
| A drag closes a drawer                                                                                     | same      | From the upper part of the drawer, by its way or its speed.                                                                                                                                                   |
| A drag moves the carousel                                                                                  | same      | It ends on the nearest page, or on the next one after a throw.                                                                                                                                                |
| A drawer and a sheet slide in and out                                                                      | same      |                                                                                                                                                                                                               |

## Job tracker

| Web behavior                                                                             | State      | Note                                                                                                                                   |
| ---------------------------------------------------------------------------------------- | ---------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| List of the active profile, newest change first, with search and stage filter            | same       |                                                                                                                                        |
| Card: role, company, résumé sent, stage and its age, links to the posting and the portal | same       |                                                                                                                                        |
| Icon of the company website                                                              | different  | The initial shows. The app makes no request for an icon.                                                                               |
| Sheet: stage, details, match, notes, with the same limits and messages                   | same       | The hint of the German notes ends in "…", because a long field keeps 10 px free at its right.                                          |
| A field at its longest text                                                              | same       | Only what comes in gets shorter. The old text, the caret, and the undo steps stay. One rule for every field with a limit (`limit.rs`). |
| Saves 1.5 seconds after a change and on close, once it has a role and a company          | same       |                                                                                                                                        |
| Close with a link that is no web address                                                 | different  | The web app loses the whole edit without a word. Here only the link is lost, and a note says so.                                       |
| Delete, with an undo for 10 seconds                                                      | same       |                                                                                                                                        |
| Change from another window: a note, and the stored copy stays                            | same       |                                                                                                                                        |
| Keyword match, worked out again on each change and never stored                          | same       | The ring does not count up.                                                                                                            |
| Application with a stage from a newer version                                            | different  | It stays in the file, and a notice counts it. The web app has no newer stage to read.                                                  |
| The open application, the search, and the stage in the address                           | not needed | The app has no address bar.                                                                                                            |

## Help

| Web behavior                                                           | State      | Note                                                                                                                                                                                                                                                                                  |
| ---------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tours of the library, the templates, and the editor                    | different  | Each starts once by itself, as on the web, but waits for a quiet page: nobody types, holds a row, has a menu open, or looks at another window. A person who makes the window narrow and comes back from another program can get the narrow tour once. A card never leaves the window. |
| Tour of the profiles page                                              | not needed | The app has no such page.                                                                                                                                                                                                                                                             |
| "Guide" in the sidebar starts the tour of the page                     | different  | On the tracker it goes to the library first, and the tour starts there. The web starts that tour over the tracker, where nothing of it shows.                                                                                                                                         |
| The words of the tours                                                 | different  | They say device where the web says browser.                                                                                                                                                                                                                                           |
| The arrow from the card to its target, and the moves between two steps | same       | The light and the card travel as one (`MOTION.md`).                                                                                                                                                                                                                                   |
| Guides, the articles at /guide                                         | not needed | They are pages of the site, as on the web. The web app itself links to none of them.                                                                                                                                                                                                  |
| Feedback flow                                                          | different  | See Frame.                                                                                                                                                                                                                                                                            |

## A graphics reset

Windows can take the graphics device away: a driver update, sleep, or a game. This is what the source
of gpui 0.3.0 does then. We did not cause a reset to test it.

- It waits, makes the device again, and draws each window again. It tries five times.
- If the fifth try fails, gpui panics and the app ends. The panic hook (`rescue.rs`) first writes the
  changes of the open résumé that wait for the autosave. A test covers that write, not the reset.
- What is lost then: the last 1.5 seconds in a profile or in an application, and a text with an error in
  the code mode.

## The end of the Windows session

A browser asks before it closes a page with unsaved work. GPUI hears of a sign out, a restart, or a
shutdown only when Windows already ends the app, so the desktop app saves one last time and asks nothing.
It waits 2 seconds at most. Work that cannot be saved then, such as code with an error, is lost, and the
last good file stays.

## Cover letters

| Web behavior                                                                         | State     | Note                                                                                                                                                                                                  |
| ------------------------------------------------------------------------------------ | --------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Document menu: open, new, duplicate for another company, rename, delete with an undo | same      |                                                                                                                                                                                                       |
| A letter that is gone, or that cannot be read                                        | different | A note says so, and the résumé stays. The web shows a page for it, because its address can name such a letter.                                                                                        |
| Form: recipient, date with a calendar, text with its length and ideas                | same      |                                                                                                                                                                                                       |
| Edit on the page: optional lines, a placeholder that is selected whole by a click    | same      | The differences of the page editor count here too.                                                                                                                                                    |
| Undo of a letter, its autosave, and the questions before it goes away                | same      |                                                                                                                                                                                                       |
| Section spacing and title size are off on a letter                                   | same      |                                                                                                                                                                                                       |
| Download of the letter, the résumé, or both, as PDF, .docx, or .txt                  | different | Both ask once for a folder. Two files go there and replace nothing.                                                                                                                                   |
| The question about placeholders before a download                                    | same      |                                                                                                                                                                                                       |
| PDF of a letter                                                                      | different | Of 246 letters, 39 break a line later than the PDF of the web, which is one pixel narrower than its own page. One Chinese header in Segar differs too. The text and the number of pages are the same. |
| The letter of a job in the tracker: link, open, write one                            | same      | If the application cannot be saved, the sheet stays open. The web opens the letter.                                                                                                                   |
| The count of letters in the library                                                  | same      |                                                                                                                                                                                                       |
| The notice of a résumé that another window edits                                     | same      | It says résumé over a letter too, as on the web.                                                                                                                                                      |
| "Guide" is off while a letter shows                                                  | different | The web means to turn it off, but the button there still works and starts the tour of the library.                                                                                                    |
| Backup of version 4, which holds the letters                                         | same      |                                                                                                                                                                                                       |
| Delete a résumé with its letters, and undo                                           | same      | The question says how many letters go too.                                                                                                                                                            |
| Fixed headings of the core sections, in each file and in the code mode               | same      | A test compares the text with the web code.                                                                                                                                                           |

## Look, still open

`MOTION.md` lists each page change and interaction with its motion.

- Dialogs: the page behind is not blurred, because the window cannot do it. It is 38 percent
  darker instead of 32. In the dark theme the thin light line at the top of the card is missing.
  Behind a sheet or a drawer it is 12 percent darker instead of 10.
- A list of choices opens under its button. The web opens it over the button.
- In the smallest window, the calendar of a letter covers the lower edge of its field. The web
  opens it beside the form there.
- The focus ring can stay on Workspace after a move to Browse Template.
- Focus by keyboard: a red button has the blue ring, where the web has a red one. A
  card that is a choice has the ring of a button, which is a little stronger.
- Tooltips have no arrow. Fields and selects have no shadow.
- The page on the screen follows the PDF, as everywhere in the desktop app. So a bullet stands
  3 px nearer to its text than on the web's screen, and the text column is 2 px wider.
