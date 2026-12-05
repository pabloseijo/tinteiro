import React, { useMemo, useState } from "react";
import Layout from "@theme/Layout";
import useDocusaurusContext from "@docusaurus/useDocusaurusContext";

const CATEGORIES = [
  { id: "articles", color: "#f38ba8" },
  { id: "theses", color: "#a6e3a1" },
  { id: "presentations", color: "#89b4fa" },
  { id: "cv", color: "#f9e2af" },
  { id: "homework", color: "#cba6f7" },
];

const TEMPLATES = [
  {
    id: "article",
    category: "articles",
    name: { en: "Article", es: "Artículo", gl: "Artigo" },
    desc: {
      en: "Standard academic article with abstract, sections, and BibTeX references.",
      es: "Artículo académico estándar con resumen, secciones y referencias BibTeX.",
      gl: "Artigo académico estándar con resumo, seccións e referencias BibTeX.",
    },
    tex: `\\documentclass[11pt,a4paper]{article}
\\usepackage[utf8]{inputenc}
\\usepackage{amsmath,graphicx}

\\title{Article Title}
\\author{Author Name}
\\date{\\today}

\\begin{document}
\\maketitle
\\begin{abstract}
Short summary of the article.
\\end{abstract}
\\section{Introduction}
Start writing here~\\cite{example}.
\\end{document}`,
  },
  {
    id: "cvpr",
    category: "articles",
    name: {
      en: "Two-column conference paper",
      es: "Artículo de congreso (2 columnas)",
      gl: "Artigo de congreso (2 columnas)",
    },
    desc: {
      en: "Dense two-column conference layout with abstract, experiments, and BibTeX.",
      es: "Formato compacto a dos columnas para congresos científicos.",
      gl: "Formato compacto a dúas columnas para congresos científicos.",
    },
    tex: `\\documentclass[10pt,twocolumn,letterpaper]{article}
\\usepackage[margin=1in]{geometry}
\\usepackage{amsmath,graphicx}
\\title{Conference Paper Title}
\\author{First Author \\and Second Author}
\\date{}
\\begin{document}
\\maketitle
\\section{Introduction}
Introduce the problem and contributions.
\\end{document}`,
  },
  {
    id: "preprint",
    category: "articles",
    name: { en: "Preprint / arXiv paper", es: "Preprint / arXiv", gl: "Preprint / arXiv" },
    desc: {
      en: "Clean single-column preprint with theorems and equations.",
      es: "Preprint limpio a una columna con teoremas y ecuaciones.",
      gl: "Preprint limpo a unha columna con teoremas e ecuacións.",
    },
    tex: `\\documentclass[11pt,a4paper]{article}
\\usepackage[margin=1in]{geometry}
\\usepackage{amsmath,amssymb,amsthm}
\\newtheorem{theorem}{Theorem}
\\title{Preprint Title}
\\author{Author Name}
\\begin{document}
\\maketitle
\\begin{theorem}
For every $x \\in \\mathbb{R}$, $x^2 \\ge 0$.
\\end{theorem}
\\end{document}`,
  },
  {
    id: "thesis",
    category: "theses",
    name: { en: "Thesis / TFG / TFM", es: "Tesis / TFG / TFM", gl: "Tese / TFG / TFM" },
    desc: {
      en: "Complete degree or doctoral thesis with frontmatter, chapters, and bibliography.",
      es: "Tesis o trabajo de fin de grado/máster con portada, capítulos y bibliografía.",
      gl: "Tese ou traballo de fin de grao/mestrado con portada, capítulos e bibliografía.",
    },
    tex: `\\documentclass[12pt,a4paper,oneside]{book}
\\usepackage[utf8]{inputenc}
\\usepackage{amsmath,graphicx}
\\title{Thesis Title}
\\author{Author Name}
\\begin{document}
\\frontmatter
\\maketitle
\\tableofcontents
\\mainmatter
\\chapter{Introduction}
Introduce the research problem here.
\\end{document}`,
  },
  {
    id: "report",
    category: "theses",
    name: { en: "Technical report", es: "Informe técnico", gl: "Informe técnico" },
    desc: {
      en: "Multi-file technical report with title page and table of contents.",
      es: "Informe técnico con portada, índice y capítulos.",
      gl: "Informe técnico con portada, índice e capítulos.",
    },
    tex: `\\documentclass[11pt,a4paper]{report}
\\usepackage[utf8]{inputenc}
\\title{Report Title}
\\author{Author Name}
\\begin{document}
\\maketitle
\\tableofcontents
\\chapter{Introduction}
Write the first chapter here.
\\end{document}`,
  },
  {
    id: "beamer",
    category: "presentations",
    name: { en: "Beamer presentation", es: "Presentación Beamer", gl: "Presentación Beamer" },
    desc: {
      en: "Academic slide deck with title slide and structured frames.",
      es: "Diapositivas académicas con portada y bloques estructurados.",
      gl: "Diapositivas académicas con portada e bloques estruturados.",
    },
    tex: `\\documentclass{beamer}
\\title{Presentation Title}
\\author{Author Name}
\\begin{document}
\\frame{\\titlepage}
\\begin{frame}{Overview}
  \\begin{itemize}
    \\item First point
    \\item Second point
  \\end{itemize}
\\end{frame}
\\end{document}`,
  },
  {
    id: "poster",
    category: "presentations",
    name: { en: "Academic poster", es: "Póster académico", gl: "Póster académico" },
    desc: {
      en: "Multi-column conference poster layout in landscape.",
      es: "Póster de congreso en varias columnas.",
      gl: "Póster de congreso en varias columnas.",
    },
    tex: `\\documentclass[20pt,a4paper,landscape]{article}
\\usepackage[margin=1.5cm]{geometry}
\\usepackage{multicol}
\\pagestyle{empty}
\\begin{document}
\\begin{center}{\\Huge \\textbf{Conference Poster Title}}\\end{center}
\\begin{multicols}{3}
\\section*{1. Motivation}
Summarise the problem visually.
\\end{multicols}
\\end{document}`,
  },
  {
    id: "cv",
    category: "cv",
    name: { en: "Academic CV / Résumé", es: "CV académico", gl: "CV académico" },
    desc: {
      en: "Clean single-page curriculum vitae with education, experience, and skills.",
      es: "Currículum limpio de una página con formación, experiencia y habilidades.",
      gl: "Currículo limpo dunha páxina con formación, experiencia e habilidades.",
    },
    tex: `\\documentclass[11pt,a4paper]{article}
\\usepackage[margin=1.8cm]{geometry}
\\pagestyle{empty}
\\begin{document}
{\\LARGE \\textbf{Author Name}}\\\\[0.3em]
City, Country $\\cdot$ email@example.org
\\section*{Education}
\\textbf{M.Sc. in Computer Science}, University Name \\hfill 2024--2026
\\end{document}`,
  },
  {
    id: "homework",
    category: "homework",
    name: { en: "Assignment / Lab report", es: "Hoja de ejercicios", gl: "Folla de exercicios" },
    desc: {
      en: "Coursework and problem-set sheet with numbered exercises.",
      es: "Boletín de prácticas o ejercicios numerados con soluciones.",
      gl: "Boletín de prácticas ou exercicios numerados con solucións.",
    },
    tex: `\\documentclass[11pt,a4paper]{article}
\\usepackage[margin=2.2cm]{geometry}
\\usepackage{amsmath,amssymb}
\\title{Course Name --- Problem Set 1}
\\author{Author Name}
\\begin{document}
\\maketitle
\\section*{Exercise 1}
Compute $\\int_0^1 x^2\\,dx = \\frac{1}{3}$.
\\end{document}`,
  },
];

const COPY = {
  en: {
    title: "LaTeX templates",
    subtitle: "MIT-licensed LaTeX templates for articles, theses, CVs, presentations, and more.",
    search: "Search templates…",
    categories: "Categories",
    all: "All templates",
    copy: "Copy LaTeX",
    copied: "Copied",
    cats: {
      articles: "Journal articles",
      theses: "Theses & books",
      presentations: "Presentations & posters",
      cv: "CVs & letters",
      homework: "Assignments & notes",
    },
  },
  es: {
    title: "Plantillas LaTeX",
    subtitle:
      "Plantillas LaTeX con licencia MIT para artículos, tesis, currículums, presentaciones y más.",
    search: "Buscar plantillas…",
    categories: "Categorías",
    all: "Todas las plantillas",
    copy: "Copiar LaTeX",
    copied: "Copiado",
    cats: {
      articles: "Artículos académicos",
      theses: "Tesis y libros",
      presentations: "Presentaciones y pósteres",
      cv: "CVs y cartas",
      homework: "Ejercicios y apuntes",
    },
  },
  gl: {
    title: "Modelos LaTeX",
    subtitle:
      "Modelos LaTeX con licenza MIT para artigos, teses, currículos, presentacións e máis.",
    search: "Buscar modelos…",
    categories: "Categorías",
    all: "Todos os modelos",
    copy: "Copiar LaTeX",
    copied: "Copiado",
    cats: {
      articles: "Artigos académicos",
      theses: "Teses e libros",
      presentations: "Presentacións e pósteres",
      cv: "CVs e cartas",
      homework: "Exercicios e apuntamentos",
    },
  },
};

export default function TemplatesPage() {
  const { i18n } = useDocusaurusContext();
  const locale = COPY[i18n.currentLocale] ? i18n.currentLocale : "en";
  const copy = COPY[locale];
  const [query, setQuery] = useState("");
  const [cat, setCat] = useState(null);
  const [copiedId, setCopiedId] = useState(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return TEMPLATES.filter((t) => {
      if (cat && t.category !== cat) return false;
      if (!q) return true;
      return t.name[locale].toLowerCase().includes(q) || t.desc[locale].toLowerCase().includes(q);
    });
  }, [query, cat, locale]);

  const handleCopy = async (id, tex) => {
    try {
      await navigator.clipboard.writeText(tex);
      setCopiedId(id);
      setTimeout(() => setCopiedId(null), 2000);
    } catch {
      // Ignore clipboard restrictions.
    }
  };

  return (
    <Layout title={copy.title}>
      <main className="container margin-vert--lg" style={{ maxWidth: 1020 }}>
        <div style={{ textAlign: "center", marginBottom: "2rem" }}>
          <p style={{ fontFamily: "monospace", opacity: 0.7, marginBottom: 4 }}>
            {"{tinteiro template gallery}"}
          </p>
          <h1 style={{ fontSize: "2.2rem" }}>{copy.title}</h1>
          <p style={{ opacity: 0.8 }}>{copy.subtitle}</p>
          <input
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={copy.search}
            style={{ width: "100%", maxWidth: 520, padding: "10px 14px", fontSize: "1rem" }}
          />
        </div>

        <h2>{copy.categories}</h2>
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(auto-fill, minmax(180px, 1fr))",
            gap: "12px",
            marginBottom: "2rem",
          }}
        >
          {CATEGORIES.map((c) => (
            <button
              key={c.id}
              type="button"
              onClick={() => setCat(cat === c.id ? null : c.id)}
              className="card padding--sm"
              style={{
                cursor: "pointer",
                textAlign: "left",
                border: cat === c.id ? "2px solid var(--ifm-color-primary)" : undefined,
              }}
            >
              <div
                style={{
                  height: 54,
                  borderRadius: 6,
                  background: c.color,
                  marginBottom: 8,
                }}
              />
              <strong>{copy.cats[c.id]}</strong>
            </button>
          ))}
        </div>

        <h2>{cat ? copy.cats[cat] : copy.all}</h2>
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(auto-fill, minmax(290px, 1fr))",
            gap: "16px",
          }}
        >
          {filtered.map((item) => (
            <article key={item.id} className="card padding--md">
              <h3>{item.name[locale]}</h3>
              <p style={{ fontSize: "0.9rem", opacity: 0.85 }}>{item.desc[locale]}</p>
              <pre style={{ fontSize: "0.75rem", maxHeight: 140, overflow: "auto" }}>
                <code>{item.tex}</code>
              </pre>
              <button
                type="button"
                className="button button--primary button--sm"
                onClick={() => handleCopy(item.id, item.tex)}
              >
                {copiedId === item.id ? copy.copied : copy.copy}
              </button>
            </article>
          ))}
        </div>
      </main>
    </Layout>
  );
}
