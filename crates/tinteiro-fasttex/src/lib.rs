//! Fast in-memory Rust LaTeX-to-PDF compiler (`tinteiro-fasttex`).
//! Compiles common LaTeX documents directly to vector PDF 1.7 in a few milliseconds without
//! spawning external TeX processes, supporting headings, formatting, lists, tables, math blocks,
//! `\label`/`\ref`, `\maketitle`, and `\input`/`\include`.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str};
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

#[derive(Debug, Clone)]
struct Span {
    text: String,
    font: FontKey,
}

#[derive(Debug, Clone)]
enum Block {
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
        marker: String,
        spans: Vec<Span>,
    },
    Math(String),
    Table(Vec<Vec<String>>),
    FigureCaption(String),
}

/// Compiles a LaTeX source string (with optional project `root` for `\input`/`\include`)
/// directly into a vector PDF in memory.
pub fn compile_to_pdf(source: &str, root: Option<&Path>) -> FastTexOutput {
    let started = Instant::now();
    let mut warnings = Vec::new();
    let expanded = expand_includes(source, root, 0, &mut warnings);
    let blocks = parse_blocks(&expanded);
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

fn parse_blocks(source: &str) -> Vec<Block> {
    let tokens = scan(source);
    let mut title = String::new();
    let mut author = String::new();
    let mut date = String::new();

    // Pass 1: extract metadata & labels.
    let mut labels: HashMap<String, String> = HashMap::new();
    let mut sec = [0u32; 4];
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
    let mut list_stack: Vec<(bool, u32)> = Vec::new(); // (ordered, counter)
    let mut pending_item: Option<String> = None;

    let flush_para =
        |blocks: &mut Vec<Block>, para: &mut Vec<Span>, pending_item: &mut Option<String>| {
            let trimmed = trim_spans(std::mem::take(para));
            if let Some(marker) = pending_item.take() {
                if !trimmed.is_empty() {
                    blocks.push(Block::ListItem {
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
                    blocks.push(Block::Paragraph(vec![Span {
                        text: raw.to_owned(),
                        font: FontKey::Mono,
                    }]));
                }
                i += 1;
            }
            TokenKind::Begin(env) => {
                if matches!(env, "itemize" | "enumerate") {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    list_stack.push((env == "enumerate", 0));
                    i += 1;
                } else if matches!(env, "equation" | "equation*" | "align" | "align*") {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    if let Some(end_env) = find_end(&tokens, i + 1, end_idx, env) {
                        let math = format_math(&source[tokens[i].end..tokens[end_env].start]);
                        if !math.is_empty() {
                            blocks.push(Block::Math(math));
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
                } else if env == "abstract" {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                }
                i += 1;
            }
            TokenKind::MathShift => {
                let delim = &source[tokens[i].start..tokens[i].end];
                if let Some(close) = find_math_close(source, &tokens, i + 1, end_idx, delim) {
                    let raw = &source[tokens[i].end..tokens[close].start];
                    let rendered = format_math(raw);
                    if delim == "$$" {
                        flush_para(&mut blocks, &mut para, &mut pending_item);
                        if !rendered.is_empty() {
                            blocks.push(Block::Math(rendered));
                        }
                    } else if !rendered.is_empty() {
                        push_span(&mut para, rendered, FontKey::Italic);
                    }
                    i = close + 1;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("[") => {
                if let Some(close) = find_cmd(&tokens, i + 1, end_idx, "]") {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    let rendered = format_math(&source[tokens[i].end..tokens[close].start]);
                    if !rendered.is_empty() {
                        blocks.push(Block::Math(rendered));
                    }
                    i = close + 1;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("maketitle") => {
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
            TokenKind::Command(cmd @ ("textbf" | "emph" | "textit" | "texttt")) => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    let font = match cmd {
                        "textbf" => FontKey::Bold,
                        "texttt" => FontKey::Mono,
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
                let marker = if let Some((ordered, count)) = list_stack.last_mut() {
                    if *ordered {
                        *count += 1;
                        format!("{count}.")
                    } else {
                        "-".to_owned()
                    }
                } else {
                    "-".to_owned()
                };
                pending_item = Some(marker);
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
            TokenKind::Command("cite") => {
                if let Some((arg, next)) = read_braced(source, &tokens, i + 1) {
                    push_span(&mut para, format!("[{}]", arg.trim()), FontKey::Regular);
                    i = next;
                    continue;
                }
                i += 1;
            }
            TokenKind::Command("includegraphics") => {
                if let Some((arg, next)) = read_braced_skip_opt(source, &tokens, i + 1, end_idx) {
                    flush_para(&mut blocks, &mut para, &mut pending_item);
                    blocks.push(Block::FigureCaption(format!("[Figure: {}]", arg.trim())));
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
            TokenKind::Command("label" | "bibliography" | "bibliographystyle" | "centering") => {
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
    blocks
}

fn render_pdf(blocks: &[Block]) -> (Vec<u8>, u32) {
    let mut pages_content: Vec<Content> = Vec::new();
    let mut content = Content::new();
    let mut y = PAGE_H - MARGIN_TOP;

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
                let text = spans_to_plain(spans);
                let primary_font = spans.first().map_or(FontKey::Regular, |s| s.font);
                for line in wrap_text(&text, 10.5, BODY_W) {
                    ensure_space(14.5, &mut pages_content, &mut content, &mut y);
                    draw_text(&mut content, primary_font, 10.5, MARGIN_X, y, &line);
                    y -= 14.5;
                }
                y -= 6.0;
            }
            Block::ListItem { marker, spans } => {
                let text = spans_to_plain(spans);
                let indent = 18.0;
                let lines = wrap_text(&text, 10.5, BODY_W - indent);
                for (idx, line) in lines.iter().enumerate() {
                    ensure_space(14.5, &mut pages_content, &mut content, &mut y);
                    if idx == 0 {
                        draw_text(&mut content, FontKey::Bold, 10.5, MARGIN_X + 4.0, y, marker);
                    }
                    draw_text(
                        &mut content,
                        FontKey::Regular,
                        10.5,
                        MARGIN_X + indent,
                        y,
                        line,
                    );
                    y -= 14.5;
                }
                y -= 3.0;
            }
            Block::Math(math) => {
                y -= 4.0;
                for line in wrap_text(math, 11.0, BODY_W - 32.0) {
                    ensure_space(16.0, &mut pages_content, &mut content, &mut y);
                    draw_text(
                        &mut content,
                        FontKey::Italic,
                        11.0,
                        MARGIN_X + 24.0,
                        y,
                        &line,
                    );
                    y -= 16.0;
                }
                y -= 6.0;
            }
            Block::Table(rows) => {
                let cols = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
                let col_w = BODY_W / cols as f32;
                y -= 4.0;
                for (row_idx, row) in rows.iter().enumerate() {
                    ensure_space(16.0, &mut pages_content, &mut content, &mut y);
                    let font = if row_idx == 0 {
                        FontKey::Bold
                    } else {
                        FontKey::Regular
                    };
                    for (col_idx, cell) in row.iter().enumerate() {
                        let x = MARGIN_X + col_idx as f32 * col_w;
                        draw_text(&mut content, font, 9.5, x, y, cell);
                    }
                    y -= 15.0;
                }
                y -= 6.0;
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
        resources.finish();
        page.finish();

        pdf.stream(content_id, &bytes);
    }

    (pdf.finish(), page_count)
}

fn draw_text(content: &mut Content, font: FontKey, size: f32, x: f32, y: f32, text: &str) {
    let encoded = to_winansi(text);
    content.begin_text();
    content.set_font(font.pdf_name(), size);
    content.next_line(x, y);
    content.show(Str(&encoded));
    content.end_text();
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
                    _ => b'?',
                }
            }
        })
        .collect()
}

fn wrap_text(text: &str, size: f32, max_w: f32) -> Vec<String> {
    let avg_char_w = size * 0.52;
    let max_chars = ((max_w / avg_char_w) as usize).max(16);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.chars().count() + 1 + word.chars().count() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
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
    {
        if !last.text.ends_with(' ')
            && !text.starts_with([' ', '.', ',', ';', ':', ')', ']', '!', '?'])
        {
            last.text.push(' ');
        }
        last.text.push_str(&text);
    } else {
        para.push(Span { text, font });
    }
}

fn trim_spans(spans: Vec<Span>) -> Vec<Span> {
    spans
        .into_iter()
        .filter(|s| !s.text.trim().is_empty())
        .collect()
}

fn spans_to_plain(spans: &[Span]) -> String {
    let mut out = String::new();
    for span in spans {
        let t = span.text.trim();
        if t.is_empty() {
            continue;
        }
        if !out.is_empty() && !t.starts_with(['.', ',', ';', ':', ')', ']', '!', '?']) {
            out.push(' ');
        }
        out.push_str(t);
    }
    out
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

fn format_math(raw: &str) -> String {
    collapse_ws(
        &raw.replace("\\times", " x ")
            .replace("\\cdot", " * ")
            .replace("\\leq", " <= ")
            .replace("\\geq", " >= ")
            .replace("\\neq", " != ")
            .replace("\\pm", " +/- ")
            .replace("\\to", " -> ")
            .replace("\\rightarrow", " -> "),
    )
    .trim()
    .to_owned()
}

fn parse_simple_table(body: &str) -> Vec<Vec<String>> {
    body.replace("\\hline", "")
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
            "Texto con \\textbf{negrita}, \\emph{cursiva} y ecuación $E = mc^2$. Ver Sección~\\ref{sec:intro}.\n",
            "\\begin{itemize}\n",
            "  \\item Primer punto\n",
            "  \\item Segundo punto\n",
            "\\end{itemize}\n",
            "\\begin{tabular}{ll}\n",
            "A & B \\\\\n",
            "1 & 2 \\\\\n",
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
}
