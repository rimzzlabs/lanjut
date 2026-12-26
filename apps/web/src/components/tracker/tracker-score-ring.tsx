import { ProgressRing } from "@lanjut/ui/components/progress-ring";
import { animate } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";

/**
 * The match score as a ring that counts up to its value, and from the last
 * value when the score changes. Driving the motion tween is an external
 * animation system, so it runs in an effect.
 */
export function TrackerScoreRing(props: { score: number; label: string }) {
  const reduce = useReducedMotionPreference();
  const [shown, setShown] = useState(reduce ? props.score : 0);
  const from = useRef(shown);

  useEffect(() => {
    if (reduce) {
      setShown(props.score);
      from.current = props.score;
      return;
    }
    const controls = animate(from.current, props.score, {
      duration: 0.7,
      ease: [0.22, 1, 0.36, 1],
      onUpdate: (value) => {
        from.current = value;
        setShown(Math.round(value));
      },
    });
    return () => controls.stop();
  }, [props.score, reduce]);

  return (
    <ProgressRing value={shown} aria-label={props.label} className="size-20">
      <span className="font-brand text-lg font-bold tabular-nums">
        {shown}%
      </span>
    </ProgressRing>
  );
}
