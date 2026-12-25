import { A, D, G, O, pipe, S } from "@mobily/ts-belt";
import { nanoid } from "nanoid";
import type { Field, Header, HeaderLink } from "./types";

/**
 * Where a header link points. `website` is the person's own site or
 * portfolio, and `other` is any address that no platform here names.
 */
export type LinkPlatform =
  | "website"
  | "linkedin"
  | "github"
  | "gitlab"
  | "stackoverflow"
  | "kaggle"
  | "huggingface"
  | "behance"
  | "dribbble"
  | "artstation"
  | "figma"
  | "vimeo"
  | "soundcloud"
  | "medium"
  | "substack"
  | "youtube"
  | "instagram"
  | "tiktok"
  | "x"
  | "scholar"
  | "orcid"
  | "researchgate"
  | "other";

/** The group a platform shows under in the picker. */
export type LinkPlatformGroup =
  | "general"
  | "software"
  | "creative"
  | "media"
  | "research"
  | "other";

export interface LinkPlatformInfo {
  id: LinkPlatform;
  /**
   * The name a résumé text uses, in every language. A brand keeps its own
   * name, and the Markdown of the code mode reads it as the line's label.
   */
  label: string;
  group: LinkPlatformGroup;
  /** Host names that tell the platform from a pasted address. */
  hosts: ReadonlyArray<string>;
}

/**
 * Every platform, in the order the picker lists them: the most used first,
 * then each field of work, and Other last.
 */
export const LINK_PLATFORMS: ReadonlyArray<LinkPlatformInfo> = [
  {
    id: "linkedin",
    label: "LinkedIn",
    group: "general",
    hosts: ["linkedin.com"],
  },
  { id: "website", label: "Website", group: "general", hosts: [] },
  { id: "github", label: "GitHub", group: "software", hosts: ["github.com"] },
  { id: "gitlab", label: "GitLab", group: "software", hosts: ["gitlab.com"] },
  {
    id: "stackoverflow",
    label: "Stack Overflow",
    group: "software",
    hosts: ["stackoverflow.com"],
  },
  { id: "kaggle", label: "Kaggle", group: "software", hosts: ["kaggle.com"] },
  {
    id: "huggingface",
    label: "Hugging Face",
    group: "software",
    hosts: ["huggingface.co"],
  },
  {
    id: "behance",
    label: "Behance",
    group: "creative",
    hosts: ["behance.net"],
  },
  {
    id: "dribbble",
    label: "Dribbble",
    group: "creative",
    hosts: ["dribbble.com"],
  },
  {
    id: "artstation",
    label: "ArtStation",
    group: "creative",
    hosts: ["artstation.com"],
  },
  { id: "figma", label: "Figma", group: "creative", hosts: ["figma.com"] },
  { id: "vimeo", label: "Vimeo", group: "creative", hosts: ["vimeo.com"] },
  {
    id: "soundcloud",
    label: "SoundCloud",
    group: "creative",
    hosts: ["soundcloud.com"],
  },
  { id: "medium", label: "Medium", group: "media", hosts: ["medium.com"] },
  {
    id: "substack",
    label: "Substack",
    group: "media",
    hosts: ["substack.com"],
  },
  {
    id: "youtube",
    label: "YouTube",
    group: "media",
    hosts: ["youtube.com", "youtu.be"],
  },
  {
    id: "instagram",
    label: "Instagram",
    group: "media",
    hosts: ["instagram.com"],
  },
  { id: "tiktok", label: "TikTok", group: "media", hosts: ["tiktok.com"] },
  { id: "x", label: "X", group: "media", hosts: ["x.com", "twitter.com"] },
  {
    id: "scholar",
    label: "Google Scholar",
    group: "research",
    hosts: ["scholar.google.com"],
  },
  { id: "orcid", label: "ORCID", group: "research", hosts: ["orcid.org"] },
  {
    id: "researchgate",
    label: "ResearchGate",
    group: "research",
    hosts: ["researchgate.net"],
  },
  { id: "other", label: "Link", group: "other", hosts: [] },
];

/**
 * The start of a profile address on each platform, so a person types only
 * their handle. A website, Substack (a name of its own under the host), and
 * an other link have none: the person types the whole address.
 */
const LINK_PREFIXES: Partial<Record<LinkPlatform, string>> = {
  linkedin: "linkedin.com/in/",
  github: "github.com/",
  gitlab: "gitlab.com/",
  stackoverflow: "stackoverflow.com/users/",
  kaggle: "kaggle.com/",
  huggingface: "huggingface.co/",
  behance: "behance.net/",
  dribbble: "dribbble.com/",
  artstation: "artstation.com/",
  figma: "figma.com/@",
  vimeo: "vimeo.com/",
  soundcloud: "soundcloud.com/",
  medium: "medium.com/@",
  youtube: "youtube.com/@",
  instagram: "instagram.com/",
  tiktok: "tiktok.com/@",
  x: "x.com/",
  scholar: "scholar.google.com/citations?user=",
  orcid: "orcid.org/",
  researchgate: "researchgate.net/profile/",
};

/** The fixed start of the platform's profile address, if it has one. */
export function linkPrefix(platform: LinkPlatform): string | undefined {
  return LINK_PREFIXES[platform];
}

function withoutScheme(url: string): string {
  return pipe(
    S.trim(url),
    S.replaceByRe(/^[a-z][a-z\d+.-]*:\/\//i, ""),
    S.replaceByRe(/^www\./i, ""),
  );
}

/**
 * The part of the address after the platform's start, or the whole address
 * when the platform has no start or the address does not begin with it.
 */
export function linkHandle(platform: LinkPlatform, url: string): string {
  const prefix = linkPrefix(platform);
  const bare = withoutScheme(url);
  if (prefix === undefined) return bare;
  if (!S.startsWith(S.toLowerCase(bare), S.toLowerCase(prefix))) return bare;
  return S.sliceToEnd(bare, S.length(prefix));
}

// A scheme, or a host with a dot before a slash, makes a value an address.
const ADDRESS_RE = /^[a-z][a-z\d+.-]*:\/\/|^(www\.)?[\w-]+(\.[\w-]+)+(\/|$)/i;

/** True when the value is an address, not a bare handle such as `jane`. */
export function isLinkAddress(value: string): boolean {
  return ADDRESS_RE.test(S.trim(value));
}

/**
 * True when the value is an address that does not begin with the platform's
 * start. A bare handle is never off the start: it goes after it.
 */
export function isOffPrefix(platform: LinkPlatform, url: string): boolean {
  const prefix = linkPrefix(platform);
  if (prefix === undefined || !isLinkAddress(url)) return false;
  return !S.startsWith(
    S.toLowerCase(withoutScheme(url)),
    S.toLowerCase(prefix),
  );
}

/**
 * The link on another platform. A value the row held on that platform
 * before comes back. Else a handle moves between two platforms with a start,
 * an address moves between two platforms without one, and a value that means
 * nothing on the new platform (a handle as a website, another site's address
 * under a start) is cleared.
 */
export function switchLinkPlatform(
  link: HeaderLink,
  platform: LinkPlatform,
  remembered: string | undefined,
): HeaderLink {
  if (remembered !== undefined) return { ...link, platform, url: remembered };
  const url = S.trim(link.url);
  if (S.isEmpty(url)) return { ...link, platform, url: "" };
  const fromStart = linkPrefix(link.platform) !== undefined;
  const toStart = linkPrefix(platform) !== undefined;
  if (!toStart) {
    const keep = !fromStart && isLinkAddress(url);
    return { ...link, platform, url: keep ? link.url : "" };
  }
  const handle = linkHandleOf(link.platform, url);
  const next = O.match(
    handle,
    (value) => linkFromHandle(platform, value),
    () => (isOffPrefix(platform, url) ? "" : linkFromHandle(platform, url)),
  );
  return { ...link, platform, url: next };
}

/**
 * The handle a value holds on a platform with a start, or None when the
 * value is an address on another site, or the platform has no start.
 */
function linkHandleOf(platform: LinkPlatform, url: string): O.Option<string> {
  if (linkPrefix(platform) === undefined) return O.None;
  if (isOffPrefix(platform, url)) return O.None;
  return O.Some(linkHandle(platform, url));
}

/**
 * True when a filled link cannot be an address: a website or an other link
 * that holds a bare word, such as a handle left from another platform.
 */
export function isLinkUnusable(link: HeaderLink): boolean {
  const url = S.trim(link.url);
  if (S.isEmpty(url) || linkPrefix(link.platform) !== undefined) return false;
  return !isLinkAddress(url);
}

/**
 * The address to store for what the person typed after the platform's
 * start. A pasted full address of the platform keeps only its handle, and an
 * empty handle stores nothing.
 */
export function linkFromHandle(platform: LinkPlatform, typed: string): string {
  const prefix = linkPrefix(platform);
  if (prefix === undefined) return typed;
  const handle = linkHandle(platform, typed);
  if (S.isEmpty(S.trim(handle))) return "";
  return `${prefix}${handle}`;
}

/** A header holds this many links at most, so its contact row stays short. */
export const MAX_HEADER_LINKS = 5;

const PLATFORM_IDS = new Set<string>(A.map(LINK_PLATFORMS, (item) => item.id));

export function isLinkPlatform(value: unknown): value is LinkPlatform {
  return G.isString(value) && PLATFORM_IDS.has(value);
}

export function linkPlatformInfo(id: LinkPlatform): LinkPlatformInfo {
  return pipe(
    LINK_PLATFORMS,
    A.find((item) => item.id === id),
    O.getWithDefault(LINK_PLATFORMS[0] as LinkPlatformInfo),
  );
}

function hostOf(url: string): string {
  const bare = pipe(
    S.trim(url),
    S.toLowerCase,
    S.replaceByRe(/^[a-z][a-z\d+.-]*:\/\//, ""),
    S.replaceByRe(/^www\./, ""),
  );
  return pipe(S.split(bare, "/"), A.head, O.getWithDefault(""));
}

/** The platform an address belongs to, from its host, or the fallback. */
export function detectLinkPlatform(
  url: string,
  fallback: LinkPlatform,
): LinkPlatform {
  const host = hostOf(url);
  if (S.isEmpty(host)) return fallback;
  return pipe(
    LINK_PLATFORMS,
    A.find((item) =>
      A.some(
        item.hosts,
        (known) => host === known || S.endsWith(host, `.${known}`),
      ),
    ),
    O.mapWithDefault(fallback, (item) => item.id),
  );
}

export function createHeaderLink(
  platform: LinkPlatform,
  url: string,
): HeaderLink {
  return { id: nanoid(), platform, url };
}

function isHeaderLink(value: unknown): value is HeaderLink {
  if (!G.isObject(value) || G.isArray(value)) return false;
  const record = value as Record<string, unknown>;
  return (
    G.isString(record.id) &&
    G.isString(record.url) &&
    isLinkPlatform(record.platform)
  );
}

/** The header's links with an address, at most `MAX_HEADER_LINKS`. */
export function headerLinks(header: Header): ReadonlyArray<HeaderLink> {
  const links: unknown = header.links;
  if (!G.isArray(links)) return [];
  return pipe(
    links as ReadonlyArray<unknown>,
    A.filter(isHeaderLink),
    A.filter((link) => S.isNotEmpty(S.trim(link.url))),
    A.take(MAX_HEADER_LINKS),
  );
}

/** The three fixed link fields that came before the list, oldest first. */
export const LEGACY_LINK_KEYS = ["website", "linkedin", "link"] as const;

export type LegacyLinkKey = (typeof LEGACY_LINK_KEYS)[number];

const LEGACY_FALLBACK: Record<LegacyLinkKey, LinkPlatform> = {
  website: "website",
  linkedin: "linkedin",
  link: "other",
};

function plainText(field: Field | undefined): string {
  return field?.kind === "plain" ? S.trim(field.value) : "";
}

export interface LegacyLinksMove {
  header: Header;
  /** The id of the link each old field became, for its contact label. */
  ids: Partial<Record<LegacyLinkKey, string>>;
}

/**
 * Moves the old Website, LinkedIn, and Link fields into the link list, after
 * the links already there. An empty field goes away, and a header without the
 * old fields stays the same object.
 */
export function moveLegacyLinks(header: Header): LegacyLinksMove {
  const fields: unknown = header.fields;
  if (!G.isObject(fields) || G.isArray(fields)) return { header, ids: {} };
  const record = fields as Record<string, Field>;
  if (!A.some(LEGACY_LINK_KEYS, (key) => key in record)) {
    return { header, ids: {} };
  }
  const moved = pipe(
    LEGACY_LINK_KEYS,
    A.map((key) => [key, plainText(record[key])] as const),
    A.filter(([, url]) => S.isNotEmpty(url)),
    A.map(([key, url]) => ({
      key,
      link: createHeaderLink(
        detectLinkPlatform(url, LEGACY_FALLBACK[key]),
        url,
      ),
    })),
  );
  const kept = A.reduce(LEGACY_LINK_KEYS, record, (acc, key) =>
    D.deleteKey(acc, key),
  );
  const links = pipe(
    A.concat(
      headerLinks(header),
      A.map(moved, (item) => item.link),
    ),
    A.take(MAX_HEADER_LINKS),
  );
  return {
    header: { ...header, fields: kept, links },
    ids: pipe(
      moved,
      A.map((item) => [item.key, item.link.id] as const),
      D.fromPairs,
    ),
  };
}
