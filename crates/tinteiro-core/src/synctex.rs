//! SyncTeX coordinates in PDF points, with the origin at the top left.
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{self, Read};

use flate2::read::GzDecoder;
use serde::Serialize;
use ts_rs::TS;

use crate::paths::RelPath;

const SP_PER_BP: f64 = 65_781.76;
const MAX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct PdfRect {
    pub page: u32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SourcePos {
    pub file: RelPath,
    pub line: u32,
}

struct Node {
    tag: u32,
    line: u32,
    x: f64,
    y: f64,
}

impl Node {
    fn parse(source: &str, position: &str) -> Option<Self> {
        let mut source = source.trim_start().split(',');
        let mut position = position.split(',');
        Some(Self {
            tag: source.next()?.parse().ok()?,
            line: source.next()?.parse().ok()?,
            x: f64::from(position.next()?.parse::<i32>().ok()?),
            y: f64::from(position.next()?.parse::<i32>().ok()?),
        })
    }

    fn rect(&self, page: u32, width: f64, height: f64, depth: f64) -> PdfRect {
        PdfRect {
            page,
            x: self.x,
            y: self.y - height,
            width,
            height: height + depth,
        }
    }
}

struct Anchor {
    source: SourcePos,
    x: f64,
    area: PdfRect,
}

struct HorizontalBox {
    node: Node,
    area: PdfRect,
    has_anchors: bool,
}

pub struct SyncTex {
    pages: HashMap<u32, Vec<Anchor>>,
}

impl SyncTex {
    /// Reads the optional gzip wrapper and bounds how much auxiliary data can be loaded.
    pub fn read(
        input: impl Read,
        gzip: bool,
        resolve: impl FnMut(&str) -> Option<RelPath>,
    ) -> io::Result<Self> {
        Self::read_with_decoder(input, gzip, resolve, String::from_utf8_lossy)
    }

    pub fn read_with_decoder(
        input: impl Read,
        gzip: bool,
        resolve: impl FnMut(&str) -> Option<RelPath>,
        decode: fn(&[u8]) -> Cow<'_, str>,
    ) -> io::Result<Self> {
        let mut text = Vec::new();
        if gzip {
            GzDecoder::new(input)
                .take(MAX_BYTES + 1)
                .read_to_end(&mut text)?;
        } else {
            input.take(MAX_BYTES + 1).read_to_end(&mut text)?;
        }
        if text.len() as u64 > MAX_BYTES {
            return Err(io::Error::other("SyncTeX output exceeds the size limit"));
        }
        Self::parse(&decode(&text), resolve)
            .ok_or_else(|| io::Error::other("invalid SyncTeX output"))
    }

    fn parse(text: &str, mut resolve: impl FnMut(&str) -> Option<RelPath>) -> Option<Self> {
        let (header, content) = text.split_once("\nContent:")?;
        let (content, trailer) = content.split_once("\nPostamble:")?;
        let number = |section: &str, key: &str| {
            section
                .lines()
                .find_map(|line| line.strip_prefix(key)?.trim().parse::<i32>().ok())
        };
        let unit = f64::from(number(header, "Unit:").filter(|n| *n > 0)?) / SP_PER_BP;
        let magnification =
            f64::from(number(header, "Magnification:").filter(|n| *n > 0)?) / 1000.0;
        let post = trailer
            .split_once("Post scriptum:")
            .map_or("", |(_, section)| section);
        let post_value = |key: &str| {
            post.lines()
                .find_map(|line| line.strip_prefix(key))
                .map(str::trim)
        };
        let post_mag = post_value("Magnification:")
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(1.0);
        let offset = |key| {
            post_value(key)
                .and_then(post_offset)
                .unwrap_or_else(|| f64::from(number(header, key).unwrap_or(0)) * unit)
        };
        let (dx, dy) = (offset("X Offset:"), offset("Y Offset:"));
        let scale = unit * magnification * post_mag;
        let mut inputs = HashMap::new();
        let mut pages = HashMap::<u32, Vec<Anchor>>::new();
        let mut page = None;
        let mut boxes = Vec::<Option<HorizontalBox>>::new();

        for line in header.lines().chain(content.lines()) {
            if let Some((tag, name)) = line.strip_prefix("Input:").and_then(|s| s.split_once(':')) {
                if let Ok(tag) = tag.parse::<u32>()
                    && let Some(file) = resolve(name)
                {
                    inputs.insert(tag, file);
                }
                continue;
            }
            if let Some(number) = line.strip_prefix('{') {
                page = number.parse::<u32>().ok().filter(|n| *n > 0);
                boxes.clear();
                continue;
            }
            if line.starts_with('}') {
                page = None;
                continue;
            }
            let Some(page) = page else { continue };
            let anchors = pages.entry(page).or_default();
            let anchor = |node: &Node, area: PdfRect| {
                Some(Anchor {
                    source: SourcePos {
                        file: inputs.get(&node.tag)?.clone(),
                        line: node.line,
                    },
                    x: node.x * scale + dx,
                    area: PdfRect {
                        x: area.x * scale + dx,
                        y: area.y * scale + dy,
                        width: area.width * scale,
                        height: area.height * scale,
                        ..area
                    },
                })
                .filter(|anchor| anchor.source.line > 0)
            };
            if line.starts_with(')') {
                if let Some(Some(item)) = boxes.pop()
                    && !item.has_anchors
                    && let Some(fallback) = anchor(&item.node, item.area)
                {
                    anchors.push(fallback);
                }
                continue;
            }
            let Some(kind) = line.as_bytes().first() else {
                continue;
            };
            if !matches!(kind, b'(' | b'x' | b'g' | b'h' | b'v' | b'r') {
                continue;
            }
            let mut fields = line[1..].split(':');
            let node = fields
                .next()
                .zip(fields.next())
                .and_then(|(src, pos)| Node::parse(src, pos));
            let size = fields.next().and_then(dimensions);
            if *kind == b'(' {
                boxes.push(node.zip(size).map(|(node, (w, h, d))| HorizontalBox {
                    area: node.rect(page, w, h, d),
                    node,
                    has_anchors: false,
                }));
            } else if let Some(node) = node {
                let inside = boxes.iter_mut().rev().flatten().next();
                let area = inside
                    .as_ref()
                    .map(|item| item.area)
                    .or_else(|| size.map(|(w, h, d)| node.rect(page, w, h, d)));
                if let Some(area) = area
                    && let Some(anchor) = anchor(&node, area)
                {
                    if let Some(item) = inside {
                        item.has_anchors = true;
                    }
                    anchors.push(anchor);
                }
            }
        }
        Some(Self { pages })
    }

    pub fn forward(&self, file: &RelPath, line: u32) -> Vec<PdfRect> {
        let mut best = Vec::new();
        let mut distance = u32::MAX;
        for node in self
            .pages
            .values()
            .flatten()
            .filter(|node| &node.source.file == file)
        {
            let delta = node.source.line.abs_diff(line);
            if delta < distance {
                best.clear();
                distance = delta;
            }
            if delta == distance {
                best.push(node.area);
            }
        }
        best.sort_unstable_by(|a, b| {
            a.page
                .cmp(&b.page)
                .then_with(|| a.y.total_cmp(&b.y))
                .then_with(|| a.x.total_cmp(&b.x))
                .then_with(|| a.height.total_cmp(&b.height))
                .then_with(|| a.width.total_cmp(&b.width))
        });
        best.dedup();
        best
    }

    pub fn inverse(&self, page: u32, x: f64, y: f64) -> Option<SourcePos> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        self.pages
            .get(&page)?
            .iter()
            .map(|node| {
                let area = node.area;
                let dx = (area.x - x).max(x - area.x - area.width).max(0.0);
                let dy = (area.y - y).max(y - area.y - area.height).max(0.0);
                let distance = dx.hypot(dy);
                (node, distance, (node.x - x).abs())
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.2.total_cmp(&b.2)))
            .map(|(node, _, _)| node.source.clone())
    }
}

fn dimensions(text: &str) -> Option<(f64, f64, f64)> {
    let mut parts = text.split(',');
    let mut number = || parts.next()?.parse::<i32>().ok().map(f64::from);
    let (width, height, depth) = (number()?, number()?, number()?);
    (width > 0.0 && height + depth > 0.0).then_some((width, height, depth))
}

fn post_offset(value: &str) -> Option<f64> {
    let units = [
        ("in", 72.0),
        ("cm", 72.0 / 2.54),
        ("mm", 72.0 / 25.4),
        ("bp", 1.0),
        ("pt", 72.0 / 72.27),
        ("sp", 1.0 / SP_PER_BP),
    ];
    let (value, factor) = units
        .iter()
        .find_map(|(unit, factor)| value.strip_suffix(unit).map(|value| (value, *factor)))
        .unwrap_or((value, 1.0 / SP_PER_BP));
    value
        .trim()
        .parse::<f64>()
        .ok()
        .map(|value| value * factor)
        .filter(|value| value.is_finite())
}
