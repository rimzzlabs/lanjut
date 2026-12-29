import { A, D, O, pipe } from "@mobily/ts-belt";
import { type RefObject, useRef } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";
import { type TabPlaces, tabGlides, toMilliseconds } from "@/lib/tab-glide";
import { showTab } from "./use-tab-row-scroll";

const GLIDE = "resume-tab-glide";

interface Move {
  before: TabPlaces;
  /** The tab that the person moves. It stays on top until it arrives. */
  id: string;
  /** Brings the tab into view, for a move with no pointer on it. */
  show: boolean;
}

export interface TabGlider {
  /** Remembers where the tabs are, right before the order changes. */
  remember: (id: string, show: boolean) => void;
  forget: () => void;
  /** Glides the tabs from there to their new places, once the row has them. */
  play: () => void;
  /** Lets a drag start while the tabs still glide. */
  yieldToDrag: () => void;
}

function tabsOf(row: HTMLElement): ReadonlyArray<HTMLElement> {
  return Array.from(row.querySelectorAll<HTMLElement>("[data-tab]"));
}

/** Where the tabs are on the screen, in the middle of a movement too. */
function readPlaces(tabs: ReadonlyArray<HTMLElement>): TabPlaces {
  return pipe(
    tabs,
    A.map(
      (tab) =>
        [tab.dataset.tab ?? "", tab.getBoundingClientRect().left] as const,
    ),
    D.fromPairs,
  );
}

function glidesOf(tab: HTMLElement): ReadonlyArray<Animation> {
  return A.filter(tab.getAnimations(), (animation) => animation.id === GLIDE);
}

function glide(tab: HTMLElement, from: number, landing: boolean): void {
  const tokens = getComputedStyle(tab);
  const animation = tab.animate(
    [
      { transform: `translate3d(${from}px, 0, 0)` },
      { transform: "translate3d(0, 0, 0)" },
    ],
    {
      id: GLIDE,
      duration: toMilliseconds(tokens.getPropertyValue("--motion-2")),
      easing: tokens.getPropertyValue("--ease-snappy").trim() || "ease-out",
    },
  );
  if (!landing) return;
  animation.onfinish = () => tab.removeAttribute("data-landing");
}

/**
 * The movement of the tabs to a new order, after a drop, an Escape, or a move by
 * menu or keyboard. dnd-kit drops its transforms in the frame that has the new
 * order, so a tab would jump from the pointer to its place.
 */
export function useTabGlide(row: RefObject<HTMLElement | null>): TabGlider {
  const move = useRef<Move | null>(null);
  const reduceMotion = useReducedMotionPreference();

  function remember(id: string, show: boolean) {
    if (!row.current) return;
    move.current = { before: readPlaces(tabsOf(row.current)), id, show };
  }

  function forget() {
    move.current = null;
  }

  function play() {
    const current = move.current;
    if (!row.current || !current) return;
    move.current = null;
    const tabs = tabsOf(row.current);
    const find = (id: string) => A.find(tabs, (tab) => tab.dataset.tab === id);

    A.forEach(tabs, (tab) => {
      A.forEach(glidesOf(tab), (animation) => animation.cancel());
      tab.removeAttribute("data-landing");
    });
    if (current.show) {
      pipe(
        find(current.id),
        O.tap((tab) => showTab(tab, "instant")),
      );
    }
    if (reduceMotion) return;

    const glides = tabGlides(current.before, readPlaces(tabs));
    A.forEach(glides, (item) =>
      pipe(
        find(item.id),
        O.tap((tab) => {
          const landing = item.id === current.id;
          if (landing) tab.setAttribute("data-landing", "");
          glide(tab, item.from, landing);
        }),
      ),
    );
  }

  // The rest of a glide then adds to the transform of the drag, not hides it.
  function yieldToDrag() {
    if (!row.current) return;
    A.forEach(tabsOf(row.current), (tab) =>
      A.forEach(glidesOf(tab), (animation) => {
        if (animation.effect instanceof KeyframeEffect) {
          animation.effect.composite = "add";
        }
      }),
    );
  }

  return { remember, forget, play, yieldToDrag };
}
