import type { Resume } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import { useEffect, useEffectEvent } from "react";
import type {
  FieldValues,
  Path,
  PathValue,
  UseFormReturn,
} from "react-hook-form";
import type { PageTextAddress } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import {
  type PageTextEdit,
  usePageTextStore,
} from "@/lib/store/page-text-store";

interface SectionFormSyncParams<T extends FieldValues> {
  form: UseFormReturn<T>;
  write: (resume: Resume, values: T) => Resume;
  /** The form's field that shows a text of the résumé page, if one does. */
  pathOf: (address: PageTextAddress, values: T) => O.Option<Path<T>>;
}

/**
 * Keeps a section form and the store in step. The form owns its values, so
 * every change of the form, adding and removing entries included, writes the
 * whole section to the store. Reading `getValues` inside the callback avoids
 * stale values. The one change that comes from outside is an edit on the
 * résumé page: the form takes the new text over and writes nothing, so its
 * next write does not bring the old text back.
 */
export function useSectionFormSync<T extends FieldValues>(
  params: SectionFormSyncParams<T>,
): void {
  const { form } = params;
  const write = useEffectEvent(() => {
    useResumeStore
      .getState()
      .updateOpen((resume) => params.write(resume, form.getValues()));
  });
  const pathOf = useEffectEvent((edit: PageTextEdit) =>
    params.pathOf(edit.address, form.getValues()),
  );

  useEffect(() => {
    let following = false;
    const subscription = form.watch(() => {
      if (!following) write();
    });
    const unfollow = usePageTextStore.subscribe((state) => {
      const { edit } = state;
      if (!edit) return;
      const path = pathOf(edit);
      if (O.isNone(path)) return;
      following = true;
      form.setValue(path, edit.value as PathValue<T, Path<T>>);
      following = false;
    });
    return () => {
      subscription.unsubscribe();
      unfollow();
    };
  }, [form]);
}
