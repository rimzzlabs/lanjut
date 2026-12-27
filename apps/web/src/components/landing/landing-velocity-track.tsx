import {
  type MotionValue,
  motion,
  useAnimationFrame,
  useInView,
  useMotionValue,
  useTransform,
  wrap,
} from "motion/react";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { warmUpThumbnails } from "./landing-track-warmup";

interface LandingVelocityTrackProps {
  /** Percent of one copy per second; the sign sets the resting direction. */
  baseVelocity: number;
  velocityFactor: MotionValue<number>;
  still: boolean;
  reduceMotion: boolean;
  children?: ReactNode;
}

/**
 * One moving row. The cards come in as static HTML; on mount the track copies
 * them once beside themselves, so moving by one copy's width loops with no
 * seam. The copy stays clickable but out of the tab order and the
 * accessibility tree, so each card is announced once. The track clips only
 * sideways, and its block padding holds a card's hover lift and focus ring
 * inside the edge fade's mask. Off screen, the row stops moving, so it costs
 * nothing while the visitor reads another section.
 */
export function LandingVelocityTrack(props: LandingVelocityTrackProps) {
  const [looped, setLooped] = useState(false);
  const trackRef = useRef<HTMLDivElement>(null);
  const inView = useInView(trackRef);
  const firstRef = useRef<HTMLDivElement>(null);
  const copyRef = useRef<HTMLDivElement>(null);
  const directionRef = useRef(1);
  const offset = useMotionValue(0);
  const x = useTransform(offset, (value) => `${wrap(-50, 0, value)}%`);

  useEffect(() => {
    const first = firstRef.current;
    const copy = copyRef.current;
    if (!first || !copy || props.reduceMotion) return;
    copy.replaceChildren(
      ...Array.from(first.childNodes, (node) => node.cloneNode(true)),
    );
    for (const link of copy.querySelectorAll("a")) link.tabIndex = -1;
    const track = trackRef.current;
    const cancelWarmUp = track ? warmUpThumbnails(track) : () => undefined;
    setLooped(true);
    return () => {
      cancelWarmUp();
      copy.replaceChildren();
      setLooped(false);
    };
  }, [props.reduceMotion]);

  useAnimationFrame((_time, delta) => {
    if (!looped || props.still || !inView) return;
    const factor = props.velocityFactor.get();
    if (factor < 0) directionRef.current = -1;
    if (factor > 0) directionRef.current = 1;
    const step = directionRef.current * props.baseVelocity * (delta / 1000);
    // The track holds two copies, so a copy's percent is half the track's.
    offset.set(offset.get() + (step + step * Math.abs(factor)) / 2);
  });

  return (
    <div
      ref={trackRef}
      data-looped={looped}
      data-still={props.reduceMotion}
      className="landing-track -my-3 overflow-x-clip py-3 data-[still=true]:no-scrollbar data-[still=true]:scroll-fade-x data-[still=true]:overflow-x-auto"
    >
      <motion.div
        className="flex w-max will-change-transform"
        style={{ x: props.reduceMotion ? 0 : x }}
      >
        <div ref={firstRef} className="flex">
          {props.children}
        </div>
        <div
          ref={copyRef}
          aria-hidden
          className="flex"
          hidden={props.reduceMotion}
        />
      </motion.div>
    </div>
  );
}
