import { type Locale, localizePath } from "@lanjut/i18n/routing";
import { getTranslator } from "@lanjut/i18n/translator";
import { A, O, pipe } from "@mobily/ts-belt";
import { FAQ_KEYS } from "@/components/landing/landing-faq-keys";
import { STEP_KEYS } from "@/components/landing/landing-steps-keys";
import { CHANGELOG, type ChangelogEntry } from "./changelog";
import type { Contributor } from "./contributors";
import { DOWNLOAD_PATHNAME } from "./routes";
import { absoluteUrl } from "./seo";
import { LISTING_URLS, REPO_URL, SITE } from "./site";

const HOME = absoluteUrl("/");
const WEBSITE_ID = `${HOME}#website`;
const AUTHOR_ID = "https://rimzzlabs.com/#person";

function homeOf(locale: Locale): string {
  return absoluteUrl(localizePath("/", locale));
}

/** Each language page describes the application in its own words. */
function appIdOf(locale: Locale): string {
  return `${homeOf(locale)}#app`;
}

interface ReleaseFields {
  softwareVersion?: string;
  dateModified?: string;
}

const LATEST_RELEASE: ReleaseFields = pipe(
  A.head(CHANGELOG),
  O.mapWithDefault<ChangelogEntry, ReleaseFields>({}, (release) => ({
    softwareVersion: release.version,
    dateModified: release.date,
  })),
);

/**
 * The home page's JSON-LD graph. `WebSite` names the site for the search
 * result (Google reads it on the home page only), the application describes
 * what Lanjut is and costs, and the steps and the FAQ repeat what the page
 * says, so a search engine or an AI answer can quote them.
 */
export function homeStructuredData(
  locale: Locale,
  pagePath: string,
  contributors: ReadonlyArray<Contributor>,
) {
  const t = getTranslator(locale, "meta");
  const tLanding = getTranslator(locale, "landing");
  const tSteps = getTranslator(locale, "landing.steps");
  const pageUrl = absoluteUrl(pagePath);

  return {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "WebSite",
        "@id": WEBSITE_ID,
        url: HOME,
        name: SITE.name,
        alternateName: ["Lanjut Resume Builder", "lanjut.org"],
        description: t("description"),
        inLanguage: ["en", "id", "fr"],
        publisher: { "@id": AUTHOR_ID },
      },
      {
        "@type": "WebApplication",
        "@id": appIdOf(locale),
        name: SITE.name,
        url: pageUrl,
        image: absoluteUrl("/favicon-512x512.png"),
        description: t("description"),
        applicationCategory: "BusinessApplication",
        applicationSubCategory: t("category"),
        operatingSystem: "Web, macOS 13 or later, Windows 10 or later, Linux",
        browserRequirements: "A current browser with JavaScript",
        featureList: t("features"),
        inLanguage: locale,
        isAccessibleForFree: true,
        offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
        license: "https://www.gnu.org/licenses/agpl-3.0.html",
        downloadUrl: absoluteUrl(localizePath(DOWNLOAD_PATHNAME, locale)),
        releaseNotes: absoluteUrl(localizePath("/changelog", locale)),
        ...LATEST_RELEASE,
        screenshot: absoluteUrl(`/og/${locale}.png`),
        sameAs: [REPO_URL, ...LISTING_URLS],
        isPartOf: { "@id": WEBSITE_ID },
        author: { "@id": AUTHOR_ID },
        contributor: A.map(contributors, (contributor) => ({
          "@type": "Person",
          name: contributor.login,
          url: contributor.profileUrl,
        })),
      },
      {
        "@type": "Person",
        "@id": AUTHOR_ID,
        name: "Rizki Citra",
        url: "https://rimzzlabs.com",
        sameAs: ["https://github.com/rimzzlabs"],
      },
      {
        "@type": "HowTo",
        "@id": `${pageUrl}#how-to`,
        name: tSteps("heading"),
        description: tSteps("body"),
        inLanguage: locale,
        estimatedCost: {
          "@type": "MonetaryAmount",
          value: "0",
          currency: "USD",
        },
        step: A.mapWithIndex(STEP_KEYS, (index, key) => ({
          "@type": "HowToStep",
          position: index + 1,
          name: tSteps(`${key}.title`),
          text: tSteps(`${key}.body`),
        })),
      },
      {
        "@type": "FAQPage",
        "@id": `${pageUrl}#faq`,
        inLanguage: locale,
        mainEntity: A.map(FAQ_KEYS, (key) => ({
          "@type": "Question",
          name: tLanding(`faq.${key}.question`),
          acceptedAnswer: {
            "@type": "Answer",
            text: tLanding(`faq.${key}.answer`),
          },
        })),
      },
    ],
  };
}

/**
 * The JSON-LD of an inner page: the page itself, inside the site and about
 * the application, and its place under the home page.
 */
export function pageStructuredData(
  locale: Locale,
  pagePath: string,
  name: string,
  description: string,
) {
  const pageUrl = absoluteUrl(pagePath);

  return {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "WebPage",
        "@id": `${pageUrl}#webpage`,
        url: pageUrl,
        name,
        description,
        inLanguage: locale,
        isPartOf: { "@id": WEBSITE_ID },
        about: { "@id": appIdOf(locale) },
        breadcrumb: { "@id": `${pageUrl}#breadcrumb` },
      },
      {
        "@type": "BreadcrumbList",
        "@id": `${pageUrl}#breadcrumb`,
        itemListElement: [
          {
            "@type": "ListItem",
            position: 1,
            name: SITE.name,
            item: homeOf(locale),
          },
          { "@type": "ListItem", position: 2, name, item: pageUrl },
        ],
      },
    ],
  };
}

interface GuideArticle {
  pagePath: string;
  headline: string;
  description: string;
  published: string;
  updated: string;
}

/** A guide is an article by the maker, about the application. */
export function guideStructuredData(locale: Locale, guide: GuideArticle) {
  const pageUrl = absoluteUrl(guide.pagePath);

  return {
    "@context": "https://schema.org",
    "@type": "Article",
    "@id": `${pageUrl}#article`,
    mainEntityOfPage: pageUrl,
    headline: guide.headline,
    description: guide.description,
    inLanguage: locale,
    datePublished: guide.published,
    dateModified: guide.updated,
    image: absoluteUrl(`/og/${locale}.png`),
    author: {
      "@type": "Person",
      "@id": AUTHOR_ID,
      name: "Rizki Citra",
      url: "https://rimzzlabs.com",
    },
    publisher: { "@id": AUTHOR_ID },
    about: { "@id": appIdOf(locale) },
    isPartOf: { "@id": WEBSITE_ID },
  };
}
