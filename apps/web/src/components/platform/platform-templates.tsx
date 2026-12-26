import { TEMPLATE_TOUR } from "@/lib/tour";
import { TourAutostart } from "../tour/tour-autostart";
import { PlatformTemplateBrowser } from "./platform-template-browser";

/**
 * The template gallery, shown at `/template`. It opens on the templates, not
 * on a title: the sidebar and the breadcrumb already say where the person is.
 */
export function PlatformTemplates() {
  return (
    <>
      <PlatformTemplateBrowser />
      <TourAutostart tour={TEMPLATE_TOUR} />
    </>
  );
}
