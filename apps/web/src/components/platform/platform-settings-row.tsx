import type { Icon } from "@phosphor-icons/react";
import type { ReactNode } from "react";

interface PlatformSettingsRowProps {
  icon: Icon;
  label: string;
  children: ReactNode;
}

/** One setting in the settings popover: its icon and name, then its control. */
export function PlatformSettingsRow(props: PlatformSettingsRowProps) {
  const RowIcon = props.icon;

  return (
    <div className="flex h-9 items-center gap-2 px-2.5 text-sm">
      <RowIcon className="size-4 shrink-0 text-muted-foreground" />
      <span className="flex-1">{props.label}</span>
      {props.children}
    </div>
  );
}
