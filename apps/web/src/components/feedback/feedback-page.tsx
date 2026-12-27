import { AppProviders } from "@/components/shared/app-providers";
import type { IslandProps } from "@/components/shared/providers";
import { usePageFeedbackContext } from "@/hooks/use-feedback-context";
import { useFeedbackLaunch } from "@/hooks/use-feedback-params";
import { FeedbackFlow } from "./feedback-flow";

/**
 * The standalone feedback page. A link can name the kind and the area in the
 * query string (`?kind=bug&area=pdf`).
 */
export function FeedbackPage(props: IslandProps) {
  return (
    <AppProviders locale={props.locale} pathname={props.pathname}>
      <main className="mx-auto w-full max-w-2xl px-4 py-10">
        <FeedbackPageFlow />
      </main>
    </AppProviders>
  );
}

function FeedbackPageFlow() {
  const launch = useFeedbackLaunch();
  const context = usePageFeedbackContext();

  return (
    <FeedbackFlow
      surface="page"
      kind={launch.kind}
      area={context.area}
      details={context.details}
    />
  );
}
