import type { ResumeIndexEntry } from "@lanjut/resume";
import { A, O, pipe } from "@mobily/ts-belt";
import { useMemo } from "react";
import { useEditorId } from "@/hooks/use-editor-id";
import { useProfileLibraryReady } from "@/hooks/use-profile-resumes";
import { type TabIds, visibleTabs } from "@/lib/resume-tabs";
import {
  selectActiveProfile,
  useProfileStore,
  useResumeStore,
  useResumeTabsStore,
} from "@/lib/store";

interface ResumeTabs {
  /** False until the library and the profiles load, so no tab shows and then goes. */
  ready: boolean;
  ids: TabIds;
  activeId: string | undefined;
}

export function useResumeTabs(): ResumeTabs {
  const ready = useProfileLibraryReady();
  const activeId = useEditorId();
  const ids = useResumeTabsStore((state) => state.ids);
  const index = useResumeStore((state) => state.index);
  const openId = useResumeStore((state) => state.open?.id);
  const profiles = useProfileStore((state) => state.profiles);
  const activeProfileId = useProfileStore(
    (state) => selectActiveProfile(state).id,
  );

  const shown = useMemo(
    () =>
      visibleTabs({
        ids,
        index,
        profiles,
        activeProfileId,
        editorId: activeId,
        openId,
      }),
    [ids, index, profiles, activeProfileId, activeId, openId],
  );

  return { ready, ids: shown, activeId };
}

interface TitleSource {
  open: { id: string; title: string } | null;
  index: ReadonlyArray<ResumeIndexEntry>;
}

function titleOf(state: TitleSource, id: string): string {
  if (state.open?.id === id) return state.open.title;
  return pipe(
    A.find(state.index, (entry) => entry.id === id),
    O.mapWithDefault("", (entry) => entry.title),
  );
}

/** The title of a résumé now, read outside React. */
export function readResumeTitle(id: string): string {
  return titleOf(useResumeStore.getState(), id);
}

/** The title of a résumé, live as the person renames it. */
export function useResumeTitle(id: string): string {
  return useResumeStore((state) => titleOf(state, id));
}
