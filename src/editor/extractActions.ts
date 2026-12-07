const HEADING_RE =
  /\\(?:part|chapter|section|subsection|subsubsection|paragraph)\*?\s*(?:\[[^\]]*\])?\s*\{([^{}]+)\}/;

function slugifyFileName(raw: string): string {
  return raw
    .normalize("NFKD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/\\[a-zA-Z]+\*?/g, " ")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 48);
}

/**
 * Suggests a relative `.tex` file path for extracting `selectedText`, placed next to
 * `currentFilePath` and named from the first section heading found in the selection.
 */
export function suggestExtractPath(selectedText: string, currentFilePath: string): string {
  const dirIdx = currentFilePath.lastIndexOf("/");
  const dirPrefix = dirIdx === -1 ? "" : `${currentFilePath.slice(0, dirIdx + 1)}`;
  const heading = HEADING_RE.exec(selectedText)?.[1];
  const slug = heading ? slugifyFileName(heading) : "";
  const base = slug || "extracted";
  return `${dirPrefix}${base}.tex`;
}

export interface NormalizedExtractTarget {
  relPath: string;
  inputArg: string;
}

/**
 * Normalizes a user-supplied relative `.tex` path for `\input{...}`, rejecting empty
 * or parent-traversal paths (`..`).
 */
export function normalizeExtractPath(rawInput: string): NormalizedExtractTarget | null {
  const cleaned = rawInput
    .trim()
    .replace(/\\/g, "/")
    .replace(/^\.\/+/, "")
    .replace(/^\/+/, "")
    .replace(/\/+/g, "/");

  if (!cleaned || cleaned.endsWith("/")) return null;
  const segments = cleaned.split("/");
  if (segments.some((seg) => !seg || seg === "." || seg === "..")) return null;

  const relPath = /\.tex$/i.test(cleaned) ? cleaned : `${cleaned}.tex`;
  const inputArg = relPath.replace(/\.tex$/i, "");
  return { relPath, inputArg };
}
