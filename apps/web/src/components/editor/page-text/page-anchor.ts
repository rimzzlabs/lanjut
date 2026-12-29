/** Follows a printed value, and stays at its last place when it is gone. */
export function buildAnchor(find: () => HTMLElement | null) {
  const last = { rect: new DOMRect() };
  return {
    getBoundingClientRect: () => {
      const element = find();
      if (element) last.rect = element.getBoundingClientRect();
      return last.rect;
    },
  };
}

/** The width of the chevron, as `.page-field-menu` draws it. */
const CHEVRON_EM = 1.1;

/** The chevron stands outside the text, so the text's own box leaves it out. */
function chevronWidth(element: HTMLElement): number {
  const { classList, offsetWidth } = element;
  const isAfter =
    classList.contains("page-field-menu") &&
    !classList.contains("page-field-menu-before");
  if (!isAfter || offsetWidth === 0) return 0;
  const scale = element.getBoundingClientRect().width / offsetWidth;
  return (
    Number.parseFloat(getComputedStyle(element).fontSize) * CHEVRON_EM * scale
  );
}

/** The printed value with its chevron, so a list lines up with both. */
export function buildMenuAnchor(find: () => HTMLElement | null) {
  const last = { rect: new DOMRect() };
  return {
    getBoundingClientRect: () => {
      const element = find();
      if (element) {
        const { x, y, width, height } = element.getBoundingClientRect();
        const chevron = chevronWidth(element) || 0;
        last.rect = new DOMRect(x, y, width + chevron, height);
      }
      return last.rect;
    },
  };
}
