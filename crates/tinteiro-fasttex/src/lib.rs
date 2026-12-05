//! Fast in-memory Rust LaTeX-to-PDF compiler (`tinteiro-fasttex`).
//! Compiles common LaTeX documents directly to vector PDF 1.7 in a few milliseconds without
//! spawning external TeX processes, supporting headings, mixed-font inline formatting, nested
//! lists, vector tables, display/inline math (with stacked fractions, scripts and equation
//! numbers), embedded JPEG figures, BibTeX `\cite`/`\bibliography` resolution, Beamer frames,
//! `\label`/`\ref`, `\maketitle`, and `\input`/`\include`.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str};
use tinteiro_core::bib;
use tinteiro_core::paths::RelPath;
use tinteiro_core::scan::{Token, TokenKind, scan};

const PAGE_W: f32 = 595.28; // A4 width in pt
const PAGE_H: f32 = 841.89; // A4 height in pt
const MARGIN_X: f32 = 64.0;
const MARGIN_TOP: f32 = 68.0;
const MARGIN_BOTTOM: f32 = 64.0;
const BODY_W: f32 = PAGE_W - 2.0 * MARGIN_X;

#[derive(Debug, Clone)]
pub struct FastTexOutput {
    pub pdf: Vec<u8>,
    pub pages: u32,
    pub elapsed_us: u64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FontKey {
    Regular,
    Bold,
    Italic,
    Mono,
}

impl FontKey {
    fn pdf_name(self) -> Name<'static> {
        match self {
            Self::Regular => Name(b"F1"),
            Self::Bold => Name(b"F2"),
            Self::Italic => Name(b"F3"),
            Self::Mono => Name(b"F4"),
        }
    }

    fn base_font(self) -> Name<'static> {
        match self {
            Self::Regular => Name(b"Helvetica"),
            Self::Bold => Name(b"Helvetica-Bold"),
            Self::Italic => Name(b"Helvetica-Oblique"),
            Self::Mono => Name(b"Courier"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScriptKind {
    Normal,
    Super,
    Sub,
}

#[derive(Debug, Clone)]
struct Span {
    text: String,
    font: FontKey,
    script: ScriptKind,
}

impl Span {
    fn plain(text: String, font: FontKey) -> Self {
        Self {
            text,
            font,
            script: ScriptKind::Normal,
        }
    }
}

#[derive(Debug, Clone)]
struct EmbeddedJpeg {
    bytes: Vec<u8>,
    width: u32,
    height: u32,
    is_gray: bool,
}

#[derive(Debug, Clone)]
enum Block {
    PageBreak,
    FrameTitle(String),
    Title {
        title: String,
        author: String,
        date: String,
    },
    Heading {
        level: u8,
        number: String,
        text: String,
    },
    Paragraph(Vec<Span>),
    ListItem {
        depth: usize,
        marker: String,
        spans: Vec<Span>,
    },
    Math {
        raw: String,
        number: Option<u32>,
    },
    Table(Vec<Vec<String>>),
    Image {
        label: String,
        jpeg: Option<EmbeddedJpeg>,
    },
    FigureCaption(String),
}

/// Compiles a LaTeX source string (with optional project `root` for `\input`/`\include`,
/// `\bibliography`, and `\includegraphics`) directly into a vector PDF in memory.
pub fn compile_to_pdf(source: &str, root: Option<&Path>) -> FastTexOutput {
    let started = Instant::now();
    let mut warnings = Vec::new();
    let expanded = expand_includes(source, root, 0, &mut warnings);
    let blocks = parse_blocks(&expanded, root, &mut warnings);
    let (pdf, pages) = render_pdf(&blocks);
    FastTexOutput {
        pdf,
        pages,
        elapsed_us: started.elapsed().as_micros() as u64,
        warnings,
    }
}

fn expand_includes(
    source: &str,
    root: Option<&Path>,
    depth: u8,
    warnings: &mut Vec<String>,
) -> String {
    let Some(root_dir) = root else {
        return source.to_owned();
    };
    if depth >= 6 {
        return source.to_owned();
    }
    let tokens = scan(source);
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < tokens.len() {
        if let TokenKind::Command(name @ ("input" | "include")) = tokens[i].kind
            && let Some((arg, next_idx)) = read_braced(source, &tokens, i + 1)
        {
            let trimmed = arg.trim();
            let with_ext = if trimmed.ends_with(".tex") {
                trimmed.to_owned()
            } else {
                format!("{trimmed}.tex")
            };
            if let Ok(rel) = RelPath::new(&with_ext) {
                let candidate = root_dir.join(rel.as_str());
                if let Ok(child) = fs::read_to_string(&candidate) {
                    if name == "include" {
                        out.push_str("\n\n");
                    }
                    out.push_str(&expand_includes(
                        &child,
                        Some(root_dir),
                        depth + 1,
                        warnings,
                    ));
                    out.push('\n');
                    i = next_idx;
                    continue;
                }
            }
            warnings.push(format!("Could not resolve \\{name}{{{trimmed}}}"));
            i = next_idx;
            continue;
        }
        out.push_str(&source[tokens[i].start..tokens[i].end]);
        i += 1;
    }
    out
}

fn load_bib_entries(
    source: &str,
    tokens: &[Token<'_>],
    root: Option<&Path>,
) -> HashMap<String, String> {
    let mut entries = HashMap::new();
    let Some(root_dir) = root else {
        return entries;
    };
    let mut i = 0;
    while i < tokens.len() {
        if let TokenKind::Command("bibliography" | "addbibresource") = tokens[i].kind
            && let Some((arg, next)) = read_braced(source, tokens, i + 1)
        {
            for part in arg.split(',') {
                let trimmed = part.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let with_ext = if trimmed.ends_with(".bib") {
                    trimmed.to_owned()
                } else {
                    format!("{trimmed}.bib")
                };
                if let Ok(rel) = RelPath::new(&with_ext)
                    && let Ok(text) = fs::read_to_string(root_dir.join(rel.as_str()))
                {
                    for entry in bib::parse(&text) {
                        let author = if entry.author.is_empty() {
                            "Unknown"
                        } else {
                            entry.author.as_str()
                        };
                        let title = if entry.title.is_empty() {
                            entry.key.as_str()
                        } else {
                            entry.title.as_str()
                        };
                        let year = if entry.year.is_empty() {
                            String::new()
                        } else {
                            format!(" ({})", entry.year)
                        };
                        let formatted = format!("{author}. {title}{year}.");
                        entries.insert(entry.key, formatted);
                    }
                }
            }
            i = next;
            continue;
        }
        i += 1;
    }
    entries
}

fn load_image(raw_path: &str, root: Option<&Path>) -> Option<EmbeddedJpeg> {
    let root_dir = root?;
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidates = [
        trimmed.to_owned(),
        format!("{trimmed}.jpg"),
        format!("{trimmed}.jpeg"),
    ];
    for cand in candidates {
        let Ok(rel) = RelPath::new(&cand) else {
            continue;
        };
        let full = root_dir.join(rel.as_str());
        let Ok(bytes) = fs::read(&full) else {
            continue;
        };
        if bytes.len() > 15 * 1024 * 1024 {
            continue;
        }
        if let Some((width, height, is_gray)) = parse_jpeg_dimensions(&bytes) {
            return Some(EmbeddedJpeg {
                bytes,
                width,
                height,
                is_gray,
            });
        }
    }
    None
}

/// Parses width, height, and color components from a JPEG byte stream (SOF0/SOF2 markers).
fn parse_jpeg_dimensions(data: &[u8]) -> Option<(u32, u32, bool)> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return None;
    }
    let mut i = 2usize;
    while i + 3 < data.len() {
        if data[i] != 0xFF {
            return None;
        }
        while i < data.len() && data[i] == 0xFF {
            i += 1;
        }
        if i >= data.len() {
            return None;
        }
        let marker = data[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if (0xD0..=0xD8).contains(&marker) || marker == 0x01 {
            continue;
        }
        if i + 1 >= data.len() {
            return None;
        }
        let seg_len = u16::from_be_bytes([data[i], data[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > data.len() {
            return None;
        }
        if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) && seg_len >= 8 {
            let height = u16::from_be_bytes([data[i + 3], data[i + 4]]) as u32;
            let width = u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32;
            let components = data[i + 7];
            if width > 0 && height > 0 && (components == 1 || components == 3) {
                return Some((width, height, components == 1));
            }
            return None;
        }
        i += seg_len;
    }
    None
}

fn parse_blocks(source: &str, root: Option<&Path>, warnings: &mut Vec<String>) -> Vec<Block> {
    let tokens = scan(source);
    let mut title = String::new();
    let mut author = String::new();
    let mut date = String::new();
    let bib_entries = load_bib_entries(source, &tokens, root);

    // Pass 1: extract metadata & labels.
    let mut labels: HashMap<String, String> = HashMap::new();
    let mut sec = [0u32; 4];
    let mut eq_counter = 0u32;
    let mut current_num = String::new();
    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].kind {
            TokenKind::Command("title") => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    title = clean_inline(arg);
                    i = next;
                    continue;
                }
            }
            TokenKind::Command("author") => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    author = clean_inline(arg);
                    i = next;
                    continue;
                }
            }
            TokenKind::Command("date") => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    date = clean_inline(arg);
                    i = next;
                    continue;
                }
            }
            TokenKind::Command(cmd @ ("chapter" | "section" | "subsection" | "subsubsection")) => {
                let starred = is_starred(source, &tokens, i + 1);
                if !starred {
                    current_num = bump_section(&mut sec, cmd);
                }
            }
            TokenKind::Begin("equation" | "align") => {
                eq_counter += 1;
                current_num = eq_counter.to_string();
            }
            TokenKind::Command("label") => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    if !current_num.is_empty() {
                        labels.insert(arg.trim().to_owned(), current_num.clone());
                    }
                    i = next;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }

    // Pass 2: build document blocks inside \begin{document}...\end{document} (or full text).
    let start_idx = tokens
        .iter()
        .position(|t| t.kind == TokenKind::Begin("document"))
        .map_or(0, |idx| idx + 1);
    let end_idx = tokens
        .iter()
        .rposition(|t| t.kind == TokenKind::End("document"))
        .filter(|&idx| idx >= start_idx)
        .unwrap_or(tokens.len());

    let mut blocks = Vec::new();
    let mut para: Vec<Span> = Vec::new();
    let mut sec = [0u32; 4];
    let mut eq_num = 0u32;
    let mut list_stack: Vec<(bool, u32)> = Vec::new(); // (ordered, counter)
    let mut pending_item: Option<(usize, String)> = None;
    let mut cited_order: Vec<String> = Vec::new();
    let mut cite_numbers: HashMap<String, usize> = HashMap::new();
    let mut manual_bib: Vec<(String, String)> = Vec::new();
    let mut in_frame = false;

    let flush_para = |blocks: &mut Vec<Block>,
                      para: &mut Vec<Span>,
                      pending_item: &mut Option<(usize, String)>| {
        let trimmed = trim_spans(std::mem::take(para));
        if let Some((depth, marker)) = pending_item.take() {
            if !trimmed.is_empty() {
                blocks.push(Block::ListItem {
                    depth,
                    marker,
                    spans: trimmed,
                });
            }
        } else if !trimmed.is_empty() {
            blocks.push(Block::Paragraph(trimmed));
        }
    };

    i = start_idx;
    while i < end_idx {
        match tokens[i].kind {
            TokenKind::Comment => {
                i += 1;
            }
            TokenKind::Verbatim => {
                flush_para(&mut blocks, &mut para, &mut pending_item);
                let raw = source[tokens[i].start..tokens[i].end].trim();
                if !raw.is_empty() {
                    blocks.push(Block::Paragraph(vec![Span::plain(
                        raw.to_owned(),
                        FontKey::Mono,
                    )]));
                }
                i += 1;
            }
            TokenKind::Begin(env) => {
                if matches!(env, "itemize" | "enumerate") {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    list_stack.push((env == "enumerate", 0));
                    i += 1;
                } else if env == "frame" {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    if in_frame || !blocks.is_empty() {
                        blocks.push(Block::PageBreak);
                    }
                    in_frame = true;
                    if let Some((arg, next)) = read_braced_skip_opt(source, &tokens, i + 1, end_idx)
                    {
                        let t = clean_inline(arg);
                        if !t.is_empty() {
                            blocks.push(Block::FrameTitle(t));
                        }
                        i = next;
                        continue;
                    }
                    i += 1;
                } else if matches!(env, "equation" | "equation*" | "align" | "align*") {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    if let Some(end_env) = find_end(&tokens, i + 1, end_idx, env) {
                        let raw = &source[tokens[i].end..tokens[end_env].start];
                        let number = if env.ends_with('*') {
                            None
                        } else {
                            eq_num += 1;
                            Some(eq_num)
                        };
                        if !raw.trim().is_empty() {
                            blocks.push(Block::Math {
                                raw: raw.trim().to_owned(),
                                number,
                            });
                        }
                        i = end_env + 1;
                        continue;
                    }
                    i += 1;
                } else if env == "tabular" {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    if let Some(end_env) = find_end(&tokens, i + 1, end_idx, env) {
                        let mut body_i = i + 1;
                        if let Some((_, next)) = read_braced(source, &tokens, body_i) {
                            body_i = next;
                        }
                        let body = &source[tokens.get(body_i).map_or(tokens[i].end, |t| t.start)
                            ..tokens[end_env].start];
                        let rows = parse_simple_table(body);
                        if !rows.is_empty() {
                            blocks.push(Block::Table(rows));
                        }
                        i = end_env + 1;
                        continue;
                    }
                    i += 1;
                } else if env == "thebibliography" {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    if let Some(end_env) = find_end(&tokens, i + 1, end_idx, env) {
                        let body = &source[tokens[i].end..tokens[end_env].start];
                        parse_manual_bib(body, &mut manual_bib);
                        i = end_env + 1;
                        continue;
                    }
                    i += 1;
                } else if env == "abstract" {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    blocks.push(Block::Heading {
                        level: 3,
                        number: String::new(),
                        text: "Abstract".to_owned(),
                    });
                    i += 1;
                } else {
                    i += 1;
                }
            }
            TokenKind::End(env) => {
                if matches!(env, "itemize" | "enumerate") {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    list_stack.pop();
                } else if env == "abstract" || env == "frame" {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                }
                i += 1;
            }
            TokenKind::MathShift => {
                let delim = &source[tokens[i].start..tokens[i].end];
                if let Some(close) = find_math_close(source, &tokens, i + 1, end_idx, delim) {
                    let raw = &source[tokens[i].end..tokens[close].start];
                    if delim == "$$" {
                        flush_para(&mut blocks, &mut para, &mut pending_item);
                        if !raw.trim().is_empty() {
                            blocks.push(Block::Math {
                                raw: raw.trim().to_owned(),
                                number: None,
                            });
                        }
                    } else {
                        push_math_spans(&mut para, raw);
                    }
                    i = close + 1;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("[") => {
                if let Some(close) = find_cmd(&tokens, i + 1, end_idx, "]") {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    let raw = &source[tokens[i].end..tokens[close].start];
                    if !raw.trim().is_empty() {
                        blocks.push(Block::Math {
                            raw: raw.trim().to_owned(),
                            number: None,
                        });
                    }
                    i = close + 1;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("maketitle" | "titlepage") => {
                flush_para(&mut blocks, &mut para, &mut pending_item);
                if !title.is_empty() || !author.is_empty() {
                    blocks.push(Block::Title {
                        title: title.clone(),
                        author: author.clone(),
                        date: date.clone(),
                    });
                }
                i += 1;
            }
            TokenKind::Command("frametitle") => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    let t = clean_inline(arg);
                    if !t.is_empty() {
                        blocks.push(Block::FrameTitle(t));
                    }
                    i = next;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("newpage" | "clearpage") => {
                flush_para(&mut blocks, &mut para, &mut pending_item);
                blocks.push(Block::PageBreak);
                i += 1;
            }
            TokenKind::Command(
                cmd @ ("part" | "chapter" | "section" | "subsection" | "subsubsection"),
            ) => {
                let starred = is_starred(source, &tokens, i + 1);
                if let Some((arg, next)) = read_braced_skip_opt(source, &tokens, i + 1, end_idx) {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    let level = match cmd {
                        "part" | "chapter" => 1,
                        "section" => 2,
                        "subsection" => 3,
                        _ => 4,
                    };
                    let number = if starred {
                        String::new()
                    } else {
                        bump_section(&mut sec, cmd)
                    };
                    blocks.push(Block::Heading {
                        level,
                        number,
                        text: clean_inline(arg),
                    });
                    i = next;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command(cmd @ ("textbf" | "emph" | "textit" | "texttt" | "underline")) => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    let font = match cmd {
                        "textbf" => FontKey::Bold,
                        "texttt" => FontKey::Mono,
                        "underline" => FontKey::Regular,
                        _ => FontKey::Italic,
                    };
                    push_span(&mut para, clean_inline(arg), font);
                    i = next;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("item") => {
                flush_para(&mut blocks, &mut para, &mut pending_item);
                let depth = list_stack.len().max(1);
                let marker = if let Some((ordered, count)) = list_stack.last_mut() {
                    if *ordered {
                        *count += 1;
                        match depth {
                            1 => format!("{count}."),
                            2 => {
                                let letter = (b'a' + ((*count - 1) % 26) as u8) as char;
                                format!("({letter})")
                            }
                            _ => format!("{count})"),
                        }
                    } else {
                        match depth {
                            1 => "•".to_owned(),
                            2 => "-".to_owned(),
                            _ => "*".to_owned(),
                        }
                    }
                } else {
                    "•".to_owned()
                };
                pending_item = Some((depth, marker));
                i += 1;
            }
            TokenKind::Command(cmd @ ("ref" | "eqref" | "cref")) => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    let key = arg.trim();
                    let val = labels.get(key).map_or("??", String::as_str);
                    let text = if cmd == "eqref" {
                        format!("({val})")
                    } else {
                        val.to_owned()
                    };
                    push_span(&mut para, text, FontKey::Regular);
                    i = next;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("cite" | "citep" | "citet") => {
                if let Some((arg, next)) = read_braced_skip_opt(source, &tokens, i + 1, end_idx) {
                    let mut nums = Vec::new();
                    for raw_key in arg.split(',') {
                        let key = raw_key.trim();
                        if key.is_empty() {
                            continue;
                        }
                        if bib_entries.contains_key(key) || manual_bib.iter().any(|(k, _)| k == key)
                        {
                            let n = *cite_numbers.entry(key.to_owned()).or_insert_with(|| {
                                cited_order.push(key.to_owned());
                                cited_order.len()
                            });
                            nums.push(n.to_string());
                        } else {
                            nums.push(key.to_owned());
                        }
                    }
                    push_span(
                        &mut para,
                        format!("[{}]", nums.join(", ")),
                        FontKey::Regular,
                    );
                    i = next;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("includegraphics") => {
                if let Some((arg, next)) = read_braced_skip_opt(source, &tokens, i + 1, end_idx) {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    let label = arg.trim().to_owned();
                    let jpeg = load_image(&label, root);
                    if jpeg.is_none() && root.is_some() {
                        warnings.push(format!(
                            "FastTeX placeholder for non-JPEG or missing image '{label}'"
                        ));
                    }
                    blocks.push(Block::Image { label, jpeg });
                    i = next;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("caption") => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    blocks.push(Block::FigureCaption(clean_inline(arg)));
                    i = next;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("\\") => {
                flush_para(&mut blocks, &mut para, &mut pending_item);
                i += 1;
            }
            TokenKind::Command(sym @ ("%" | "&" | "$" | "#" | "_" | "{" | "}")) => {
                push_span(&mut para, sym.to_owned(), FontKey::Regular);
                i += 1;
            }
            TokenKind::Command(
                "label" | "bibliography" | "bibliographystyle" | "centering" | "vspace" | "hspace"
                | "printbibliography",
            ) => {
                if let Some((_, next)) = read_braced(source, &tokens, i + 1) {
                    i = next;
                } else {
                    i += 1;
                }
            }
            TokenKind::Text => {
                let raw = &source[tokens[i].start..tokens[i].end];
                let normalized = raw.replace("\r\n", "\n");
                let mut first = true;
                for segment in normalized.split("\n\n") {
                    if !first {
                        flush_para(&mut blocks, &mut para, &mut pending_item);
                    }
                    first = false;
                    let collapsed = collapse_ws(segment);
                    if !collapsed.is_empty() {
                        push_span(&mut para, collapsed, FontKey::Regular);
                    }
                }
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    flush_para(&mut blocks, &mut para, &mut pending_item);

    // Append References section if any citations were resolved from .bib or thebibliography.
    if !cited_order.is_empty() || !manual_bib.is_empty() {
        blocks.push(Block::Heading {
            level: 2,
            number: String::new(),
            text: "References".to_owned(),
        });
        if !cited_order.is_empty() {
            for (idx, key) in cited_order.iter().enumerate() {
                if let Some(desc) = bib_entries.get(key) {
                    blocks.push(Block::ListItem {
                        depth: 1,
                        marker: format!("[{}]", idx + 1),
                        spans: vec![Span::plain(desc.clone(), FontKey::Regular)],
                    });
                }
            }
        }
        for (idx, (_key, desc)) in manual_bib.iter().enumerate() {
            blocks.push(Block::ListItem {
                depth: 1,
                marker: format!("[{}]", cited_order.len() + idx + 1),
                spans: vec![Span::plain(desc.clone(), FontKey::Regular)],
            });
        }
    }

    blocks
}

fn parse_manual_bib(body: &str, out: &mut Vec<(String, String)>) {
    for chunk in body.split("\\bibitem").skip(1) {
        let trimmed = chunk.trim();
        if let Some(rest) = trimmed.strip_prefix('{')
            && let Some(close) = rest.find('}')
        {
            let key = rest[..close].trim().to_owned();
            let desc = clean_inline(&rest[close + 1..]);
            if !key.is_empty() && !desc.is_empty() {
                out.push((key, desc));
            }
        }
    }
}

fn render_pdf(blocks: &[Block]) -> (Vec<u8>, u32) {
    let mut pages_content: Vec<Content> = Vec::new();
    let mut content = Content::new();
    let mut y = PAGE_H - MARGIN_TOP;
    let mut images: Vec<EmbeddedJpeg> = Vec::new();

    let new_page = |pages_content: &mut Vec<Content>, content: &mut Content, y: &mut f32| {
        pages_content.push(std::mem::replace(content, Content::new()));
        *y = PAGE_H - MARGIN_TOP;
    };

    let ensure_space =
        |needed: f32, pages_content: &mut Vec<Content>, content: &mut Content, y: &mut f32| {
            if *y - needed < MARGIN_BOTTOM {
                new_page(pages_content, content, y);
            }
        };

    for block in blocks {
        match block {
            Block::PageBreak => {
                if y < PAGE_H - MARGIN_TOP - 2.0 {
                    new_page(&mut pages_content, &mut content, &mut y);
                }
            }
            Block::FrameTitle(title) => {
                ensure_space(40.0, &mut pages_content, &mut content, &mut y);
                content.save_state();
                content.set_fill_rgb(0.15, 0.30, 0.56);
                content.rect(MARGIN_X - 8.0, y - 6.0, BODY_W + 16.0, 26.0);
                content.fill_nonzero();
                content.set_fill_rgb(1.0, 1.0, 1.0);
                draw_text(&mut content, FontKey::Bold, 14.0, MARGIN_X, y + 2.0, title);
                content.restore_state();
                y -= 34.0;
            }
            Block::Title {
                title,
                author,
                date,
            } => {
                if !title.is_empty() {
                    for line in wrap_text(title, 18.0, BODY_W) {
                        ensure_space(24.0, &mut pages_content, &mut content, &mut y);
                        draw_text(&mut content, FontKey::Bold, 18.0, MARGIN_X, y, &line);
                        y -= 24.0;
                    }
                    y -= 4.0;
                }
                if !author.is_empty() {
                    ensure_space(16.0, &mut pages_content, &mut content, &mut y);
                    draw_text(&mut content, FontKey::Italic, 11.5, MARGIN_X, y, author);
                    y -= 16.0;
                }
                if !date.is_empty() {
                    ensure_space(14.0, &mut pages_content, &mut content, &mut y);
                    draw_text(&mut content, FontKey::Regular, 10.0, MARGIN_X, y, date);
                    y -= 14.0;
                }
                draw_rule(&mut content, MARGIN_X, y + 4.0, BODY_W, 0.6);
                y -= 12.0;
            }
            Block::Heading {
                level,
                number,
                text,
            } => {
                let (size, gap_before, gap_after) = match level {
                    1 => (16.0, 14.0, 8.0),
                    2 => (13.5, 12.0, 6.0),
                    3 => (11.5, 10.0, 4.0),
                    _ => (10.5, 8.0, 4.0),
                };
                y -= gap_before;
                let full = if number.is_empty() {
                    text.clone()
                } else {
                    format!("{number}  {text}")
                };
                for line in wrap_text(&full, size, BODY_W) {
                    ensure_space(size * 1.4, &mut pages_content, &mut content, &mut y);
                    draw_text(&mut content, FontKey::Bold, size, MARGIN_X, y, &line);
                    y -= size * 1.35;
                }
                y -= gap_after;
            }
            Block::Paragraph(spans) => {
                let lines = layout_spans(spans, 10.5, BODY_W);
                for line in lines {
                    ensure_space(14.5, &mut pages_content, &mut content, &mut y);
                    draw_span_line(&mut content, MARGIN_X, y, 10.5, &line);
                    y -= 14.5;
                }
                y -= 6.0;
            }
            Block::ListItem {
                depth,
                marker,
                spans,
            } => {
                let indent = (18.0 * (*depth as f32)).min(90.0);
                let marker_x = MARGIN_X + indent - 14.0;
                let lines = layout_spans(spans, 10.5, BODY_W - indent);
                for (idx, line) in lines.iter().enumerate() {
                    ensure_space(14.5, &mut pages_content, &mut content, &mut y);
                    if idx == 0 {
                        draw_text(&mut content, FontKey::Bold, 10.5, marker_x, y, marker);
                    }
                    draw_span_line(&mut content, MARGIN_X + indent, y, 10.5, line);
                    y -= 14.5;
                }
                y -= 3.0;
            }
            Block::Math { raw, number } => {
                y -= 6.0;
                if let Some((prefix, num_expr, den_expr, suffix)) = extract_display_fraction(raw) {
                    ensure_space(34.0, &mut pages_content, &mut content, &mut y);
                    let mut x = MARGIN_X + 28.0;
                    if !prefix.is_empty() {
                        draw_text(&mut content, FontKey::Italic, 11.0, x, y - 6.0, &prefix);
                        x += approx_width(&prefix, 11.0) + 6.0;
                    }
                    let num_w = approx_width(&num_expr, 9.5);
                    let den_w = approx_width(&den_expr, 9.5);
                    let bar_w = num_w.max(den_w).max(20.0) + 8.0;
                    draw_text(
                        &mut content,
                        FontKey::Italic,
                        9.5,
                        x + (bar_w - num_w) / 2.0,
                        y + 2.0,
                        &num_expr,
                    );
                    draw_rule(&mut content, x, y - 2.0, bar_w, 0.7);
                    draw_text(
                        &mut content,
                        FontKey::Italic,
                        9.5,
                        x + (bar_w - den_w) / 2.0,
                        y - 13.0,
                        &den_expr,
                    );
                    x += bar_w + 6.0;
                    if !suffix.is_empty() {
                        draw_text(&mut content, FontKey::Italic, 11.0, x, y - 6.0, &suffix);
                    }
                    if let Some(n) = number {
                        let tag = format!("({n})");
                        draw_text(
                            &mut content,
                            FontKey::Regular,
                            10.0,
                            PAGE_W - MARGIN_X - approx_width(&tag, 10.0),
                            y - 6.0,
                            &tag,
                        );
                    }
                    y -= 28.0;
                } else {
                    let mut math_spans = Vec::new();
                    push_math_spans(&mut math_spans, raw);
                    let lines = layout_spans(&math_spans, 11.0, BODY_W - 64.0);
                    for (idx, line) in lines.iter().enumerate() {
                        ensure_space(16.0, &mut pages_content, &mut content, &mut y);
                        draw_span_line(&mut content, MARGIN_X + 28.0, y, 11.0, line);
                        if idx == 0
                            && let Some(n) = number
                        {
                            let tag = format!("({n})");
                            draw_text(
                                &mut content,
                                FontKey::Regular,
                                10.0,
                                PAGE_W - MARGIN_X - approx_width(&tag, 10.0),
                                y,
                                &tag,
                            );
                        }
                        y -= 16.0;
                    }
                }
                y -= 6.0;
            }
            Block::Table(rows) => {
                let cols = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
                let col_w = BODY_W / cols as f32;
                y -= 6.0;
                ensure_space(20.0, &mut pages_content, &mut content, &mut y);
                draw_rule(&mut content, MARGIN_X, y + 11.0, BODY_W, 0.9);
                for (row_idx, row) in rows.iter().enumerate() {
                    ensure_space(16.0, &mut pages_content, &mut content, &mut y);
                    let font = if row_idx == 0 {
                        FontKey::Bold
                    } else {
                        FontKey::Regular
                    };
                    for (col_idx, cell) in row.iter().enumerate() {
                        let x = MARGIN_X + col_idx as f32 * col_w + 3.0;
                        draw_text(&mut content, font, 9.5, x, y, cell);
                    }
                    if row_idx == 0 {
                        draw_rule(&mut content, MARGIN_X, y - 4.0, BODY_W, 0.5);
                    }
                    y -= 15.5;
                }
                draw_rule(&mut content, MARGIN_X, y + 11.0, BODY_W, 0.9);
                y -= 8.0;
            }
            Block::Image { label, jpeg } => {
                if let Some(img) = jpeg {
                    let max_w = BODY_W * 0.85;
                    let max_h = 240.0f32;
                    let aspect = img.width as f32 / img.height.max(1) as f32;
                    let (mut draw_w, mut draw_h) = (max_w, max_w / aspect);
                    if draw_h > max_h {
                        draw_h = max_h;
                        draw_w = draw_h * aspect;
                    }
                    ensure_space(draw_h + 14.0, &mut pages_content, &mut content, &mut y);
                    let img_idx = images.len();
                    images.push(img.clone());
                    let x = MARGIN_X + (BODY_W - draw_w) / 2.0;
                    let img_y = y - draw_h;
                    let img_name = format!("Im{img_idx}");
                    content.save_state();
                    content.transform([draw_w, 0.0, 0.0, draw_h, x, img_y]);
                    content.x_object(Name(img_name.as_bytes()));
                    content.restore_state();
                    y = img_y - 12.0;
                } else {
                    let box_h = 54.0;
                    ensure_space(box_h + 12.0, &mut pages_content, &mut content, &mut y);
                    content.save_state();
                    content.set_stroke_rgb(0.65, 0.68, 0.74);
                    content.set_line_width(0.75);
                    content.rect(MARGIN_X, y - box_h + 10.0, BODY_W, box_h);
                    content.stroke();
                    content.restore_state();
                    draw_text(
                        &mut content,
                        FontKey::Italic,
                        9.5,
                        MARGIN_X + 12.0,
                        y - 18.0,
                        &format!("[Figure: {label}]"),
                    );
                    y -= box_h + 8.0;
                }
            }
            Block::FigureCaption(caption) => {
                ensure_space(16.0, &mut pages_content, &mut content, &mut y);
                draw_text(&mut content, FontKey::Italic, 9.5, MARGIN_X, y, caption);
                y -= 18.0;
            }
        }
    }
    pages_content.push(content);

    // Stamp page numbers at the bottom center of each page.
    let page_count = pages_content.len() as u32;
    for (idx, page_c) in pages_content.iter_mut().enumerate() {
        let label = format!("{}", idx + 1);
        draw_text(
            page_c,
            FontKey::Regular,
            9.0,
            PAGE_W / 2.0 - 4.0,
            32.0,
            &label,
        );
    }

    // Assemble PDF 1.7 document.
    let mut pdf = Pdf::new();
    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let font_ids = [
        (FontKey::Regular, Ref::new(3)),
        (FontKey::Bold, Ref::new(4)),
        (FontKey::Italic, Ref::new(5)),
        (FontKey::Mono, Ref::new(6)),
    ];

    let mut next_ref = 7i32;
    let mut image_refs = Vec::with_capacity(images.len());
    for img in &images {
        let id = Ref::new(next_ref);
        next_ref += 1;
        let mut xobj = pdf.image_xobject(id, &img.bytes);
        xobj.filter(Filter::DctDecode);
        xobj.width(img.width as i32);
        xobj.height(img.height as i32);
        if img.is_gray {
            xobj.color_space().device_gray();
        } else {
            xobj.color_space().device_rgb();
        }
        xobj.bits_per_component(8);
        xobj.finish();
        image_refs.push(id);
    }

    let mut page_ids = Vec::with_capacity(pages_content.len());
    let mut stream_pairs = Vec::with_capacity(pages_content.len());
    for page_c in pages_content {
        let page_id = Ref::new(next_ref);
        next_ref += 1;
        let content_id = Ref::new(next_ref);
        next_ref += 1;
        page_ids.push(page_id);
        stream_pairs.push((page_id, content_id, page_c.finish()));
    }

    pdf.catalog(catalog_id).pages(page_tree_id);
    pdf.pages(page_tree_id)
        .kids(page_ids.iter().copied())
        .count(page_ids.len() as i32);

    for (key, id) in font_ids {
        let mut f = pdf.type1_font(id);
        f.base_font(key.base_font());
        f.encoding_predefined(Name(b"WinAnsiEncoding"));
    }

    for (page_id, content_id, bytes) in stream_pairs {
        let mut page = pdf.page(page_id);
        page.media_box(Rect::new(0.0, 0.0, PAGE_W, PAGE_H));
        page.parent(page_tree_id);
        page.contents(content_id);
        let mut resources = page.resources();
        let mut fonts = resources.fonts();
        for (key, id) in font_ids {
            fonts.pair(key.pdf_name(), id);
        }
        fonts.finish();
        if !image_refs.is_empty() {
            let mut xobjs = resources.x_objects();
            for (idx, id) in image_refs.iter().enumerate() {
                let name = format!("Im{idx}");
                xobjs.pair(Name(name.as_bytes()), *id);
            }
            xobjs.finish();
        }
        resources.finish();
        page.finish();

        pdf.stream(content_id, &bytes);
    }

    (pdf.finish(), page_count)
}

fn draw_rule(content: &mut Content, x: f32, y: f32, width: f32, thickness: f32) {
    content.save_state();
    content.set_line_width(thickness);
    content.set_stroke_rgb(0.25, 0.28, 0.34);
    content.move_to(x, y);
    content.line_to(x + width, y);
    content.stroke();
    content.restore_state();
}

fn draw_text(content: &mut Content, font: FontKey, size: f32, x: f32, y: f32, text: &str) {
    let encoded = to_winansi(text);
    content.begin_text();
    content.set_font(font.pdf_name(), size);
    content.next_line(x, y);
    content.show(Str(&encoded));
    content.end_text();
}

fn draw_span_line(content: &mut Content, start_x: f32, y: f32, base_size: f32, line: &[Span]) {
    let mut x = start_x;
    for (idx, span) in line.iter().enumerate() {
        let (size, y_off) = match span.script {
            ScriptKind::Normal => (base_size, 0.0),
            ScriptKind::Super => (base_size * 0.72, base_size * 0.36),
            ScriptKind::Sub => (base_size * 0.72, -base_size * 0.22),
        };
        if idx > 0
            && span.script == ScriptKind::Normal
            && !span
                .text
                .starts_with([' ', '.', ',', ';', ':', ')', ']', '!', '?'])
        {
            x += base_size * 0.26;
        }
        draw_text(content, span.font, size, x, y + y_off, &span.text);
        x += approx_width(&span.text, size);
    }
}

fn layout_spans(spans: &[Span], base_size: f32, max_w: f32) -> Vec<Vec<Span>> {
    let mut lines: Vec<Vec<Span>> = Vec::new();
    let mut current: Vec<Span> = Vec::new();
    let mut current_w = 0.0f32;

    for span in spans {
        let size = match span.script {
            ScriptKind::Normal => base_size,
            ScriptKind::Super | ScriptKind::Sub => base_size * 0.72,
        };
        if span.script != ScriptKind::Normal {
            let w = approx_width(&span.text, size);
            if current_w + w > max_w && !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current_w = 0.0;
            }
            current.push(span.clone());
            current_w += w;
            continue;
        }
        for word in span.text.split_whitespace() {
            let word_w = approx_width(word, size);
            let gap = if current.is_empty() {
                0.0
            } else {
                base_size * 0.26
            };
            if current_w + gap + word_w > max_w && !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current_w = 0.0;
            }
            if let Some(last) = current.last_mut()
                && last.font == span.font
                && last.script == ScriptKind::Normal
            {
                if !word.starts_with(['.', ',', ';', ':', ')', ']', '!', '?']) {
                    last.text.push(' ');
                    current_w += base_size * 0.26;
                }
                last.text.push_str(word);
                current_w += word_w;
            } else {
                current.push(Span::plain(word.to_owned(), span.font));
                current_w += gap + word_w;
            }
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn approx_width(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|ch| match ch {
            'i' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' | '|' => size * 0.28,
            'm' | 'w' | 'M' | 'W' => size * 0.78,
            ' ' => size * 0.28,
            _ => size * 0.52,
        })
        .sum()
}

/// Maps UTF-8 text (including Spanish/Galician accents and ñ) to WinAnsi bytes for Type1 fonts.
fn to_winansi(text: &str) -> Vec<u8> {
    text.chars()
        .map(|ch| {
            let code = ch as u32;
            if (0x20..=0x7e).contains(&code) || (0xa0..=0xff).contains(&code) {
                code as u8
            } else {
                match ch {
                    '—' | '–' => b'-',
                    '“' | '”' => b'"',
                    '‘' | '’' => b'\'',
                    '…' => b'.',
                    '•' => 0x95,
                    '×' => 0xd7,
                    '±' => 0xb1,
                    '÷' => 0xf7,
                    '·' => 0xb7,
                    _ => b'?',
                }
            }
        })
        .collect()
}

fn wrap_text(text: &str, size: f32, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut cur_w = 0.0f32;
    let space_w = size * 0.28;
    for word in text.split_whitespace() {
        let w = approx_width(word, size);
        if current.is_empty() {
            current.push_str(word);
            cur_w = w;
        } else if cur_w + space_w + w <= max_w {
            current.push(' ');
            current.push_str(word);
            cur_w += space_w + w;
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
            cur_w = w;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn push_span(para: &mut Vec<Span>, text: String, font: FontKey) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = para.last_mut()
        && last.font == font
        && last.script == ScriptKind::Normal
    {
        if !last.text.ends_with(' ')
            && !text.starts_with([' ', '.', ',', ';', ':', ')', ']', '!', '?'])
        {
            last.text.push(' ');
        }
        last.text.push_str(&text);
    } else {
        para.push(Span::plain(text, font));
    }
}

fn trim_spans(spans: Vec<Span>) -> Vec<Span> {
    spans
        .into_iter()
        .filter(|s| !s.text.trim().is_empty())
        .collect()
}

fn clean_inline(raw: &str) -> String {
    let mut s = raw
        .replace("\\today", "")
        .replace("\\and", ", ")
        .replace('~', " ")
        .replace("\\&", "&")
        .replace("\\%", "%")
        .replace("\\_", "_");
    s = collapse_ws(&s);
    s.trim().to_owned()
}

fn collapse_ws(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_ws = false;
    for ch in input.chars() {
        let is_ws = ch.is_whitespace() || ch == '~';
        if is_ws {
            if !prev_ws {
                out.push(' ');
            }
            prev_ws = true;
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    out
}

fn replace_math_symbols(raw: &str) -> String {
    let mut s = raw.to_owned();
    let table = [
        ("\\times", " × "),
        ("\\cdot", " · "),
        ("\\pm", " ± "),
        ("\\div", " ÷ "),
        ("\\leq", " <= "),
        ("\\le", " <= "),
        ("\\geq", " >= "),
        ("\\ge", " >= "),
        ("\\neq", " != "),
        ("\\approx", " ~= "),
        ("\\equiv", " == "),
        ("\\to", " -> "),
        ("\\rightarrow", " -> "),
        ("\\leftarrow", " <- "),
        ("\\Rightarrow", " => "),
        ("\\infty", "inf"),
        ("\\sum", "Sum"),
        ("\\prod", "Prod"),
        ("\\int", "Int"),
        ("\\partial", "d"),
        ("\\nabla", "grad"),
        ("\\forall", "forall "),
        ("\\exists", "exists "),
        ("\\in", " in "),
        ("\\alpha", "alpha"),
        ("\\beta", "beta"),
        ("\\gamma", "gamma"),
        ("\\delta", "delta"),
        ("\\epsilon", "eps"),
        ("\\varepsilon", "eps"),
        ("\\theta", "theta"),
        ("\\lambda", "lambda"),
        ("\\mu", "mu"),
        ("\\pi", "pi"),
        ("\\sigma", "sigma"),
        ("\\omega", "omega"),
        ("\\Delta", "Delta"),
        ("\\Sigma", "Sigma"),
        ("\\Omega", "Omega"),
        ("\\left", ""),
        ("\\right", ""),
        ("\\,", " "),
        ("\\;", " "),
        ("\\quad", "  "),
    ];
    for (pat, rep) in table {
        s = s.replace(pat, rep);
    }
    // Flatten \frac{a}{b} -> (a)/(b) for inline use and \sqrt{x} -> sqrt(x).
    while let Some(pos) = s.find("\\frac{") {
        if let Some((num, after_num)) = take_brace_group(&s[pos + 5..])
            && let Some((den, after_den)) = take_brace_group(after_num.trim_start())
        {
            let replacement = format!("({num})/({den})");
            s = format!("{}{replacement}{after_den}", &s[..pos]);
            continue;
        }
        break;
    }
    while let Some(pos) = s.find("\\sqrt{") {
        if let Some((inner, rest)) = take_brace_group(&s[pos + 5..]) {
            s = format!("{}sqrt({inner}){rest}", &s[..pos]);
            continue;
        }
        break;
    }
    collapse_ws(&s).trim().to_owned()
}

fn take_brace_group(s: &str) -> Option<(&str, &str)> {
    let rest = s.strip_prefix('{')?;
    let mut depth = 1usize;
    for (idx, ch) in rest.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((&rest[..idx], &rest[idx + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

/// Extracts a single top-level `\frac{num}{den}` from a display equation for stacked rendering.
fn extract_display_fraction(raw: &str) -> Option<(String, String, String, String)> {
    let pos = raw.find("\\frac{")?;
    let (num, after_num) = take_brace_group(&raw[pos + 5..])?;
    let (den, after_den) = take_brace_group(after_num.trim_start())?;
    let prefix = replace_math_symbols(&raw[..pos]);
    let num_s = replace_math_symbols(num);
    let den_s = replace_math_symbols(den);
    let suffix = replace_math_symbols(after_den);
    Some((prefix, num_s, den_s, suffix))
}

/// Splits a math expression into italic normal, superscript (`^`), and subscript (`_`) spans.
fn push_math_spans(para: &mut Vec<Span>, raw: &str) {
    let cleaned = replace_math_symbols(raw);
    let mut buf = String::new();
    let chars: Vec<char> = cleaned.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if (ch == '^' || ch == '_') && i + 1 < chars.len() {
            if !buf.is_empty() {
                para.push(Span::plain(std::mem::take(&mut buf), FontKey::Italic));
            }
            let script = if ch == '^' {
                ScriptKind::Super
            } else {
                ScriptKind::Sub
            };
            i += 1;
            let mut arg = String::new();
            if chars[i] == '{' {
                i += 1;
                let mut depth = 1usize;
                while i < chars.len() && depth > 0 {
                    if chars[i] == '{' {
                        depth += 1;
                    } else if chars[i] == '}' {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    arg.push(chars[i]);
                    i += 1;
                }
            } else {
                arg.push(chars[i]);
                i += 1;
            }
            if !arg.is_empty() {
                para.push(Span {
                    text: arg,
                    font: FontKey::Italic,
                    script,
                });
            }
            continue;
        }
        if ch != '{' && ch != '}' {
            buf.push(ch);
        }
        i += 1;
    }
    if !buf.is_empty() {
        para.push(Span::plain(buf, FontKey::Italic));
    }
}

fn parse_simple_table(body: &str) -> Vec<Vec<String>> {
    body.replace("\\hline", "")
        .replace("\\toprule", "")
        .replace("\\midrule", "")
        .replace("\\bottomrule", "")
        .split("\\\\")
        .filter_map(|row| {
            let trimmed = row.trim();
            if trimmed.is_empty() {
                return None;
            }
            let cells: Vec<String> = trimmed.split('&').map(clean_inline).collect();
            if cells.iter().all(String::is_empty) {
                None
            } else {
                Some(cells)
            }
        })
        .collect()
}

fn bump_section(sec: &mut [u32; 4], cmd: &str) -> String {
    match cmd {
        "part" | "chapter" => {
            sec[0] += 1;
            sec[1] = 0;
            sec[2] = 0;
            sec[3] = 0;
            format!("{}", sec[0])
        }
        "section" => {
            sec[1] += 1;
            sec[2] = 0;
            sec[3] = 0;
            if sec[0] > 0 {
                format!("{}.{}", sec[0], sec[1])
            } else {
                format!("{}", sec[1])
            }
        }
        "subsection" => {
            sec[2] += 1;
            sec[3] = 0;
            format!("{}.{}", sec[1], sec[2])
        }
        _ => {
            sec[3] += 1;
            format!("{}.{}.{}", sec[1], sec[2], sec[3])
        }
    }
}

fn is_starred(source: &str, tokens: &[Token<'_>], i: usize) -> bool {
    tokens.get(i).is_some_and(|t| {
        t.kind == TokenKind::Text && source[t.start..t.end].trim_start().starts_with('*')
    })
}

fn read_braced<'a>(
    source: &'a str,
    tokens: &[Token<'_>],
    mut i: usize,
) -> Option<(&'a str, usize)> {
    while i < tokens.len()
        && tokens[i].kind == TokenKind::Text
        && source[tokens[i].start..tokens[i].end].trim().is_empty()
    {
        i += 1;
    }
    if i >= tokens.len() || tokens[i].kind != TokenKind::BraceOpen {
        return None;
    }
    let start = tokens[i].end;
    let mut depth = 1usize;
    i += 1;
    while i < tokens.len() {
        match tokens[i].kind {
            TokenKind::BraceOpen => depth += 1,
            TokenKind::BraceClose => {
                depth -= 1;
                if depth == 0 {
                    return Some((&source[start..tokens[i].start], i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn read_braced_skip_opt<'a>(
    source: &'a str,
    tokens: &[Token<'_>],
    mut i: usize,
    limit: usize,
) -> Option<(&'a str, usize)> {
    let mut bracket = 0usize;
    while i < limit {
        match tokens[i].kind {
            TokenKind::BraceOpen if bracket == 0 => return read_braced(source, tokens, i),
            TokenKind::Text => {
                for ch in source[tokens[i].start..tokens[i].end].chars() {
                    if bracket > 0 {
                        if ch == '[' {
                            bracket += 1;
                        } else if ch == ']' {
                            bracket -= 1;
                        }
                    } else if ch == '[' {
                        bracket = 1;
                    } else if !ch.is_whitespace() && ch != '*' {
                        return None;
                    }
                }
                i += 1;
            }
            _ if bracket > 0 => i += 1,
            _ => return None,
        }
    }
    None
}

fn find_end(tokens: &[Token<'_>], from: usize, limit: usize, env: &str) -> Option<usize> {
    let mut depth = 1usize;
    for (off, tok) in tokens[from..limit].iter().enumerate() {
        match tok.kind {
            TokenKind::Begin(n) if n == env => depth += 1,
            TokenKind::End(n) if n == env => {
                depth -= 1;
                if depth == 0 {
                    return Some(from + off);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_math_close(
    source: &str,
    tokens: &[Token<'_>],
    from: usize,
    limit: usize,
    delim: &str,
) -> Option<usize> {
    for (off, tok) in tokens[from..limit].iter().enumerate() {
        if tok.kind == TokenKind::MathShift && &source[tok.start..tok.end] == delim {
            return Some(from + off);
        }
    }
    None
}

fn find_cmd(tokens: &[Token<'_>], from: usize, limit: usize, name: &str) -> Option<usize> {
    for (off, tok) in tokens[from..limit].iter().enumerate() {
        if tok.kind == TokenKind::Command(name) {
            return Some(from + off);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_article_to_valid_pdf_in_milliseconds() {
        let tex = concat!(
            "\\documentclass{article}\n",
            "\\title{Informe en español e galego}\n",
            "\\author{Pablo Seijo}\n",
            "\\begin{document}\n",
            "\\maketitle\n",
            "\\section{Introducción}\\label{sec:intro}\n",
            "Texto con \\textbf{negrita}, \\emph{cursiva}, \\texttt{código} y ecuación $E = mc^2 + x_i$. Ver Sección~\\ref{sec:intro}.\n",
            "\\begin{equation}\\label{eq:one}\n",
            "f(x) = \\frac{\\alpha + 1}{\\beta^2}\n",
            "\\end{equation}\n",
            "Como en~\\eqref{eq:one}:\n",
            "\\begin{itemize}\n",
            "  \\item Primer punto\n",
            "  \\begin{enumerate}\n",
            "    \\item Subpunto anidado\n",
            "  \\end{enumerate}\n",
            "\\end{itemize}\n",
            "\\begin{tabular}{ll}\n",
            "\\toprule\n",
            "A & B \\\\\n",
            "\\midrule\n",
            "1 & 2 \\\\\n",
            "\\bottomrule\n",
            "\\end{tabular}\n",
            "\\end{document}\n",
        );
        let out = compile_to_pdf(tex, None);
        assert!(out.pdf.starts_with(b"%PDF-1.7"));
        assert!(out.pdf.ends_with(b"%%EOF\n") || out.pdf.ends_with(b"%%EOF"));
        assert_eq!(out.pages, 1);
        assert!(
            out.elapsed_us < 100_000,
            "expected <100ms, took {}us",
            out.elapsed_us
        );
    }

    #[test]
    fn resolves_bibtex_citations_and_beamer_frames() {
        let dir = std::env::temp_dir().join(format!("fasttex-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        fs::write(
            dir.join("refs.bib"),
            "@article{knuth1984, author={Donald Knuth}, title={The TeXbook}, year={1984}}\n",
        )
        .unwrap();
        let tex = concat!(
            "\\documentclass{beamer}\n",
            "\\begin{document}\n",
            "\\begin{frame}{Intro}\n",
            "See \\cite{knuth1984}.\n",
            "\\end{frame}\n",
            "\\begin{frame}{Second}\n",
            "Next slide.\n",
            "\\end{frame}\n",
            "\\bibliography{refs}\n",
            "\\end{document}\n",
        );
        let out = compile_to_pdf(tex, Some(&dir));
        let _ = fs::remove_dir_all(&dir);
        assert!(out.pdf.starts_with(b"%PDF-1.7"));
        assert!(out.pages >= 2, "expected >=2 slides, got {}", out.pages);
        assert!(out.pdf.windows(7).any(|w| w == b"TeXbook"));
    }

    #[test]
    fn parses_jpeg_sof0_dimensions() {
        // Minimal SOI + SOF0 header (width=320, height=200, 3 components) + EOI
        let jpeg = [
            0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0xC8, 0x01, 0x40, 0x03, 0x01, 0x11,
            0x00, 0x02, 0x11, 0x01, 0x03, 0x11, 0x01, 0xFF, 0xD9,
        ];
        assert_eq!(parse_jpeg_dimensions(&jpeg), Some((320, 200, false)));
    }
}
