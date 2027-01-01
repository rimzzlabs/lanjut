type StopKey =
  | "ArrowLeft"
  | "ArrowRight"
  | "ArrowUp"
  | "ArrowDown"
  | "Home"
  | "End";

const STOP_KEYS: ReadonlySet<string> = new Set<StopKey>([
  "ArrowLeft",
  "ArrowRight",
  "ArrowUp",
  "ArrowDown",
  "Home",
  "End",
]);

/** Whether a key moves between the texts of a block. */
export function isStopKey(key: string): key is StopKey {
  return STOP_KEYS.has(key);
}

interface BlockStopParams {
  key: StopKey;
  /** How many texts the block has. */
  count: number;
  current: number;
}

/** The place of the text that a key goes to. The first and the last one stop it. */
export function blockStop(params: BlockStopParams): number {
  const { key, count, current } = params;
  const last = Math.max(0, count - 1);
  if (key === "Home") return 0;
  if (key === "End") return last;
  const isBack = key === "ArrowLeft" || key === "ArrowUp";
  return Math.min(last, Math.max(0, current + (isBack ? -1 : 1)));
}
