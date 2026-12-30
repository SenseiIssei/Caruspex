// Which pages match what somebody types into the page search: names that
// start with it first, then names with a word that does, then the rest.

const plain = (s: string) =>
  s
    .toLocaleLowerCase()
    .normalize("NFKD")
    .replace(/[\u0300-\u036f]/g, "")
    .trim();

export function findPages<T>(pages: readonly T[], text: string, words: (page: T) => { name: string; group: string }): T[] {
  const wanted = plain(text);
  if (!wanted) return [...pages];
  const rank = (page: T): number => {
    const { name, group } = words(page);
    const n = plain(name);
    if (n.startsWith(wanted)) return 0;
    if (n.split(/[\s\-/(]+/).some((word) => word.startsWith(wanted))) return 1;
    if (n.includes(wanted)) return 2;
    return plain(group).startsWith(wanted) ? 3 : -1;
  };
  return pages
    .map((page) => ({ page, at: rank(page) }))
    .filter((hit) => hit.at >= 0)
    .sort((a, b) => a.at - b.at)
    .map((hit) => hit.page);
}
