import {
  type ComponentType,
  lazy,
  type ReactNode,
  Suspense,
  useEffect,
  useLayoutEffect,
} from "react";
import { useTranslations } from "use-intl";
import { Redirect, Route, Switch } from "wouter";
import { EditorWorkspaceSkeleton } from "@/components/editor/editor-workspace-skeleton";
import { PlatformAppRouter } from "@/components/platform/platform-app-router";
import { PlatformProfilesSkeleton } from "@/components/platform/platform-profiles-skeleton";
import { PlatformShell } from "@/components/platform/platform-shell";
import { StaticShellContext } from "@/components/platform/platform-static-shell";
import { PlatformTemplatesSkeleton } from "@/components/platform/platform-templates-skeleton";
import { PlatformWorkspaceSkeleton } from "@/components/platform/platform-workspace-skeleton";
import { AppProviders } from "@/components/shared/app-providers";
import { DesktopAssistantBridge } from "@/components/shared/desktop-assistant-bridge";
import type { IslandProps } from "@/components/shared/providers";
import { TrackerSkeleton } from "@/components/tracker/tracker-skeleton";
import { useEditorId } from "@/hooks/use-editor-id";
import type { WorkspaceView } from "@/hooks/use-workspace-view";
import { IS_DESKTOP } from "@/lib/build-target";
import {
  editorHref,
  PROFILE_PATHNAME,
  TEMPLATE_PATHNAME,
  TRACKER_PATHNAME,
  WORKSPACE_DOCUMENT_ROUTE,
  WORKSPACE_PATHNAME,
} from "@/lib/routes";
import { SITE } from "@/lib/site";

const PlatformWorkspace = lazy(() =>
  import("@/components/platform/platform-workspace").then((module) => ({
    default: module.PlatformWorkspace,
  })),
);
const PlatformTemplates = lazy(() =>
  import("@/components/platform/platform-templates").then((module) => ({
    default: module.PlatformTemplates,
  })),
);
const PlatformProfiles = lazy(() =>
  import("@/components/platform/platform-profiles").then((module) => ({
    default: module.PlatformProfiles,
  })),
);
const TrackerPage = lazy(() =>
  import("@/components/tracker/tracker-page").then((module) => ({
    default: module.TrackerPage,
  })),
);
const EditorWorkspace = lazy(() =>
  import("@/components/editor/editor-workspace").then((module) => ({
    default: module.EditorWorkspace,
  })),
);

type AppPage = WorkspaceView | "templates" | "profiles" | "tracker";

// The library and the templates keep the titles their pages are indexed
// under: search engines read the title after this effect runs.
const PAGE_TITLE_KEYS: Record<AppPage, string> = {
  library: "meta.editorTitle",
  editor: "editor.chrome.editorTitle",
  templates: "meta.templateTitle",
  profiles: "profile.profiles",
  tracker: "tracker.title",
};

// What each page shows inside the shell while its code loads: a skeleton of
// the page itself, not a spinner.
const PAGE_SKELETONS: Record<AppPage, ReactNode> = {
  library: <PlatformWorkspaceSkeleton />,
  editor: <EditorWorkspaceSkeleton />,
  templates: <PlatformTemplatesSkeleton />,
  profiles: <PlatformProfilesSkeleton />,
  tracker: <TrackerSkeleton />,
};

// The desktop app has no Worker to forward an old address, and a webview can
// still reload one from before the move to /workspace.
const LEGACY_DOCUMENT_ROUTE = "/editor/:id";

/** Marks the static shells that a page ships beside the app (`platform-app-page.astro`). */
export const STATIC_SHELL_ATTRIBUTE = "data-static-shell";

interface PlatformAppFrameProps extends IslandProps {
  /** What the shell shows for the page of the current route. */
  page: ComponentType<{ page: AppPage }>;
}

function PlatformAppFrame(props: PlatformAppFrameProps) {
  const Page = props.page;

  return (
    <AppProviders locale={props.locale} pathname={props.pathname}>
      <PlatformAppRouter>
        {IS_DESKTOP && <DesktopAssistantBridge />}
        <PlatformShell>
          <Switch>
            <Route path={TEMPLATE_PATHNAME}>
              <Page page="templates" />
            </Route>
            <Route path={PROFILE_PATHNAME}>
              <Page page="profiles" />
            </Route>
            <Route path={TRACKER_PATHNAME}>
              <Page page="tracker" />
            </Route>
            <Route path={WORKSPACE_DOCUMENT_ROUTE}>
              <Page page="editor" />
            </Route>
            <Route path={WORKSPACE_PATHNAME}>
              <Page page="library" />
            </Route>
            <Route path={LEGACY_DOCUMENT_ROUTE}>
              {(params) => <Redirect to={editorHref(params.id)} replace />}
            </Route>
            <Route>
              <Redirect to={WORKSPACE_PATHNAME} replace />
            </Route>
          </Switch>
        </PlatformShell>
      </PlatformAppRouter>
    </AppProviders>
  );
}

/**
 * The app: the shell around the library, the editor, the templates, and the
 * profiles, and the tracker. One root serves `/workspace`, `/template`,
 * `/profile`, and `/tracker`, so
 * moving between them keeps the shell and
 * loads only the content, with a skeleton of that page inside the shell.
 */
export function PlatformApp(props: IslandProps) {
  // The page shows a static shell until this root renders. The two are the
  // same picture, so the static one goes before the first paint of this one.
  useLayoutEffect(removeStaticShells, []);

  return <PlatformAppFrame {...props} page={PlatformAppPage} />;
}

/**
 * React reuses a hoisted style that is already in the page, such as the one
 * that hides the native scrollbars of every `ScrollArea`, instead of adding it
 * to the head. The static shell carries those styles, so they move to the head
 * before the shell goes. Without them, Windows shows both native scrollbars.
 */
function removeStaticShells() {
  const shells = document.querySelectorAll(`[${STATIC_SHELL_ATTRIBUTE}]`);
  for (const shell of shells) {
    for (const style of shell.querySelectorAll("style[data-precedence]")) {
      const href = style.getAttribute("data-href") ?? "";
      const inHead = document.head.querySelector(
        `style[data-href="${CSS.escape(href)}"]`,
      );
      if (!inHead) document.head.append(style);
    }
    shell.remove();
  }
}

/**
 * The app as static HTML, for the first paint of a document load: the shell
 * around the skeleton of the page. It loads
 * no page code and reads no storage, so the build can render it.
 */
export function PlatformAppStatic(props: IslandProps) {
  return (
    <StaticShellContext.Provider value={true}>
      <PlatformAppFrame {...props} page={PlatformStaticPage} />
    </StaticShellContext.Provider>
  );
}

function PlatformStaticPage(props: { page: AppPage }) {
  return PAGE_SKELETONS[props.page];
}

function PlatformAppPage(props: { page: AppPage }) {
  const t = useTranslations();
  const title = t(PAGE_TITLE_KEYS[props.page]);

  useEffect(() => {
    document.title = `${title} · ${SITE.name}`;
  }, [title]);

  return (
    <Suspense fallback={PAGE_SKELETONS[props.page]}>
      <PlatformAppPageView page={props.page} />
    </Suspense>
  );
}

function PlatformAppPageView(props: { page: AppPage }) {
  const id = useEditorId();

  if (props.page === "templates") return <PlatformTemplates />;
  if (props.page === "profiles") return <PlatformProfiles />;
  if (props.page === "tracker") return <TrackerPage />;
  if (props.page === "library") return <PlatformWorkspace />;
  return <EditorWorkspace key={id} />;
}
