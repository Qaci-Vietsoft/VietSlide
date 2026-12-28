//! Editable ODP interchange for basic slides, from the public ODF 1.3 schema:
//! https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part3-schema/OpenDocument-v1.3-os-part3-schema.html
//! The shared ODF package reader enforces ZIP limits. This adapter never fetches external links.
//! Unsupported imports report warnings. [`export`] refuses what ODP can't keep before anything is
//! written; [`export_simplified`] writes it as pictures and reports what changed.
#![forbid(unsafe_code)]

mod export;
mod import;
pub use export::{Changes, Part, Picture, export, export_simplified};
pub use import::import_report;

use craft_odf::{Limits, Package, PackageWriter, mime};
use craft_xml::{Canonical, El, Node, Options};
use deckcraft_geom::BezPath;
use deckcraft_model::text::{Paragraph, Run};
use deckcraft_model::{
    ColorRef, Fill, Geom, Presentation, RunProps, Shape, ShapeId, ShapeKind, TextBody, Xfrm, defaults,
    resolve::{self, Ctx},
};
use std::{collections::HashMap, sync::Arc};

/// `meta:generator` of the files this crate writes.
const GENERATOR: &str = "VietSlide";

const NS: &[(&str, &str)] = &[
    ("office", "urn:oasis:names:tc:opendocument:xmlns:office:1.0"),
    ("draw", "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"),
    ("text", "urn:oasis:names:tc:opendocument:xmlns:text:1.0"),
    ("style", "urn:oasis:names:tc:opendocument:xmlns:style:1.0"),
    ("fo", "urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"),
    ("svg", "urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"),
    ("presentation", "urn:oasis:names:tc:opendocument:xmlns:presentation:1.0"),
    ("table", "urn:oasis:names:tc:opendocument:xmlns:table:1.0"),
    ("meta", "urn:oasis:names:tc:opendocument:xmlns:meta:1.0"),
    ("xlink", "http://www.w3.org/1999/xlink"),
];
#[derive(Debug, thiserror::Error)]
#[error("ODP: {0}")]
pub struct Error(String);
type Result<T> = std::result::Result<T, Error>;
fn err(e: impl std::fmt::Display) -> Error {
    Error(e.to_string())
}
fn parse(bytes: &[u8]) -> Result<El> {
    Options::canonical(&Canonical::new(NS)).strict().parse(bytes).map_err(err)
}
fn root(name: &str) -> El {
    let mut el = El::new(name).with_attr("office:version", "1.3");
    for (prefix, uri) in NS {
        el.set_attr(&format!("xmlns:{prefix}"), uri);
    }
    el
}
pub fn sniff(bytes: &[u8]) -> bool {
    Package::open(bytes, &Limits::DEFAULT).is_ok_and(|mut p| p.mimetype().as_deref() == Some(mime::PRESENTATION))
}
/// Whether VietSlide wrote this file. It reads back everything it writes, so such a file can be
/// saved in place; one from another program may hold content VietSlide doesn't read.
pub fn is_own(bytes: &[u8]) -> bool {
    let Ok(mut package) = Package::open(bytes, &Limits::DEFAULT) else { return false };
    if package.mimetype().as_deref() != Some(mime::PRESENTATION) {
        return false;
    }
    let Ok(Some(meta)) = package.read("meta.xml") else { return false };
    parse(&meta).is_ok_and(|meta| meta.descendants().any(|el| el.name == "meta:generator" && el.text().trim() == GENERATOR))
}
fn length(value: &str) -> Result<f64> {
    let value = value.trim();
    let (number, factor) = [("cm", 72.0 / 2.54), ("mm", 72.0 / 25.4), ("in", 72.0), ("pt", 1.0), ("pc", 12.0), ("px", 0.75)]
        .into_iter()
        .find_map(|(unit, factor)| value.strip_suffix(unit).map(|n| (n, factor)))
        .unwrap_or((value, 1.0));
    let n = number.parse::<f64>().map_err(err)? * factor;
    if !n.is_finite() || n.abs() > 100_000.0 {
        return Err(err("invalid or oversized geometry"));
    }
    Ok(n)
}
fn dimension(el: &El, key: &str, default: f64) -> Result<f64> {
    el.attr(key).map(length).transpose().map(|v| v.unwrap_or(default))
}
fn point(n: f64) -> String {
    format!("{n:.6}pt")
}
fn color(value: &str) -> Option<ColorRef> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(|n| ColorRef::rgb(deckcraft_model::Rgba::rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)))
}
fn hex(c: deckcraft_model::Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

/// A path in the `M x y L x y C … Z` syntax of [`deckcraft_model::CustomPath`], scaled.
fn path_text(path: &BezPath, scale: f64) -> String {
    use deckcraft_geom::PathEl::*;
    let n = |v: f64| format!("{}", (v * scale).round());
    let p = |p: deckcraft_geom::Point| format!("{} {}", n(p.x), n(p.y));
    let mut out: Vec<String> = Vec::new();
    let mut last = deckcraft_geom::Point::ZERO;
    for el in path.iter() {
        match el {
            MoveTo(a) => out.push(format!("M {}", p(a))),
            LineTo(a) => out.push(format!("L {}", p(a))),
            QuadTo(a, b) => {
                let (c1, c2) = (last + (a - last) * (2.0 / 3.0), b + (a - b) * (2.0 / 3.0));
                out.push(format!("C {} {} {}", p(c1), p(c2), p(b)));
            }
            CurveTo(a, b, c) => out.push(format!("C {} {} {}", p(a), p(b), p(c))),
            ClosePath => out.push("Z".into()),
        }
        if let Some(end) = el.end_point() {
            last = end;
        }
    }
    out.join(" ")
}

#[cfg(test)]
mod tests;
