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
    pub built_in: bool,
    pub preview: String,
}

type BuiltIn = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

const BUILT_INS: &[BuiltIn] = &[
    (
        "blank",
        "Blank",
        &[(
            "main.tex",
            "\\documentclass{article}\n\n\\begin{document}\n\n\\end{document}\n",
        )],
    ),
    (
        "article",
        "Article",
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
        "report",
        "Report",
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
        "beamer",
        "Beamer presentation",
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
        "cvpr",
        "Two-column conference paper",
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
        "letter",
        "Formal letter",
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
        "thesis",
        "Thesis",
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
            .map(|(id, name, files)| {
                let preview = files
                    .first()
                    .map(|(_, body)| snippet_preview(body))
                    .unwrap_or_default();
                TemplateInfo {
                    id: (*id).to_owned(),
                    name: (*name).to_owned(),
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

        if let Some((_, _, files)) = BUILT_INS.iter().find(|(id, _, _)| *id == template_id) {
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
