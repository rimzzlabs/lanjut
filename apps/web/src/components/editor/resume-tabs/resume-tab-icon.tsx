import { Spinner } from "@lanjut/ui/components/spinner";
import { CheckIcon, FileTextIcon, WarningIcon } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import {
  type SaveStatus,
  useResumeStore,
  useSaveStatusStore,
} from "@/lib/store";

const SIZE = "size-4 shrink-0";

/**
 * The document icon of a tab. For the open résumé it also shows the save
 * state: a spinner from an edit until its write lands, then a check for a
 * moment, or a warning when the write did not land. The navbar then says what
 * to do (`EditorSaveStatus`).
 */
export function ResumeTabIcon(props: { id: string }) {
  const isOpen = useResumeStore((state) => state.open?.id === props.id);
  const status = useSaveStatusStore((state) => state.status);
  const justSaved = useSaveStatusStore((state) => state.justSaved);

  return (
    <SaveStateIcon
      status={isOpen ? status : "saved"}
      justSaved={isOpen && justSaved}
    >
      <FileTextIcon aria-hidden className={SIZE} />
    </SaveStateIcon>
  );
}

interface SaveStateIconProps {
  status: SaveStatus;
  justSaved: boolean;
  /** The icon at rest. */
  children: ReactNode;
}

/** The icon of an open document, and the state of its last save. */
export function SaveStateIcon(props: SaveStateIconProps) {
  const { status, justSaved } = props;

  if (justSaved) {
    return (
      <CheckIcon
        aria-hidden
        weight="bold"
        className={`${SIZE} animate-in fade-in-0 zoom-in-75 duration-(--motion-2) motion-reduce:animate-none`}
      />
    );
  }
  if (status === "saved") return props.children;
  if (status === "saving") return <Spinner aria-hidden className={SIZE} />;
  return (
    <WarningIcon
      aria-hidden
      weight="fill"
      className={`${SIZE} text-destructive`}
    />
  );
}
