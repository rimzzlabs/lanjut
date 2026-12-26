import type { ApplicationStage } from "@lanjut/resume";
import {
  BookmarkSimpleIcon,
  ChatsCircleIcon,
  HandshakeIcon,
  type Icon,
  PaperPlaneTiltIcon,
  XCircleIcon,
} from "@phosphor-icons/react";

/**
 * Each stage's mark. The icon says what happened, so a stage reads the same
 * without its color: a bookmark kept, a letter sent, a conversation, a deal,
 * a door closed.
 */
export const STAGE_ICONS: Record<ApplicationStage, Icon> = {
  saved: BookmarkSimpleIcon,
  applied: PaperPlaneTiltIcon,
  interview: ChatsCircleIcon,
  offer: HandshakeIcon,
  rejected: XCircleIcon,
};

/**
 * Color follows how far the application went. Only an offer takes the
 * primary fill, the one moment worth the accent. A closed one is quiet red.
 */
export const STAGE_BADGE_VARIANTS = {
  saved: "outline",
  applied: "secondary",
  interview: "secondary",
  offer: "default",
  rejected: "destructive",
} as const satisfies Record<ApplicationStage, string>;
