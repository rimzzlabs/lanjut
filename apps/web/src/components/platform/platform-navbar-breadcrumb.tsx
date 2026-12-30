import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@lanjut/ui/components/breadcrumb";
import { S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { useEditorAddress } from "@/hooks/use-editor-id";
import { Link, usePathname } from "@/i18n/navigation";
import {
  PROFILE_PATHNAME,
  TEMPLATE_PATHNAME,
  TRACKER_PATHNAME,
  WORKSPACE_PATHNAME,
} from "@/lib/routes";

export function PlatformNavbarBreadcrumb() {
  const pathname = usePathname();
  const address = useEditorAddress();
  const t = useTranslations("platform.breadcrumb");
  const tp = useTranslations("profile");
  const tt = useTranslations("tracker");
  const tl = useTranslations("letter.list");
  const atTemplates = S.startsWith(pathname, TEMPLATE_PATHNAME);
  const atProfiles = S.startsWith(pathname, PROFILE_PATHNAME);
  const atTracker = S.startsWith(pathname, TRACKER_PATHNAME);
  const atLibrary = !atTemplates && !atProfiles && !atTracker && !address;

  return (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          {atLibrary && <BreadcrumbPage>{t("platform")}</BreadcrumbPage>}
          {!atLibrary && (
            <BreadcrumbLink render={<Link href={WORKSPACE_PATHNAME} />}>
              {t("platform")}
            </BreadcrumbLink>
          )}
        </BreadcrumbItem>

        {address && (
          <>
            <BreadcrumbSeparator />

            <BreadcrumbItem>
              <BreadcrumbPage>
                {address.letters ? tl("title") : t("editor")}
              </BreadcrumbPage>
            </BreadcrumbItem>
          </>
        )}

        {atProfiles && (
          <>
            <BreadcrumbSeparator />

            <BreadcrumbItem>
              <BreadcrumbPage>{tp("profiles")}</BreadcrumbPage>
            </BreadcrumbItem>
          </>
        )}

        {atTracker && (
          <>
            <BreadcrumbSeparator />

            <BreadcrumbItem>
              <BreadcrumbPage>{tt("title")}</BreadcrumbPage>
            </BreadcrumbItem>
          </>
        )}

        {atTemplates && (
          <>
            <BreadcrumbSeparator />

            <BreadcrumbItem>
              <BreadcrumbPage>{t("browseTemplates")}</BreadcrumbPage>
            </BreadcrumbItem>
          </>
        )}
      </BreadcrumbList>
    </Breadcrumb>
  );
}
