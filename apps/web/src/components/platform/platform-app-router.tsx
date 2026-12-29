import {
  type Locale,
  localeFromPath,
  routing,
  stripLocale,
} from "@lanjut/i18n/routing";
import { S } from "@mobily/ts-belt";
import { type PropsWithChildren, useMemo } from "react";
import { useLocale } from "use-intl";
import { Router, useLocation, useRouter } from "wouter";
import { useGuardedLocation } from "@/hooks/use-guarded-location";
import {
  type AppRouter,
  AppRouterContext,
  PathnameContext,
} from "@/i18n/navigation";
import { scrollPageToTop } from "@/lib/page-scroll";
import {
  documentOf,
  isPageMove,
  LETTER_PATHNAME,
  PROFILE_PATHNAME,
  TEMPLATE_PATHNAME,
  TRACKER_PATHNAME,
  WORKSPACE_PATHNAME,
} from "@/lib/routes";
import { guardSwitch } from "@/lib/store/leave-guard-store";

/** Fired after each move inside the app, one to another document included. */
export const APP_NAVIGATE_EVENT = "lanjut:navigate";

/** Fired after a move that puts another page in the panel. */
export const APP_PAGE_EVENT = "lanjut:page";

function isAppPathname(pathname: string) {
  return (
    pathname === WORKSPACE_PATHNAME ||
    pathname === TEMPLATE_PATHNAME ||
    pathname === PROFILE_PATHNAME ||
    pathname === TRACKER_PATHNAME ||
    pathname === LETTER_PATHNAME ||
    S.startsWith(pathname, `${WORKSPACE_PATHNAME}/`) ||
    S.startsWith(pathname, `${LETTER_PATHNAME}/`)
  );
}

type Navigate = ReturnType<typeof useLocation>[1];

function createAppRouter(locale: Locale, navigate: Navigate): AppRouter {
  return {
    owns(href) {
      const url = new URL(href, window.location.href);
      return (
        url.origin === window.location.origin &&
        localeFromPath(url.pathname) === locale &&
        isAppPathname(stripLocale(url.pathname))
      );
    },
    leave: (proceed) => guardSwitch(undefined, proceed),
    // A move away from an open document waits until it is saved.
    go(href, replace) {
      const url = new URL(href, window.location.href);
      const pathname = stripLocale(url.pathname);
      return guardSwitch(documentOf(pathname), () => {
        const from = stripLocale(window.location.pathname);
        navigate(`${pathname}${url.search}`, { replace });
        if (!replace) scrollPageToTop();
        window.dispatchEvent(new Event(APP_NAVIGATE_EVENT));
        if (isPageMove(from, pathname)) {
          window.dispatchEvent(new Event(APP_PAGE_EVENT));
        }
      });
    },
  };
}

/**
 * Moves between the app pages with wouter, so the shell stays mounted. The
 * locale prefix is the router's base. A link to the same page in another
 * language still reloads, because the copy is fixed per page load.
 */
export function PlatformAppRouter(props: PropsWithChildren) {
  const locale = useLocale() as Locale;
  const base = locale === routing.defaultLocale ? "" : `/${locale}`;
  // A router with its own hook drops what it inherits, and the build has no
  // address bar, so the path of the page goes along.
  const { ssrPath, ssrSearch } = useRouter();

  return (
    <Router
      base={base}
      hook={useGuardedLocation}
      ssrPath={ssrPath}
      ssrSearch={ssrSearch}
    >
      <PlatformAppNavigation locale={locale}>
        {props.children}
      </PlatformAppNavigation>
    </Router>
  );
}

function PlatformAppNavigation(props: PropsWithChildren<{ locale: Locale }>) {
  const [location, navigate] = useLocation();
  const router = useMemo(
    () => createAppRouter(props.locale, navigate),
    [props.locale, navigate],
  );

  return (
    <AppRouterContext.Provider value={router}>
      <PathnameContext.Provider value={stripLocale(location)}>
        {props.children}
      </PathnameContext.Provider>
    </AppRouterContext.Provider>
  );
}
