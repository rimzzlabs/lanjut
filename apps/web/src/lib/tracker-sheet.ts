import type { Application } from "@lanjut/resume";
import { A, O } from "@mobily/ts-belt";

/** The selection that opens the form for an application not saved yet. */
export const NEW_APPLICATION = "new";

interface SheetParams {
  applications: ReadonlyArray<Application>;
  /** The `application` param: an id, `new`, or empty when nothing is open. */
  selection: string;
  /** The application that this sheet made, or empty. */
  createdId: string;
}

interface SheetState {
  open: boolean;
  /** The saved application, None for one that is still new. */
  application: O.Option<Application>;
  /** Names the form. It stays when a new application gets its id. */
  formKey: string;
}

/**
 * What the tracker sheet shows. The first save of a new application puts its
 * id in the address, so Back and a reload open the saved one, and the form
 * that the person types in stays.
 */
export function trackerSheet(params: SheetParams): SheetState {
  const { applications, selection, createdId } = params;
  const application = A.find(applications, (item) => item.id === selection);
  const isCreated = createdId !== "" && selection === createdId;
  const isNew = selection === NEW_APPLICATION;
  return {
    open: isNew || isCreated || O.isSome(application),
    application,
    formKey: isCreated ? NEW_APPLICATION : selection,
  };
}
