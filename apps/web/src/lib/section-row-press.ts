const HEADER = '[data-slot="accordion-trigger"]';

/**
 * Whether a press on a section row can become a drag. Only the header of the
 * row counts: its form holds text to select, and the eye toggle and the section
 * menu sit beside the header, not in it. A mouse must use its main button.
 */
export function startsSectionDrag(event: Event): boolean {
  const { target } = event;
  if (!(target instanceof Element) || !target.closest(HEADER)) return false;
  if (!(event instanceof MouseEvent)) return true;
  return event.button === 0 && !event.ctrlKey;
}
