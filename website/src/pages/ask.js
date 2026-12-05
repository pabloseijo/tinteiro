import React, { useMemo, useState } from "react";
import Layout from "@theme/Layout";
import Link from "@docusaurus/Link";
import useDocusaurusContext from "@docusaurus/useDocusaurusContext";
import indexEn from "../data/docs-index.en.json";
import indexEs from "../data/docs-index.es.json";
import indexGl from "../data/docs-index.gl.json";

const INDICES = { en: indexEn, es: indexEs, gl: indexGl };
const COPY = {
  en: {
    title: "Ask the guides",
    intro: "Search the Tinteiro guides offline with verbatim section citations.",
    placeholder: "e.g. How do I cite a source or fix compiler errors?",
    notCovered:
      "This topic is not covered in the current guides. Please ask in GitHub Discussions.",
    support: "Open GitHub Discussions",
  },
  es: {
    title: "Preguntar a las guías",
    intro: "Consulta las guías de Tinteiro sin conexión con citas exactas de cada sección.",
    placeholder: "p. ej. ¿Cómo cito una fuente o corrijo errores de compilación?",
    notCovered:
      "Este tema no aparece en las guías actuales. Puedes preguntar en GitHub Discussions.",
    support: "Abrir GitHub Discussions",
  },
  gl: {
    title: "Preguntar ás guías",
    intro: "Consulta as guías de Tinteiro sen conexión con citas exactas de cada sección.",
    placeholder: "p. ex. Como cito unha fonte ou corrixo erros de compilación?",
    notCovered: "Este tema non aparece nas guías actuais. Podes preguntar en GitHub Discussions.",
    support: "Abrir GitHub Discussions",
  },
};

function tokenize(text) {
  return (
    text
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .toLowerCase()
      .match(/\\[a-z]+|[a-z0-9]+/g) || []
  ).filter((w) => w.length >= 2);
}

export default function AskPage() {
  const { i18n } = useDocusaurusContext();
  const locale = INDICES[i18n.currentLocale] ? i18n.currentLocale : "en";
  const copy = COPY[locale];
  const sections = INDICES[locale];
  const [query, setQuery] = useState("");

  const hits = useMemo(() => {
    const terms = [...new Set(tokenize(query))];
    if (!terms.length) return null;
    const scored = sections
      .map((sec) => {
        const hayHeading = tokenize(sec.heading);
        const hayBody = tokenize(`${sec.pageTitle} ${sec.body}`);
        let score = 0;
        for (const term of terms) {
          if (hayHeading.includes(term)) score += 3;
          if (hayBody.includes(term)) score += 1;
        }
        return { sec, score };
      })
      .filter((x) => x.score >= 2)
      .sort((a, b) => b.score - a.score)
      .slice(0, 3);
    return scored;
  }, [query, sections]);

  return (
    <Layout title={copy.title}>
      <main className="container margin-vert--lg" style={{ maxWidth: 720 }}>
        <h1>{copy.title}</h1>
        <p>{copy.intro}</p>
        <input
          type="search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={copy.placeholder}
          style={{
            width: "100%",
            padding: "10px 12px",
            fontSize: "1rem",
            marginBottom: "1rem",
          }}
        />
        {hits && hits.length > 0 && (
          <div style={{ display: "grid", gap: "1rem" }}>
            {hits.map(({ sec }) => (
              <article key={sec.id} className="card padding--md">
                <h3>
                  <Link to={`/${sec.slug}${sec.anchor ? `#${sec.anchor}` : ""}`}>
                    {sec.heading}
                  </Link>
                </h3>
                <p style={{ marginBottom: 0 }}>{sec.excerpt}</p>
              </article>
            ))}
          </div>
        )}
        {hits && hits.length === 0 && (
          <div className="card padding--md">
            <p>{copy.notCovered}</p>
            <a
              className="button button--primary"
              href="https://github.com/pabloseijo/tinteiro/discussions"
            >
              {copy.support}
            </a>
          </div>
        )}
      </main>
    </Layout>
  );
}
