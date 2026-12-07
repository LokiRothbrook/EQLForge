/** "A", "A and B", "A, B and C". */
export function listText(items: string[]): string {
  if (items.length <= 1) return items.join("");
  return `${items.slice(0, -1).join(", ")} and ${items[items.length - 1]}`;
}

/** What to tell the player when some options couldn't be applied in a build. */
export function skippedText(skipped: string[]): string {
  const one = skipped.length === 1;
  return `${listText(skipped)} couldn't be applied this time, most likely because a game update changed ${one ? "that part" : "those parts"} of the game's UI. Everything else was built. An EQL Forge update will bring ${one ? "it" : "them"} back.`;
}
