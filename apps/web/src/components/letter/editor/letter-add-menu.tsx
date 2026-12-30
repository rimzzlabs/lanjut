import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { Button } from "@lanjut/ui/components/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@lanjut/ui/components/dropdown-menu";
import { CopyIcon, FilePlusIcon, PlusIcon } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useLetterActions } from "@/hooks/use-letter-actions";

/** Another letter for the same résumé: from nothing, or from this one. */
export function LetterAddMenu(props: { letter: ResolvedLetter }) {
  const { id, resumeId, recipient } = props.letter;
  const t = useTranslations("letter");
  const { write, duplicate } = useLetterActions();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger render={<Button size="sm" variant="outline" />}>
        <PlusIcon data-icon="inline-start" />
        <span className="max-sm:sr-only">{t("editor.add")}</span>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-72">
        <DropdownMenuGroup>
          <AddItem
            icon={<FilePlusIcon />}
            title={t("new.action")}
            hint={t("new.hint")}
            onSelect={() => void write(resumeId)}
          />
          <AddItem
            icon={<CopyIcon />}
            title={t("duplicate.action")}
            hint={t("duplicate.hint")}
            onSelect={() => void duplicate({ id, company: recipient.company })}
          />
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function AddItem(props: {
  icon: ReactNode;
  title: string;
  hint: string;
  onSelect: () => void;
}) {
  return (
    <DropdownMenuItem className="items-start" onClick={props.onSelect}>
      {props.icon}
      <span className="flex flex-col gap-0.5">
        <span className="font-medium">{props.title}</span>
        <span className="text-xs text-muted-foreground">{props.hint}</span>
      </span>
    </DropdownMenuItem>
  );
}
