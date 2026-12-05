//! Built-in and user-supplied LaTeX project templates.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tinteiro_core::paths::RelPath;
use tinteiro_core::project::is_ignored;
use ts_rs::TS;

use crate::adapters::atomic::write_atomic;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::services::identity::escape_latex_text;
use crate::tree::path_of;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "TemplateInfo.ts")]
pub struct TemplateInfo {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub built_in: bool,
    pub preview: String,
}

type BuiltIn = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

const BUILT_INS: &[BuiltIn] = &[
    (
        "blank",
        "Blank",
        "homework",
        "Minimal single-file article ready to write from scratch.",
        &[(
            "main.tex",
            "\\documentclass{article}\n\n\\begin{document}\n\n\\end{document}\n",
        )],
    ),
    (
        "article",
        "Article",
        "articles",
        "Standard academic article with abstract, sections, and BibTeX references.",
        &[
            (
                "main.tex",
                concat!(
                    "\\documentclass[11pt,a4paper]{article}\n",
                    "\\usepackage[utf8]{inputenc}\n",
                    "\\usepackage{amsmath,graphicx}\n\n",
                    "\\title{Article Title}\n",
                    "\\author{Author Name}\n",
                    "\\date{\\today}\n\n",
                    "\\begin{document}\n",
                    "\\maketitle\n\n",
                    "\\begin{abstract}\n",
                    "Short summary of the article.\n",
                    "\\end{abstract}\n\n",
                    "\\section{Introduction}\n",
                    "Start writing here~\\cite{example}.\n\n",
                    "\\section{Methods}\n",
                    "Describe the approach.\n\n",
                    "\\section{Conclusion}\n",
                    "Summarise the findings.\n\n",
                    "\\bibliographystyle{plain}\n",
                    "\\bibliography{refs}\n",
                    "\\end{document}\n",
                ),
            ),
            (
                "refs.bib",
                concat!(
                    "@article{example,\n",
                    "  author  = {Ada Lovelace},\n",
                    "  title   = {Notes on the Analytical Engine},\n",
                    "  journal = {Scientific Memoirs},\n",
                    "  year    = {1843}\n",
                    "}\n",
                ),
            ),
        ],
    ),
    (
        "preprint",
        "Preprint / arXiv paper",
        "articles",
        "Clean single-column preprint with theorem environments, equations, and bibliography.",
        &[(
            "main.tex",
            concat!(
                "\\documentclass[11pt,a4paper]{article}\n",
                "\\usepackage[margin=1in]{geometry}\n",
                "\\usepackage{amsmath,amssymb,amsthm,graphicx}\n\n",
                "\\newtheorem{theorem}{Theorem}\n",
                "\\newtheorem{lemma}{Lemma}\n\n",
                "\\title{Preprint Title}\n",
                "\\author{Author Name}\n",
                "\\date{\\today}\n\n",
                "\\begin{document}\n",
                "\\maketitle\n\n",
                "\\begin{abstract}\n",
                "Concise summary of the main theoretical and empirical results.\n",
                "\\end{abstract}\n\n",
                "\\section{Introduction}\n",
                "Motivate the problem and state your contributions.\n\n",
                "\\begin{theorem}\n",
                "For every $x \\in \\mathbb{R}$, we have $x^2 \\ge 0$.\n",
                "\\end{theorem}\n\n",
                "\\section{Discussion}\n",
                "Outline open questions and future work.\n",
                "\\end{document}\n",
            ),
        )],
    ),
    (
        "report",
        "Report",
        "theses",
        "Multi-file technical report with title page, table of contents, and chapters.",
        &[
            (
                "main.tex",
                concat!(
                    "\\documentclass[11pt,a4paper]{report}\n",
                    "\\usepackage[utf8]{inputenc}\n",
                    "\\usepackage{amsmath,graphicx}\n\n",
                    "\\title{Report Title}\n",
                    "\\author{Author Name}\n",
                    "\\date{\\today}\n\n",
                    "\\begin{document}\n",
                    "\\maketitle\n",
                    "\\tableofcontents\n\n",
                    "\\input{chapters/intro}\n",
                    "\\end{document}\n",
                ),
            ),
            (
                "chapters/intro.tex",
                "\\chapter{Introduction}\n\nWrite the first chapter here.\n",
            ),
        ],
    ),
    (
        "book",
        "Book",
        "theses",
        "Structured book layout with parts, chapters, frontmatter, and backmatter.",
        &[(
            "main.tex",
            concat!(
                "\\documentclass[11pt,a4paper]{book}\n",
                "\\usepackage[utf8]{inputenc}\n",
                "\\usepackage{amsmath,graphicx}\n\n",
                "\\title{Book Title}\n",
                "\\author{Author Name}\n",
                "\\date{\\today}\n\n",
                "\\begin{document}\n",
                "\\frontmatter\n",
                "\\maketitle\n",
                "\\tableofcontents\n\n",
                "\\mainmatter\n",
                "\\part{Foundations}\n",
                "\\chapter{Getting Started}\n",
                "Write the opening chapter of your book here.\n",
                "\\end{document}\n",
            ),
        )],
    ),
    (
        "beamer",
        "Beamer presentation",
        "presentations",
        "Slide deck with title slide, structured frames, and bullet lists.",
        &[(
            "main.tex",
            concat!(
                "\\documentclass{beamer}\n",
                "\\usetheme{default}\n\n",
                "\\title{Presentation Title}\n",
                "\\author{Author Name}\n",
                "\\date{\\today}\n\n",
                "\\begin{document}\n",
                "\\frame{\\titlepage}\n\n",
                "\\begin{frame}{Overview}\n",
                "  \\begin{itemize}\n",
                "    \\item First point\n",
                "    \\item Second point\n",
                "  \\end{itemize}\n",
                "\\end{frame}\n",
                "\\end{document}\n",
            ),
        )],
    ),
    (
        "poster",
        "Academic poster",
        "presentations",
        "Multi-column conference poster layout on A1 paper with clear sections.",
        &[(
            "main.tex",
            concat!(
                "\\documentclass[20pt,a4paper,landscape]{article}\n",
                "\\usepackage[margin=1.5cm]{geometry}\n",
                "\\usepackage{multicol,amsmath,graphicx}\n\n",
                "\\pagestyle{empty}\n",
                "\\begin{document}\n",
                "\\begin{center}\n",
                "  {\\Huge \\textbf{Conference Poster Title}}\\\\[0.5em]\n",
                "  {\\Large Author Name --- Department / University}\n",
                "\\end{center}\n",
                "\\vspace{1em}\n",
                "\\begin{multicols}{3}\n",
                "\\section*{1. Motivation}\n",
                "Summarise the problem visually and concisely.\n\n",
                "\\section*{2. Method}\n",
                "Highlight the key equations and diagrams.\n\n",
                "\\section*{3. Results}\n",
                "Present headline metrics and conclusions.\n",
                "\\end{multicols}\n",
                "\\end{document}\n",
            ),
        )],
    ),
    (
        "cvpr",
        "Two-column conference paper",
        "articles",
        "Dense two-column conference paper layout with abstract, experiments, and BibTeX.",
        &[
            (
                "main.tex",
                concat!(
                    "\\documentclass[10pt,twocolumn,letterpaper]{article}\n",
                    "\\usepackage[margin=1in]{geometry}\n",
                    "\\usepackage{amsmath,graphicx}\n\n",
                    "\\title{Conference Paper Title}\n",
                    "\\author{First Author \\and Second Author}\n",
                    "\\date{}\n\n",
                    "\\begin{document}\n",
                    "\\maketitle\n\n",
                    "\\begin{abstract}\n",
                    "Concise abstract of the paper.\n",
                    "\\end{abstract}\n\n",
                    "\\section{Introduction}\n",
                    "Introduce the problem and contributions~\\cite{sample}.\n\n",
                    "\\section{Experiments}\n",
                    "Present results and discussion.\n\n",
                    "\\bibliographystyle{plain}\n",
                    "\\bibliography{refs}\n",
                    "\\end{document}\n",
                ),
            ),
            (
                "refs.bib",
                concat!(
                    "@inproceedings{sample,\n",
                    "  author    = {Alan Turing},\n",
                    "  title     = {Computing Machinery and Intelligence},\n",
                    "  booktitle = {Mind},\n",
                    "  year      = {1950}\n",
                    "}\n",
                ),
            ),
        ],
    ),
    (
        "cv",
        "Academic CV / Résumé",
        "cv",
        "Clean single-page curriculum vitae with education, experience, skills, and publications.",
        &[(
            "main.tex",
            concat!(
                "\\documentclass[11pt,a4paper]{article}\n",
                "\\usepackage[margin=1.8cm]{geometry}\n",
                "\\usepackage{enumitem}\n",
                "\\pagestyle{empty}\n\n",
                "\\begin{document}\n",
                "{\\LARGE \\textbf{Author Name}}\\\\[0.3em]\n",
                "City, Country $\\cdot$ email@example.org $\\cdot$ github.com/username\n\n",
                "\\section*{Education}\n",
                "\\textbf{M.Sc. in Computer Science}, University Name \\hfill 2024--2026\n\n",
                "\\section*{Experience}\n",
                "\\textbf{Research Assistant}, Lab Name \\hfill 2025--Present\n",
                "\\begin{itemize}[leftmargin=1.2em]\n",
                "  \\item Built reproducible pipelines and published open-source tools.\n",
                "\\end{itemize}\n\n",
                "\\section*{Skills}\n",
                "Rust, TypeScript, LaTeX, Python, Linux.\n",
                "\\end{document}\n",
            ),
        )],
    ),
    (
        "letter",
        "Formal letter",
        "cv",
        "Formal cover or institutional letter with sender address, recipient, and signature.",
        &[(
            "main.tex",
            concat!(
                "\\documentclass[11pt,a4paper]{letter}\n",
                "\\usepackage[utf8]{inputenc}\n",
                "\\signature{Your Name}\n",
                "\\address{Street Address \\\\ City, Country}\n\n",
                "\\begin{document}\n",
                "\\begin{letter}{Recipient Name \\\\ Organization}\n",
                "\\opening{Dear Recipient,}\n\n",
                "Write the body of your letter here.\n\n",
                "\\closing{Sincerely,}\n",
                "\\end{letter}\n",
                "\\end{document}\n",
            ),
        )],
    ),
    (
        "homework",
        "Assignment / Lab report",
        "homework",
        "Coursework and problem-set sheet with numbered exercises and solution blocks.",
        &[(
            "main.tex",
            concat!(
                "\\documentclass[11pt,a4paper]{article}\n",
                "\\usepackage[margin=2.2cm]{geometry}\n",
                "\\usepackage{amsmath,amssymb}\n\n",
                "\\title{Course Name --- Problem Set 1}\n",
                "\\author{Author Name}\n",
                "\\date{\\today}\n\n",
                "\\begin{document}\n",
                "\\maketitle\n\n",
                "\\section*{Exercise 1}\n",
                "Compute the integral $\\int_0^1 x^2\\,dx$.\n\n",
                "\\textbf{Solution.} $\\left[\\frac{x^3}{3}\\right]_0^1 = \\frac{1}{3}$.\n\n",
                "\\section*{Exercise 2}\n",
                "State and prove the main property.\n",
                "\\end{document}\n",
            ),
        )],
    ),
    (
        "thesis",
        "Thesis",
        "theses",
        "Complete degree or doctoral thesis with frontmatter, chapters, and bibliography.",
        &[
            (
                "main.tex",
                concat!(
                    "\\documentclass[12pt,a4paper,oneside]{book}\n",
                    "\\usepackage[utf8]{inputenc}\n",
                    "\\usepackage{amsmath,graphicx}\n\n",
                    "\\title{Thesis Title}\n",
                    "\\author{Author Name}\n",
                    "\\date{\\today}\n\n",
                    "\\begin{document}\n",
                    "\\frontmatter\n",
                    "\\maketitle\n",
                    "\\tableofcontents\n\n",
                    "\\mainmatter\n",
                    "\\include{chapters/chapter1}\n\n",
                    "\\backmatter\n",
                    "\\bibliographystyle{plain}\n",
                    "\\bibliography{references}\n",
                    "\\end{document}\n",
                ),
            ),
            (
                "chapters/chapter1.tex",
                "\\chapter{Introduction}\n\nIntroduce the research problem here.\n",
            ),
            (
                "references.bib",
                "@book{knuth1984,\n  author = {Donald E. Knuth},\n  title = {The TeXbook},\n  publisher = {Addison-Wesley},\n  year = {1984}\n}\n",
            ),
        ],
    ),
];

pub struct TemplateService {
    user_dir: PathBuf,
    extra_dirs: Vec<PathBuf>,
}

impl TemplateService {
    pub fn new(user_dir: PathBuf) -> Self {
        Self::with_extra_dirs(user_dir, Vec::new())
    }

    pub fn with_extra_dirs(user_dir: PathBuf, extra_dirs: Vec<PathBuf>) -> Self {
        Self {
            user_dir,
            extra_dirs,
        }
    }

    pub fn list(&self) -> Vec<TemplateInfo> {
        let mut items: Vec<TemplateInfo> = BUILT_INS
            .iter()
            .map(|(id, name, category, description, files)| {
                let preview = files
                    .first()
                    .map(|(_, body)| snippet_preview(body))
                    .unwrap_or_default();
                TemplateInfo {
                    id: (*id).to_owned(),
                    name: (*name).to_owned(),
                    category: (*category).to_owned(),
                    description: (*description).to_owned(),
                    built_in: true,
                    preview,
                }
            })
            .collect();

        if let Ok(entries) = fs::read_dir(&self.user_dir) {
            let mut user_items: Vec<TemplateInfo> = entries
                .filter_map(Result::ok)
                .filter(|entry| entry.path().is_dir())
                .filter_map(|entry| {
                    let name = entry.file_name().to_str()?.to_owned();
                    if name.starts_with('.') || RelPath::new(&name).is_err() {
                        return None;
                    }
                    let preview = read_folder_preview(&entry.path());
                    Some(TemplateInfo {
                        id: format!("user:{name}"),
                        name,
                        category: "custom".to_owned(),
                        description: "Local user template.".to_owned(),
                        built_in: false,
                        preview,
                    })
                })
                .collect();
            user_items.sort_by_key(|a| a.name.to_lowercase());
            items.extend(user_items);
        }

        for (idx, extra_dir) in self.extra_dirs.iter().enumerate() {
            if let Ok(entries) = fs::read_dir(extra_dir) {
                let mut extra_items: Vec<TemplateInfo> = entries
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().is_dir())
                    .filter_map(|entry| {
                        let name = entry.file_name().to_str()?.to_owned();
                        if name.starts_with('.') || RelPath::new(&name).is_err() {
                            return None;
                        }
                        let preview = read_folder_preview(&entry.path());
                        Some(TemplateInfo {
                            id: format!("policy:{idx}:{name}"),
                            name,
                            category: "custom".to_owned(),
                            description: "Institutional template.".to_owned(),
                            built_in: false,
                            preview,
                        })
                    })
                    .collect();
                extra_items.sort_by_key(|a| a.name.to_lowercase());
                items.extend(extra_items);
            }
        }
        items
    }

    /// Imports a local folder into `<config>/templates/<name>/` as a reusable user template.
    pub fn import_local(&self, source_folder: &Path, name: &str) -> AppResult<TemplateInfo> {
        let trimmed = name.trim();
        let rel = RelPath::new(trimmed)?;
        if trimmed.starts_with('.') || rel.parent().is_some() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                "invalid template name",
            ));
        }
        let source = dunce::canonicalize(source_folder)?;
        if !source.is_dir() {
            return Err(AppError::new(
                ErrorCode::InvalidPath,
                format!("`{}` is not a folder", source.display()),
            ));
        }
        fs::create_dir_all(&self.user_dir)?;
        let dest = self.user_dir.join(rel.as_str());
        if dest.exists() {
            return Err(AppError::new(
                ErrorCode::AlreadyExists,
                format!("template `{trimmed}` already exists"),
            ));
        }
        fs::create_dir_all(&dest)?;
        copy_template_dir(&source, &source, None, &dest)?;
        Ok(TemplateInfo {
            id: format!("user:{trimmed}"),
            name: trimmed.to_owned(),
            category: "custom".to_owned(),
            description: "Local user template.".to_owned(),
            built_in: false,
            preview: read_folder_preview(&dest),
        })
    }

    /// Populates `destination` with `template_id`. Refuses non-empty existing folders so nothing
    /// is ever overwritten.
    pub fn populate(&self, template_id: &str, destination: &Path) -> AppResult<()> {
        self.populate_with_author(template_id, destination, None)
    }

    /// Populates `destination` with `template_id`, optionally substituting `\author{Author Name}`
    /// with a LaTeX-escaped `author`.
    pub fn populate_with_author(
        &self,
        template_id: &str,
        destination: &Path,
        author: Option<&str>,
    ) -> AppResult<()> {
        if destination.exists() {
            if !destination.is_dir() {
                return Err(AppError::new(
                    ErrorCode::AlreadyExists,
                    format!("`{}` is not a folder", destination.display()),
                ));
            }
            if fs::read_dir(destination)?.next().is_some() {
                return Err(AppError::new(
                    ErrorCode::AlreadyExists,
                    format!("`{}` is not empty", destination.display()),
                ));
            }
        } else {
            fs::create_dir_all(destination)?;
        }

        let escaped_author = author
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(escape_latex_text);

        if let Some((_, _, _, _, files)) = BUILT_INS.iter().find(|(id, ..)| *id == template_id) {
            for (rel_str, content) in *files {
                let rel = RelPath::new(rel_str)?;
                let target = path_of(destination, &rel);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let rendered = if let Some(ref name) = escaped_author {
                    content.replace("\\author{Author Name}", &format!("\\author{{{name}}}"))
                } else {
                    (*content).to_owned()
                };
                write_atomic(&target, rendered.as_bytes())?;
            }
            return Ok(());
        }

        if let Some(folder_name) = template_id.strip_prefix("user:") {
            let folder_rel = RelPath::new(folder_name)?;
            if folder_rel.parent().is_some() {
                return Err(AppError::new(
                    ErrorCode::InvalidPath,
                    "invalid user template name",
                ));
            }
            let src_root = dunce::canonicalize(self.user_dir.join(folder_rel.as_str()))?;
            let user_root = dunce::canonicalize(&self.user_dir)?;
            if !src_root.starts_with(&user_root) || !src_root.is_dir() {
                return Err(AppError::new(
                    ErrorCode::OutsideProject,
                    "template resolves outside templates folder",
                ));
            }
            copy_template_dir(&src_root, &src_root, None, destination)?;
            return Ok(());
        }

        if let Some(rest) = template_id.strip_prefix("policy:")
            && let Some((idx_str, folder_name)) = rest.split_once(':')
            && let Ok(idx) = idx_str.parse::<usize>()
            && let Some(base_dir) = self.extra_dirs.get(idx)
        {
            let folder_rel = RelPath::new(folder_name)?;
            if folder_rel.parent().is_some() {
                return Err(AppError::new(
                    ErrorCode::InvalidPath,
                    "invalid policy template name",
                ));
            }
            let src_root = dunce::canonicalize(base_dir.join(folder_rel.as_str()))?;
            let policy_root = dunce::canonicalize(base_dir)?;
            if !src_root.starts_with(&policy_root) || !src_root.is_dir() {
                return Err(AppError::new(
                    ErrorCode::OutsideProject,
                    "template resolves outside institutional templates folder",
                ));
            }
            copy_template_dir(&src_root, &src_root, None, destination)?;
            return Ok(());
        }

        Err(AppError::new(
            ErrorCode::NotFound,
            format!("unknown template `{template_id}`"),
        ))
    }
}

fn copy_template_dir(
    root: &Path,
    dir: &Path,
    prefix: Option<&RelPath>,
    dest: &Path,
) -> AppResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(rel) = prefix.map_or_else(|| RelPath::new(&name), |parent| parent.join(&name))
        else {
            continue;
        };
        if is_ignored(&rel) {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_symlink() {
            let Ok(canonical) = dunce::canonicalize(&path) else {
                continue;
            };
            if !canonical.starts_with(root) || canonical.is_dir() {
                continue;
            }
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            copy_template_dir(root, &path, Some(&rel), dest)?;
        } else if metadata.is_file() {
            let target = path_of(dest, &rel);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            write_atomic(&target, &fs::read(&path)?)?;
        }
    }
    Ok(())
}

fn snippet_preview(text: &str) -> String {
    text.lines().take(10).collect::<Vec<_>>().join("\n")
}

fn read_folder_preview(dir: &Path) -> String {
    let main = dir.join("main.tex");
    if let Ok(content) = fs::read_to_string(&main) {
        return snippet_preview(&content);
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("tex"))
                && let Ok(content) = fs::read_to_string(&path)
            {
                return snippet_preview(&content);
            }
        }
    }
    String::new()
}
