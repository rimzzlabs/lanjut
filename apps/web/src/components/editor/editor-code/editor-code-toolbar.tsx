import { EditorFormatSelect } from "./editor-format-select";
import { EditorViewSwitch } from "./editor-view-switch";

/** The bar above the code. The active tab joins it, so both are on `card`. */
export function EditorCodeToolbar() {
  return (
    <div className="flex h-12 items-center gap-2 border-b bg-card px-4 md:px-6">
      <EditorViewSwitch />
      <div className="ml-auto">
        <EditorFormatSelect />
      </div>
    </div>
  );
}
