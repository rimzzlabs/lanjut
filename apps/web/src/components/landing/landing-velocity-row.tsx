import { useScroll, useSpring, useTransform, useVelocity } from "motion/react";
import { type FocusEvent, type ReactNode, useState } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";
import { LandingVelocityTrack } from "./landing-velocity-track";

interface LandingVelocityRowProps {
  /** Names the rows for assistive tech. */
  label: string;
  /** The first row, which drifts left. */
  children?: ReactNode;
  /** The second row, which drifts right. */
  second?: ReactNode;
}

const BASE_VELOCITY = 2;

/**
 * Two rows of cards that drift in opposite directions and speed up with the
 * page scroll; scrolling up turns both around. They keep moving under the
 * pointer, and every card stays a link. Keyboard focus on a card and reduced
 * motion hold them still. A still row scrolls sideways.
 */
export function LandingVelocityRow(props: LandingVelocityRowProps) {
  const reduceMotion = useReducedMotionPreference();
  const [focused, setFocused] = useState(false);
  const { scrollY } = useScroll();
  const scrollVelocity = useVelocity(scrollY);
  const smoothVelocity = useSpring(scrollVelocity, {
    damping: 50,
    stiffness: 400,
  });
  const velocityFactor = useTransform(smoothVelocity, [0, 1000], [0, 5], {
    clamp: false,
  });
  const still = reduceMotion || focused;

  function handleFocus(event: FocusEvent<HTMLElement>) {
    setFocused(event.target.matches(":focus-visible"));
  }

  return (
    <section
      aria-label={props.label}
      className="flex flex-col gap-6 md:gap-8"
      onFocus={handleFocus}
      onBlur={() => setFocused(false)}
    >
      <LandingVelocityTrack
        baseVelocity={-BASE_VELOCITY}
        velocityFactor={velocityFactor}
        still={still}
        reduceMotion={reduceMotion}
      >
        {props.children}
      </LandingVelocityTrack>
      <LandingVelocityTrack
        baseVelocity={BASE_VELOCITY}
        velocityFactor={velocityFactor}
        still={still}
        reduceMotion={reduceMotion}
      >
        {props.second}
      </LandingVelocityTrack>
    </section>
  );
}
