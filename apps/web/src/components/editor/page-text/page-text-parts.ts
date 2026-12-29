import { PageFieldPicker } from "./page-field-picker";
import { PageTextEditor } from "./page-text-editor";

/** What the page needs once a person edits it. It loads as one piece. */
export const PAGE_TEXT_PARTS = {
  Session: PageTextEditor,
  Panel: PageFieldPicker,
};
