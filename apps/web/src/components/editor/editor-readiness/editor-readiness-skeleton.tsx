import { Skeleton } from "@lanjut/ui/components/skeleton";

/** The readiness meter while the résumé loads, at the size it renders with. */
export function EditorReadinessSkeleton() {
  return (
    <>
      <Skeleton className="mx-2.5 h-4 w-10 @xl/dock:w-20" />
      <Skeleton className="mr-2 h-1.5 w-20 rounded-full @max-xl/dock:hidden" />
    </>
  );
}
