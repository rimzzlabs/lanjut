# Motion

Each page change and each interaction of the desktop app, and how it moves. A
row says "done" only when frame pictures of the hidden window were looked at.

## Rules

- All motion runs on the named springs of `crates/app/src/motion.rs`: `MARK`
  (520/42) and `PILL` (500/40) from the web app, `PAGE`, `PAPER`, and `ENTRANCE`.
  A screen never has a duration of its own.
- `Moving` (`moving.rs`) holds a value that keeps its place and its speed when its
  target changes, so each motion turns around in the middle.
- A click, a key, and the wheel work at once, also during a motion.
- With reduced motion, things fade and do not travel.
- Nothing draws at rest. The smoke test waits until no more frames are asked for,
  and fails when that never happens.

## The window

| What                   | Motion                                                                                                                                                                                                                                                                                                                                                                      | State |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| Start                  | The tile, the two shapes, the letters of the name, and the tagline come in over a blue light. Once the files are read, they go to the sidebar as one group from where they are, and the page builds itself around them in half a second. On Linux, the three come in completely and rest for a moment first, so the splash is there for 1.2 seconds (`Pace` in `splash.rs`) | done  |
| Start that fails       | The mark moves up, and the reason and the two buttons come in                                                                                                                                                                                                                                                                                                               | done  |
| Click or key at start  | Goes to the end at once                                                                                                                                                                                                                                                                                                                                                     | done  |
| Light and dark         | The grounds go over to the other theme. The words change half way, so that they can be read in every frame                                                                                                                                                                                                                                                                  | done  |
| Blocks of the document | A block glides to its new place, a new one fades in and rises 8 px, one that goes fades out and sinks. Order, hide and show, add and delete, undo, the code. Typing and sliders move nothing                                                                                                                                                                                | done  |
| Look of the document   | The pages in the old and the new template, font, or color fade over. Changes less than 300 ms apart are there at once                                                                                                                                                                                                                                                       | done  |
| A page more or less    | It fades, and gives its room back as it goes                                                                                                                                                                                                                                                                                                                                | done  |
| UI size                | The page fades in at its new size                                                                                                                                                                                                                                                                                                                                           | done  |
| Language               | The new words fade in                                                                                                                                                                                                                                                                                                                                                       | done  |
| Mouse wheel            | Steps glide, add up, and turn around. A touchpad stays direct                                                                                                                                                                                                                                                                                                               | done  |
| Scrollbars             | They fade in with the wheel, and fade out after 2 seconds at rest                                                                                                                                                                                                                                                                                                           | done  |
| Sidebar mark           | Slides to the new page                                                                                                                                                                                                                                                                                                                                                      | done  |
| Sidebar fold           | The width goes to the new size, the names fade, and it turns around in the middle                                                                                                                                                                                                                                                                                           | done  |

## Pages

| What                              | Motion                                                                   | State |
| --------------------------------- | ------------------------------------------------------------------------ | ----- |
| Between pages of the sidebar      | The old page leaves and the new one comes, in sidebar order              | done  |
| Grid card to editor, and back     | The page of the card becomes the page on the desk                        | done  |
| List row to editor, and back      | The same, from the small page of the row                                 | done  |
| Card out of view, on the way back | The library first scrolls to the card, at once                           | done  |
| Card that is gone                 | The page change without the sheet                                        | done  |
| Create sheet to the new résumé    | The page of the sheet becomes the page on the desk                       | done  |
| Template tile to preview and back | The page of the tile becomes the first page of the preview               | done  |
| Another résumé tab                | The new pages and the panel fade in                                      | done  |
| Tab opens, closes, or moves       | The other tabs and the "+" glide to their places, and a new tab fades in | done  |
| Name of a tab                     | The line under it fades in. The tab grows with the letters at once       | done  |
| Panel tabs                        | The line slides, and the content comes from its side                     | done  |
| Form and Code                     | The pill slides, and the new view fades in                               | done  |
| Grid and list                     | The new view fades in and rises                                          | done  |

## Cover letters

| What                                 | Motion                                                                                    | State |
| ------------------------------------ | ----------------------------------------------------------------------------------------- | ----- |
| Résumé to letter, and back           | The paper stays. The new text on it, the panel, and the name in the document menu fade in | done  |
| One letter to another                | The same                                                                                  | done  |
| Document menu                        | As each menu                                                                              | done  |
| Calendar of the date                 | `POP`, as a menu, in and out. Another month fades in                                      | done  |
| Hints for the recipient on the page  | They fade in as the pointer comes to the block, and out as it goes                        | done  |
| What to download                     | The new form fades in                                                                     | done  |
| Question about placeholders          | As each dialog                                                                            | done  |
| "Write one" to "Open" in the tracker | The new button fades in                                                                   | done  |

## The tour

| What                | Motion                                                                                   | State |
| ------------------- | ---------------------------------------------------------------------------------------- | ----- |
| Start               | The light closes in from the whole window, then the card comes in                        | done  |
| Next and back       | Light, card, and arrow travel as one, and the words fade over                            | done  |
| Fast presses        | Turn to the newest step from where the light is                                          | done  |
| Step on another tab | The light waits for the layout, then goes to the final place                             | done  |
| End                 | The light opens to the whole window, and the page works at once                          | done  |
| Resize              | The light follows at once                                                                | done  |
| Target out of view  | The page glides to its top, and the light follows. A scroll of the person ends the glide | done  |

## Interactions

| What                                                     | Motion                                                                                                                                                   | State |
| -------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| Segmented pills, tracker tabs, stage stepper             | The mark slides                                                                                                                                          | done  |
| Menus and popovers                                       | A fade and a short slide in 150 ms, and back out. The shadow follows the fade                                                                            | done  |
| Sheets from the right                                    | `PAPER`, a short way and a fade, with the backdrop; turns around in the middle                                                                           | done  |
| Drawers from below                                       | `PAPER`, the full height, with the backdrop; a drag pulls one down and a throw closes it                                                                 | done  |
| Feedback form over the page                              | The sheet or the drawer above, also over the create sheet, which stays                                                                                   | done  |
| Dialogs                                                  | They fade in and rise by 16 px in 280 ms, and go in 170 ms. The backdrop is one for all of them, and stays when the next one comes                       | done  |
| Hover, press, and release                                | Buttons, rows, tabs, and cards: the color fades. A press moves a button 1 px down                                                                        | done  |
| Switches, checkboxes, and sliders                        | A switch slides and a check fades, as the component library moves them. The ring of a slider grows out of its thumb, and its number fades                | done  |
| Side panel that shows an entry or a check                | The panel glides to it                                                                                                                                   | done  |
| Edges of the sidebar and the side panel                  | They stay under the pointer while the button is down, and Escape takes them back. A key moves an edge at once, as on the web                             | done  |
| Path in the page bar                                     | The color of the text fades, with no ground                                                                                                              | done  |
| Grip of a section                                        | It takes the place of the icon in 120 ms, while the pointer is on the head of the row or the keyboard is on the grip                                     | done  |
| Toasts                                                   | Rise from below on `ENTRANCE` and fade in. Older ones go back and get smaller. Under the pointer they spread, and the time stands still                  | done  |
| Toasts that leave                                        | Down with a fade, or on with the swipe of the pointer. The others move up. They turn around in the middle                                                | done  |
| The ring of an undo                                      | It runs down, about 20 times a second. It is the only thing that draws while a toast rests                                                               | done  |
| Tooltips                                                 | They fade in and rise by 4 px, as the component library moves them. They go at once                                                                      | done  |
| Accordions of the sections                               | The height opens and closes, the caret turns, and it turns around in the middle                                                                          | done  |
| Cards and rows that come, go, or move                    | They glide to their places, and new ones fade in. A deleted résumé fades after its question is away, and then the others glide. Another one goes at once | done  |
| Drag of a tab                                            | The tab itself moves, sideways only and never out of its row. The others make room, a long row goes on by itself, and it glides home                     | done  |
| Drag of a section, a skill, a language, or a certificate | The row itself moves, up and down only and never out of its list. It glides home. A section goes by its whole head                                       | done  |
| Save state in a tab                                      | The spinner, the check, and the warning fade in and grow a little into their place                                                                       | done  |
| What is wrong with a field                               | The line opens under the field with a fade, and closes when it is right again. What is below moves along                                                 | done  |
| Empty pages, and a search with no match                  | The words fade in, after the last card is away                                                                                                           | done  |
| Deleted application                                      | Its card fades in its place, then the others glide                                                                                                       | done  |
| A file to import: its place, reading, ready              | Each fades in, and the height goes on from the one before                                                                                                | done  |
| Pages of the create sheet in a narrow window             | They follow the pointer, slower past the ends, and `PAPER` brings the nearest one, or the next one after a throw, to the middle                          | done  |
| Progress of an export                                    | None: the file is there in 8 to 25 ms, and a sign would only flicker. The note at the end comes in as each toast                                         | done  |

## What GPUI cannot do here

- An element has no scale. A toast behind another one gets narrower and lower,
  and its text, which is hidden then, keeps its size. The library fades behind a page that flies and does
  not shrink back.
- A page in flight is a picture, and its letters have gray edges. The letters of
  the real page have the colored edges of ClearType. The picture therefore fades
  from the page at the end, for about 60 ms.
- The web has no zoom of the desk, so there is none to move.
