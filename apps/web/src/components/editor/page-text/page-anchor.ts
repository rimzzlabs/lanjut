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
