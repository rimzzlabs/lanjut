import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import { Separator } from "@lanjut/ui/components/separator";
import { A } from "@mobily/ts-belt";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useProfileStore } from "@/lib/store";
import { ProfileMenuSelectionBar } from "./profile-menu-selection-bar";
import { ProfileMenuSwitchItem } from "./profile-menu-switch-item";

/** Rows that show before the list scrolls. Each row is `h-12`. */
const VISIBLE_ROWS = 5;

interface ProfileMenuSwitchProps {
  onDone: () => void;
  /** Asks to delete the chosen profiles. */
  onDelete: (ids: ReadonlyArray<string>) => void;
  /** Asks to export the chosen profiles as one backup file. */
  onExport: (ids: ReadonlyArray<string>) => void;
}

/**
 * Every profile but the active one. Choosing one makes it the active profile,
 * and its avatar selects it instead, as in a mail inbox, for a delete of
 * several at once: an export or a delete. Past five rows the list scrolls. With no other profile it
 * shows nothing.
 */
export function ProfileMenuSwitch(props: ProfileMenuSwitchProps) {
  const t = useTranslations("profile");
  const profiles = useProfileStore((state) => state.profiles);
  const activeId = useProfileStore((state) => state.activeId);
  const others = A.reject(profiles, (profile) => profile.id === activeId);
  const [picked, setPicked] = useState<ReadonlyArray<string>>([]);
  // A profile gone from the list, such as one just deleted, is no longer picked.
  const selected = A.filter(picked, (id) =>
    A.some(others, (profile) => profile.id === id),
  );
  const selecting = !A.isEmpty(selected);
  const scrolls = A.length(others) > VISIBLE_ROWS;

  function toggle(id: string) {
    setPicked(
      A.includes(selected, id)
        ? A.reject(selected, (item) => item === id)
        : A.append(selected, id),
    );
  }

  if (A.isEmpty(others)) return null;
  return (
    <>
      <Separator />
      <div className="flex flex-col gap-1 p-1.5">
        {selecting ? (
          <ProfileMenuSelectionBar
            count={A.length(selected)}
            onClear={() => setPicked([])}
            onExport={() => props.onExport(selected)}
            onDelete={() => props.onDelete(selected)}
          />
        ) : (
          <h3 className="flex h-8 items-center px-2.5 text-xs font-medium text-muted-foreground">
            {t("switchTo")}
          </h3>
        )}
        <ScrollArea className={scrolls ? "h-60" : undefined}>
          <ul className="flex flex-col">
            {others.map((profile) => (
              <ProfileMenuSwitchItem
                key={profile.id}
                profile={profile}
                selected={A.includes(selected, profile.id)}
                selecting={selecting}
                onToggle={() => toggle(profile.id)}
                onDone={props.onDone}
              />
            ))}
          </ul>
        </ScrollArea>
      </div>
    </>
  );
}
