import type { Resume } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import { useEffect, useEffectEvent } from "react";
import type {
  FieldValues,
  Path,
  PathValue,
  UseFormReturn,
} from "react-hook-form";
import { entryIndex, type PageTextAddress } from "@/lib/page-text";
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
  /** What the form holds at that path after the edit. The edit's value by default. */
  formValue?: (edit: PageTextEdit, values: T) => unknown;
}

/** The form's field for a text of an entry, in a form that lists entries. */
export function entryPath<T extends FieldValues>(
  list: string,
  items: ReadonlyArray<{ entryId: string }>,
  address: PageTextAddress,
): O.Option<Path<T>> {
  if (address.kind !== "entry") return O.None;
  return O.map(
    entryIndex(items, address),
    (index) => `${list}.${index}.${address.field}` as Path<T>,
  );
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

  const heldValue = useEffectEvent((edit: PageTextEdit) =>
    params.formValue ? params.formValue(edit, form.getValues()) : edit.value,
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
      form.setValue(path, heldValue(edit) as PathValue<T, Path<T>>);
      following = false;
    });
    return () => {
      subscription.unsubscribe();
      unfollow();
    };
  }, [form]);
}
