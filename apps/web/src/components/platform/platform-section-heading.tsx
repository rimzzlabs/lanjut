import type { ReactNode } from "react";

/** The heading of one section of a library or template page. */
export function PlatformSectionHeading(props: {
  id: string;
  children: ReactNode;
}) {
  return (
    <h2
      id={props.id}
      className="flex items-center gap-2 font-brand text-base font-bold tracking-[-0.015em]"
    >
      {props.children}
    </h2>
  );
}
