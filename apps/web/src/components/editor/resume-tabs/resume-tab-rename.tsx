import { Input } from "@lanjut/ui/components/input";
import { cn } from "@lanjut/ui/lib/utils";
import { FileTextIcon } from "@phosphor-icons/react";
import {
  type FocusEvent,
  type KeyboardEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { toast } from "sonner";
import { useTranslations } from "use-intl";
import { useValidationTranslator } from "@/hooks/use-validation-translator";
import {
  createResumeTitleSchema,
  RESUME_TITLE_MAX_LENGTH,
} from "@/lib/forms/resume";
import { renameStep } from "@/lib/rename-title";
import { renameTab } from "@/lib/store/resume-tab-changes";

/** Safari ends a composition before the Enter that ended it, with this code. */
const IME_KEY_CODE = 229;

interface ResumeTabRenameProps {
  id: string;
  title: string;
  active: boolean;
  onEnd: (byKeyboard: boolean) => void;
}

/**
 * The title of a tab as a text field, in the link's place. The old title and
 * the typed one lie under the field, unseen, so the tab keeps its width when
 * the field opens and grows with a longer name.
 */
export function ResumeTabRename(props: ResumeTabRenameProps) {
  const { id, title, active } = props;
  const t = useTranslations("editor.resumeTabs");
  const tr = useTranslations("forms.rename");
  const tv = useValidationTranslator();
  const field = useRef<HTMLInputElement>(null);
  const ended = useRef(false);
  const [text, setText] = useState(title);
  const [invalid, setInvalid] = useState(false);

  // The focus belongs to the browser.
  useEffect(() => {
    field.current?.focus();
    field.current?.select();
  }, []);

  function end(byKeyboard: boolean) {
    ended.current = true;
    props.onEnd(byKeyboard);
  }

  async function save(byKeyboard: boolean) {
    if (ended.current) return;
    const schema = createResumeTitleSchema(tv);
    const step = renameStep({ text, current: title, schema });
    if (step.kind === "invalid") {
      toast.error(step.message, { id: `rename-${id}` });
      setInvalid(true);
      if (!byKeyboard) end(false);
      return;
    }
    ended.current = true;
    if (step.kind === "rename" && !(await renameTab(id, step.title))) {
      toast.error(t("renameFailed"), { id: `rename-${id}` });
    }
    props.onEnd(byKeyboard);
  }

  // The keys act on the field only, not on the tab or the page.
  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    event.stopPropagation();
    if (event.nativeEvent.isComposing || event.keyCode === IME_KEY_CODE) return;
    if (event.key === "Enter") {
      event.preventDefault();
      void save(true);
    }
    if (event.key === "Escape") {
      event.preventDefault();
      end(true);
    }
  }

  // A window that loses the focus blurs the field too, but keeps it active.
  function onBlur(event: FocusEvent<HTMLInputElement>) {
    if (document.activeElement === event.currentTarget) return;
    void save(false);
  }

  return (
    <div className="relative flex h-full min-w-0 flex-1 items-center gap-2 pr-8 pl-3 text-sm font-medium">
      <FileTextIcon
        aria-hidden
        className={cn("size-4 shrink-0", active && "text-primary-ink")}
      />
      <span className="relative grid min-w-0">
        <ResumeTabRenameSizer text={title} />
        <ResumeTabRenameSizer text={text} />
        <Input
          ref={field}
          value={text}
          maxLength={RESUME_TITLE_MAX_LENGTH}
          aria-label={tr("label")}
          aria-invalid={invalid}
          autoComplete="off"
          enterKeyHint="done"
          className="absolute top-1/2 -left-1 h-6 w-[calc(100%+0.5rem)] -translate-y-1/2 rounded-sm bg-card px-1 py-0 text-sm font-medium text-foreground select-text focus-visible:ring-1"
          onChange={(event) => {
            setText(event.target.value);
            setInvalid(false);
          }}
          onKeyDown={onKeyDown}
          onBlur={onBlur}
        />
      </span>
    </div>
  );
}

function ResumeTabRenameSizer(props: { text: string }) {
  return (
    <span
      aria-hidden
      className="invisible col-start-1 row-start-1 min-w-0 overflow-hidden whitespace-pre"
    >
      {props.text}
    </span>
  );
}
