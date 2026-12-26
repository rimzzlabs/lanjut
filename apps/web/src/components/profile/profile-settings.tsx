import {
  Drawer,
  DrawerContent,
  DrawerDescription,
  DrawerHeader,
  DrawerTitle,
} from "@lanjut/ui/components/drawer";
import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@lanjut/ui/components/sheet";
import { useTranslations } from "use-intl";
import { MEDIA_LG, useMediaQuery } from "@/hooks/use-media-query";
import {
  type ProfileSettingsSection,
  useProfileSettingsStore,
} from "@/lib/store";
import { ProfileSettingsBody } from "./profile-settings-body";

// Each section draws its own heading, so the surface's title and description
// are for screen readers.
const TITLE_KEYS: Record<ProfileSettingsSection, string> = {
  profile: "profileSection",
  new: "newTitle",
  preferences: "preferences",
  assistant: "assistant.title",
};

const DESCRIPTION_KEYS: Record<ProfileSettingsSection, string> = {
  profile: "profileDescription",
  new: "newDescription",
  preferences: "preferencesDescription",
  assistant: "assistant.description",
};

/**
 * One thing at a time: the active profile, a new profile, the preferences, or
 * (desktop app only) the AI assistant. From `lg` it is a sheet, below `lg` a drawer.
 */
export function ProfileSettings() {
  const t = useTranslations("profile");
  const wide = useMediaQuery(MEDIA_LG);
  const open = useProfileSettingsStore((state) => state.open);
  const section = useProfileSettingsStore((state) => state.section);
  const setOpen = useProfileSettingsStore((state) => state.setOpen);

  if (wide) {
    return (
      <Sheet open={open} onOpenChange={setOpen}>
        <SheetContent className="gap-0 p-0 data-[side=right]:w-full data-[side=right]:sm:max-w-none lg:data-[side=right]:w-[min(44rem,94vw)]">
          <SheetHeader className="sr-only">
            <SheetTitle>{t(TITLE_KEYS[section])}</SheetTitle>
            <SheetDescription>{t(DESCRIPTION_KEYS[section])}</SheetDescription>
          </SheetHeader>
          <ScrollArea className="min-h-0 flex-1">
            <div className="mx-auto max-w-2xl p-8 pt-12">
              <ProfileSettingsBody section={section} />
            </div>
          </ScrollArea>
        </SheetContent>
      </Sheet>
    );
  }

  return (
    <Drawer showSwipeHandle open={open} onOpenChange={setOpen}>
      <DrawerContent className="h-[calc(100dvh-3rem)]">
        <DrawerHeader className="sr-only">
          <DrawerTitle>{t(TITLE_KEYS[section])}</DrawerTitle>
          <DrawerDescription>{t(DESCRIPTION_KEYS[section])}</DrawerDescription>
        </DrawerHeader>
        <ScrollArea className="min-h-0 flex-1">
          <div className="p-4 pb-8">
            <ProfileSettingsBody section={section} />
          </div>
        </ScrollArea>
      </DrawerContent>
    </Drawer>
  );
}
