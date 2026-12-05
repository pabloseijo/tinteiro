import type { Locale } from "../i18n/index.svelte";
import indexEn from "./docs-index.en.json";
import indexEs from "./docs-index.es.json";
import indexGl from "./docs-index.gl.json";

export interface DocSection {
  id: string;
  slug: string;
  anchor: string;
  pageTitle: string;
  heading: string;
  excerpt: string;
  body: string;
}

export interface QaHit {
  section: DocSection;
  score: number;
  urlPath: string;
}

export interface QaResult {
  covered: boolean;
  hits: QaHit[];
}

const INDICES: Record<Locale, DocSection[]> = {
  en: indexEn as DocSection[],
  es: indexEs as DocSection[],
  gl: indexGl as DocSection[],
};

const STOPWORDS: Record<Locale, Set<string>> = {
  en: new Set([
    "a",
    "an",
    "and",
    "are",
    "as",
    "at",
    "be",
    "by",
    "can",
    "do",
    "does",
    "for",
    "from",
    "how",
    "i",
    "in",
    "is",
    "it",
    "my",
    "of",
    "on",
    "or",
    "that",
    "the",
    "this",
    "to",
    "what",
    "when",
    "where",
    "with",
    "you",
    "your",
  ]),
  es: new Set([
    "a",
    "al",
    "como",
    "con",
    "cual",
    "cuando",
    "de",
    "del",
    "donde",
    "el",
    "en",
    "es",
    "esta",
    "este",
    "hay",
    "la",
    "las",
    "lo",
    "los",
    "me",
    "mi",
    "o",
    "para",
    "por",
    "puedo",
    "que",
    "se",
    "si",
    "sin",
    "su",
    "un",
    "una",
    "y",
  ]),
  gl: new Set([
    "a",
    "ao",
    "as",
    "cando",
    "co",
    "coa",
    "como",
    "con",
    "da",
    "das",
    "de",
    "do",
    "dos",
    "e",
    "en",
    "esta",
    "este",
    "hai",
    "na",
    "no",
    "o",
    "onde",
    "os",
    "ou",
    "para",
    "podo",
    "por",
    "que",
    "se",
    "sen",
    "un",
    "unha",
  ]),
};

/**
 * Accent-folding tokeniser that preserves LaTeX commands (`\cite`, `\includegraphics`)
 * and CLI flags (`--draft`).
 */
export function tokenize(input: string, locale: Locale): string[] {
  const folded = input
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase();
  const matches = folded.match(/\\[a-z]+|--[a-z0-9-]+|[a-z0-9]+/g) ?? [];
  const stops = STOPWORDS[locale];
  const out: string[] = [];
  for (const raw of matches) {
    if (raw.length < 2 && !raw.startsWith("\\")) continue;
    if (stops.has(raw)) continue;
    out.push(raw);
    // Also index the bare name of a LaTeX command so `cite` matches `\cite`.
    if (raw.startsWith("\\") && raw.length > 2) {
      out.push(raw.slice(1));
    }
  }
  return out;
}

interface PreparedDoc {
  section: DocSection;
  headingTf: Map<string, number>;
  titleTf: Map<string, number>;
  bodyTf: Map<string, number>;
  bodyLen: number;
}

interface PreparedCorpus {
  docs: PreparedDoc[];
  df: Map<string, number>;
  avgBodyLen: number;
}

const corpusCache = new Map<Locale, PreparedCorpus>();

function countTerms(tokens: string[]): Map<string, number> {
  const counts = new Map<string, number>();
  for (const tok of tokens) {
    counts.set(tok, (counts.get(tok) ?? 0) + 1);
  }
  return counts;
}

function getCorpus(locale: Locale): PreparedCorpus {
  const cached = corpusCache.get(locale);
  if (cached) return cached;

  const sections = INDICES[locale] ?? INDICES.en;
  const df = new Map<string, number>();
  let totalLen = 0;

  const docs: PreparedDoc[] = sections.map((section) => {
    const headingTokens = tokenize(section.heading, locale);
    const titleTokens = tokenize(section.pageTitle, locale);
    const bodyTokens = tokenize(section.body, locale);
    totalLen += bodyTokens.length;

    const seen = new Set([...headingTokens, ...titleTokens, ...bodyTokens]);
    for (const term of seen) {
      df.set(term, (df.get(term) ?? 0) + 1);
    }

    return {
      section,
      headingTf: countTerms(headingTokens),
      titleTf: countTerms(titleTokens),
      bodyTf: countTerms(bodyTokens),
      bodyLen: bodyTokens.length,
    };
  });

  const prepared: PreparedCorpus = {
    docs,
    df,
    avgBodyLen: docs.length > 0 ? totalLen / docs.length : 1,
  };
  corpusCache.set(locale, prepared);
  return prepared;
}

const K1 = 1.5;
const B = 0.75;
const MIN_SCORE = 2.1;

function bm25Term(tf: number, idf: number, docLen: number, avgLen: number): number {
  if (tf <= 0) return 0;
  return idf * ((tf * (K1 + 1)) / (tf + K1 * (1 - B + B * (docLen / Math.max(1, avgLen)))));
}

/**
 * Queries the bundled offline documentation for `locale` using deterministic BM25 with
 * heading/title field boosts and an abstention threshold for uncovered topics.
 */
export function askGuides(query: string, locale: Locale, limit = 3): QaResult {
  const terms = [...new Set(tokenize(query, locale))];
  if (terms.length === 0) return { covered: false, hits: [] };

  const corpus = getCorpus(locale);
  const n = corpus.docs.length;
  const scored: { doc: PreparedDoc; score: number; matchedTerms: number }[] = [];

  for (const doc of corpus.docs) {
    let score = 0;
    let matchedTerms = 0;
    for (const term of terms) {
      const docFreq = corpus.df.get(term) ?? 0;
      if (docFreq === 0) continue;
      const idf = Math.log(1 + (n - docFreq + 0.5) / (docFreq + 0.5));
      const hTf = doc.headingTf.get(term) ?? 0;
      const tTf = doc.titleTf.get(term) ?? 0;
      const bTf = doc.bodyTf.get(term) ?? 0;
      if (hTf > 0 || tTf > 0 || bTf > 0) {
        matchedTerms++;
        score += 3.0 * bm25Term(hTf, idf, 6, 6);
        score += 1.6 * bm25Term(tTf, idf, 4, 4);
        score += 1.0 * bm25Term(bTf, idf, doc.bodyLen, corpus.avgBodyLen);
      }
    }
    if (score >= MIN_SCORE && matchedTerms > 0) {
      scored.push({ doc, score, matchedTerms });
    }
  }

  scored.sort((a, b) => b.score - a.score || b.matchedTerms - a.matchedTerms);
  const top = scored[0];
  if (!top) return { covered: false, hits: [] };

  // Require at least half of multi-term queries (or strong single-term match) to be covered.
  const minMatched = terms.length >= 3 ? Math.ceil(terms.length * 0.4) : 1;
  if (top.matchedTerms < minMatched) {
    return { covered: false, hits: [] };
  }

  const hits: QaHit[] = scored.slice(0, limit).map(({ doc, score }) => {
    const slugPart = doc.section.slug ? `${doc.section.slug}/` : "";
    const anchorPart = doc.section.anchor ? `#${doc.section.anchor}` : "";
    return {
      section: doc.section,
      score,
      urlPath: `${slugPart}${anchorPart}`,
    };
  });

  return { covered: true, hits };
}
