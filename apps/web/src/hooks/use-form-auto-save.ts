import { useEffect, useRef } from "react";
import type { FieldValues, UseFormReturn } from "react-hook-form";

/** The pause after the last change before an auto-save runs. */
export const AUTO_SAVE_DELAY = 1500;

interface FormAutoSaveParams<T extends FieldValues> {
  form: UseFormReturn<T>;
  /** Validates and saves the form, as its submit does. */
  submit: () => Promise<void>;
  /** Save a pause after each change, and once more on unmount. */
  autoSave: boolean;
  /** False holds the auto-save until it turns true and the person edits again. */
  canAutoSave?: () => boolean;
  /** Called on unmount with the typed values, valid or not, while unsaved. */
  onLeave?: (values: T) => void;
}

/**
 * When a form saves without a button: the profile and the job tracker. `markSaved` and
 * `markUnsaved` keep the record of unsaved changes true around a submit.
 */
export function useFormAutoSave<T extends FieldValues>(
  params: FormAutoSaveParams<T>,
) {
  const { form, autoSave } = params;
  const latest = useRef(params);
  const changed = useRef(false);
  const queue = useRef<Promise<void>>(Promise.resolve());

  useEffect(() => {
    latest.current = params;
  });

  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;

    // Saves run one at a time, so a write always expects the revision the one
    // before it wrote.
    function save() {
      queue.current = queue.current.then(() => latest.current.submit());
    }

    const subscription = form.watch((_values, info) => {
      // A reset reports no field. Only a person's edit counts.
      if (info.name === undefined) return;
      changed.current = true;
      if (!autoSave) return;
      clearTimeout(timer);
      timer = setTimeout(() => {
        timer = undefined;
        if (latest.current.canAutoSave?.() === false) return;
        save();
      }, AUTO_SAVE_DELAY);
    });

    return () => {
      subscription.unsubscribe();
      clearTimeout(timer);
      if (!changed.current) return;
      if (autoSave) save();
      // Typed and then cleared back to the start is no change to keep.
      if (form.formState.isDirty) latest.current.onLeave?.(form.getValues());
    };
  }, [form, autoSave]);

  return {
    /** Save now, as the pause after a change would. Resolves after the save. */
    saveNow: () => {
      queue.current = queue.current.then(() => latest.current.submit());
      return queue.current;
    },
    markSaved: () => {
      changed.current = false;
    },
    markUnsaved: () => {
      changed.current = true;
    },
  };
}
