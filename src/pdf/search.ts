export interface PdfSearchMatch {
  /** 1-based page number where this occurrence appears. */
  page: number;
  /** 0-based character offset inside the normalized page text. */
  offset: number;
}

/**
 * Finds all case-insensitive occurrences of `query` across an array of per-page text strings.
 */
export function findPdfMatches(pageTexts: readonly string[], query: string): PdfSearchMatch[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return [];
  const matches: PdfSearchMatch[] = [];
  for (let i = 0; i < pageTexts.length; i++) {
    const hay = (pageTexts[i] ?? "").toLowerCase();
    let pos = 0;
    while (pos <= hay.length - needle.length) {
      const found = hay.indexOf(needle, pos);
      if (found === -1) break;
      matches.push({ page: i + 1, offset: found });
      pos = found + Math.max(1, needle.length);
    }
  }
  return matches;
}
