import {
  type LinkPlatform,
  linkPlatformInfo,
} from "@lanjut/resume/header-links";
import { useTranslations } from "use-intl";

/**
 * The name a person reads for a link platform: a brand keeps its own name,
 * and the own site and the other link read in the app's language.
 */
export function useLinkPlatformName(): (platform: LinkPlatform) => string {
  const t = useTranslations("editor.personal.links");
  return (platform) => {
    if (platform === "website") return t("website");
    if (platform === "other") return t("other");
    return linkPlatformInfo(platform).label;
  };
}
