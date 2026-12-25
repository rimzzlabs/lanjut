import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@lanjut/ui/components/empty";
import { cn } from "@lanjut/ui/lib/utils";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import { ProfileRestoreDialog } from "@/components/profile/profile-restore-dialog";
import { ProfileRestoreInput } from "@/components/profile/profile-restore-input";
import { useProfileRestore } from "@/components/profile/use-profile-restore";
import { useFileDrop } from "@/hooks/use-file-drop";
import { useProfileLabel } from "@/hooks/use-profile-label";
import { selectActiveProfile, useProfileStore } from "@/lib/store";
import { PlatformEmptyActions } from "./platform-empty-actions";
import { PlatformEmptyPaper } from "./platform-empty-paper";
import { PlatformLibraryRestore } from "./platform-library-restore";

type EmptyScope = "device" | "profile" | "unknown";

/**
 * A library with nothing to show: the message, the two ways to start, and on
 * a bare device the backup restore. `device`: nothing is saved at all.
 * `profile`: other profiles hold résumés, this one none. `unknown`: the
 * résumés are not read yet, so it keeps its room and stays unseen.
 */
export function PlatformEmptyState(props: { scope: EmptyScope }) {
  if (props.scope === "profile") {
    return <PlatformEmptyStateBody scope={props.scope} />;
  }
  return <PlatformEmptyStateDevice scope={props.scope} />;
}

/** A backup file dropped anywhere on the empty state restores it. */
function PlatformEmptyStateDevice(props: { scope: "device" | "unknown" }) {
  const restore = useProfileRestore();
  const drop = useFileDrop((file) => void restore.readFile(file));

  return (
    <div
      {...drop.dropProps}
      className={cn(
        "rounded-2xl outline-2 -outline-offset-2 outline-transparent outline-dashed transition-[outline-color,background-color] duration-(--motion-2)",
        drop.dragging && "bg-primary/5 outline-primary/60",
      )}
    >
      <PlatformEmptyStateBody scope={props.scope}>
        <PlatformLibraryRestore restore={restore} dragging={drop.dragging} />
      </PlatformEmptyStateBody>
      <ProfileRestoreInput restore={restore} />
      <ProfileRestoreDialog restore={restore} />
    </div>
  );
}

function PlatformEmptyStateBody(props: {
  scope: EmptyScope;
  children?: ReactNode;
}) {
  const t = useTranslations("platform.emptyState");
  const profile = useProfileStore(selectActiveProfile);
  const label = useProfileLabel(profile);
  const forProfile = props.scope === "profile";
  const unknown = props.scope === "unknown";
  const title = forProfile ? t("profileTitle", { name: label }) : t("title");
  const description = t(forProfile ? "profileDescription" : "description");

  return (
    <Empty
      className={cn("px-4 py-12 md:py-20", unknown && "invisible")}
      aria-hidden={unknown}
    >
      <EmptyHeader className="max-w-md">
        <EmptyMedia className="mb-4">
          <PlatformEmptyPaper />
        </EmptyMedia>
        <EmptyTitle className="font-brand text-2xl font-bold tracking-[-0.02em]">
          {title}
        </EmptyTitle>
        <EmptyDescription>{description}</EmptyDescription>
      </EmptyHeader>
      <EmptyContent className="mt-2 max-w-md gap-6">
        <PlatformEmptyActions />
        {props.children}
      </EmptyContent>
    </Empty>
  );
}
