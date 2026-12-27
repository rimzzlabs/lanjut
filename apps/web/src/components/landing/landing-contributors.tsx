import { useTranslations } from "use-intl";
import { ContributorFaces } from "@/components/shared/contributor-faces";
import { IslandProviders } from "@/components/shared/island-providers";
import type { IslandProps } from "@/components/shared/providers";
import { useContributors } from "@/hooks/use-contributors";
import type { Contributor } from "@/lib/contributors";

/**
 * The people behind the open-source claim, beside it in the features
 * section: their faces and an invitation. The strip's one GitHub button is
 * the way in, and each face links to its person. The list comes from
 * the build, so the static page already names everyone, then refreshes from
 * the Worker's daily copy once the row is in view. Without any list, the
 * invitation stands alone.
 */
export function LandingContributors(
  props: IslandProps & { contributors: ReadonlyArray<Contributor> },
) {
  return (
    <IslandProviders locale={props.locale} pathname={props.pathname}>
      <LandingContributorsRow contributors={props.contributors} />
    </IslandProviders>
  );
}

function LandingContributorsRow(props: {
  contributors: ReadonlyArray<Contributor>;
}) {
  const t = useTranslations();
  const state = useContributors(props.contributors);

  return (
    <div className="flex flex-col items-start gap-4">
      <ContributorFaces state={state} surface="page" />
      <p className="max-w-[52ch] text-pretty text-muted-foreground">
        {t("landing.contributorsBody")}
      </p>
    </div>
  );
}
