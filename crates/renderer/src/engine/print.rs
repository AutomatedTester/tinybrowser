use std::collections::{BTreeSet, HashMap};

use blitz_dom::{BaseDocument, NodeId};
use kurbo::{Rect, Vec2};
use parley::PositionedLayoutItem;
use style::media_queries::MediaType;

use super::{Engine, FrameId};
use crate::{PrintRequest, TabError};

// https://drafts.csswg.org/css-page-3/#page-model — each page box is rasterized at this many device pixels per CSS pixel; WPT decodes the PDF with pdf.js inside the browser, so the raster stays at 96dpi.
const PRINT_PIXEL_RATIO: f64 = 1.0;
// https://drafts.csswg.org/css-break-3/#breaking-rules — guards against a pagination that never advances.
const MAX_PAGES: usize = 2000;
// https://drafts.csswg.org/css-page-3/#page-model — the smallest page area that still lays out.
const MIN_PAGE_AREA: f64 = 1.0;
const EPSILON: f64 = 0.01;

// https://drafts.csswg.org/css-color-adjust-1/#print-color-adjust — "economy" lets the UA omit backgrounds; user agent !important wins over every author declaration.
const NO_BACKGROUND_CSS: &str = "*, *::before, *::after, ::marker { background: none !important; box-shadow: none !important; }";

const FORCED_BREAK_VALUES: [&str; 6] = ["always", "page", "left", "right", "recto", "verso"];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextLine {
    pub(crate) x: f64,
    pub(crate) top: f64,
    pub(crate) bottom: f64,
    pub(crate) baseline: f64,
    pub(crate) font_size: f64,
    pub(crate) width: f64,
    pub(crate) text: String,
}

impl TextLine {
    fn translated(&self, dx: f64, dy: f64) -> Self {
        Self {
            x: self.x + dx,
            top: self.top + dy,
            bottom: self.bottom + dy,
            baseline: self.baseline + dy,
            ..self.clone()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slice {
    pub(crate) top: f64,
    pub(crate) bottom: f64,
}

struct PrintLayout {
    zoom: f64,
    area_width: f64,
    document_height: f64,
}

struct SavedState {
    viewport: blitz_traits::shell::Viewport,
    media_type: MediaType,
    scroll: blitz_dom::Point<f64>,
    sheet: Option<blitz_dom::UserAgentStylesheet>,
}

// https://w3c.github.io/webdriver-bidi/#command-browsingContext-print — the layout viewport is the page area divided by the zoom, rasterized at the page's pixel ratio.
fn print_viewport(width: f64, height: f64, scale: f64) -> blitz_traits::shell::Viewport {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the physical sides are positive and capped by MAX_VIEWPORT_SIDE squared"
    )]
    let physical = |side: f64| (side * scale).ceil().max(1.0) as u32;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "style works in f32 CSS pixels"
    )]
    blitz_traits::shell::Viewport::new(
        physical(width),
        physical(height),
        scale as f32,
        blitz_traits::shell::ColorScheme::Light,
    )
    .with_layout_size(width as f32, height as f32)
}

fn document_width(base: &BaseDocument) -> f64 {
    let root = base.root_element();
    f64::from(root.final_layout().size.width.max(root.scroll_width()))
}

// https://drafts.csswg.org/css-break-3/#break-margins — margins at the end of the document are truncated, so the printed height ends at the last box below the root.
fn document_height(base: &BaseDocument) -> f64 {
    let root = base.root_element().id;
    let mut bottom = 0.0_f64;
    base.visit(|id, node| {
        if id == root || !node.is_element() {
            return;
        }
        let size = node.final_layout().size;
        if size.height <= 0.0 && size.width <= 0.0 {
            return;
        }
        let origin = node.absolute_position(0.0, 0.0);
        bottom = bottom.max(f64::from(origin.y + size.height));
    });
    bottom
}

impl Engine {
    // https://w3c.github.io/webdriver-bidi/#command-browsingContext-print
    pub fn print_frame(
        &mut self,
        frame: FrameId,
        request: &PrintRequest,
    ) -> Result<Vec<u8>, TabError> {
        // https://w3c.github.io/webdriver-bidi/#command-browsingContext-print — "Immediately after the next invocation of the run the animation frame callbacks algorithm".
        self.update_rendering();
        let nested_text = self.nested_text(frame);
        let document = self
            .frames
            .get(&frame)
            .ok_or(TabError::UnknownFrame { frame: frame.get() })?;
        let pixel_ratio = page_pixel_ratio(request);
        let snapped = snap_page_area(request, pixel_ratio);
        let request = &snapped;
        let world = document.world();
        let world = world.borrow();
        let Some(mut parsed) = world.main_document_mut() else {
            return Err(TabError::RendererUnavailable {
                message: "no document to print".into(),
            });
        };
        let animation_seconds = world.runtime.animation_seconds();
        let base = &mut parsed.document.base;
        let saved = enter_print_mode(base, request);
        let layout = lay_out_for_print(base, request, pixel_ratio, animation_seconds);
        let breaks = forced_breaks(base);
        let mut lines = Vec::new();
        collect_text(base, frame, &nested_text, &mut lines);
        let area_height =
            (request.page_height - request.margin_top - request.margin_bottom).max(MIN_PAGE_AREA);
        let mut slices = paginate(
            layout.document_height,
            area_height / layout.zoom,
            &breaks,
            &lines,
        );
        drop(parsed);
        drop(world);
        let sub_documents = self.sub_document_scenes(frame, pixel_ratio * layout.zoom);
        let provider = sub_documents.provider(frame);
        let world = self
            .frames
            .get(&frame)
            .ok_or(TabError::UnknownFrame { frame: frame.get() })?
            .world();
        let world = world.borrow();
        let Some(mut parsed) = world.main_document_mut() else {
            return Err(TabError::RendererUnavailable {
                message: "no document to print".into(),
            });
        };
        let base = &mut parsed.document.base;
        let mut images = HashMap::new();
        let mut result = Ok(());
        while slices.len() > 1 {
            let last = slices.len() - 1;
            if lines_in(&lines, slices[last]).next().is_some() {
                break;
            }
            match self.paint_slice(base, request, &layout, pixel_ratio, slices[last], &provider) {
                Ok(image) if is_uniform(&image) => {
                    slices.pop();
                }
                Ok(image) => {
                    images.insert(last, image);
                    break;
                }
                Err(error) => {
                    result = Err(error);
                    break;
                }
            }
        }
        let selected = result.and_then(|()| select_pages(&request.page_ranges, slices.len()));
        let pages = selected.and_then(|selected| {
            let mut pages = Vec::with_capacity(selected.len());
            for index in selected {
                let slice = slices[index];
                let image = match images.remove(&index) {
                    Some(image) => image,
                    None => {
                        self.paint_slice(base, request, &layout, pixel_ratio, slice, &provider)?
                    }
                };
                pages.push(crate::render::PdfPage {
                    width: request.page_width,
                    height: request.page_height,
                    image,
                    text: page_text(&lines, slice, request, layout.zoom),
                });
            }
            Ok(pages)
        });
        leave_print_mode(base, saved, animation_seconds);
        drop(parsed);
        drop(world);
        if let Some(document) = self.frames.get_mut(&frame) {
            document.bump_layout_epoch();
        }
        Ok(crate::render::write_pdf(&pages?))
    }

    fn paint_slice(
        &mut self,
        base: &mut BaseDocument,
        request: &PrintRequest,
        layout: &PrintLayout,
        pixel_ratio: f64,
        slice: Slice,
        provider: &dyn blitz_paint::ExternalSubDocumentProvider,
    ) -> Result<crate::RgbaImage, TabError> {
        let scale = pixel_ratio * layout.zoom;
        let area_width = layout.area_width * scale;
        let area_height = (slice.bottom - slice.top) * scale;
        base.set_viewport_scroll(blitz_dom::Point {
            x: 0.0,
            y: slice.top,
        });
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "page sides are positive and capped by page_pixel_ratio"
        )]
        let side = |value: f64| value.round().max(1.0) as u32;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the page area is positive and no larger than the page"
        )]
        let area_side = |value: f64| value.ceil().max(1.0) as u32;
        let (width, height) = (
            side(request.page_width * pixel_ratio),
            side(request.page_height * pixel_ratio),
        );
        let origin = Vec2::new(
            request.margin_left * pixel_ratio,
            request.margin_top * pixel_ratio,
        );
        let right = f64::from(width) - request.margin_right * pixel_ratio;
        let bottom = f64::from(height) - request.margin_bottom * pixel_ratio;
        self.scene
            .paint_page(
                base,
                crate::render::PagePaint {
                    width,
                    height,
                    origin,
                    page_area: Rect::new(
                        0.0,
                        0.0,
                        right - origin.x,
                        area_height.min(bottom - origin.y),
                    ),
                    area_width: area_side(area_width),
                    area_height: area_side(area_height),
                    scale,
                },
                Some(provider),
            )
            .map_err(|error| TabError::Render {
                message: error.to_string(),
            })
    }

    // https://html.spec.whatwg.org/multipage/iframe-embed-object.html#the-iframe-element — a nested document's text is printed where its container is, so it is gathered child first, like its paint.
    fn nested_text(&self, root: FrameId) -> HashMap<(FrameId, NodeId), Vec<TextLine>> {
        let tree = self.runtime.shared.lock();
        let mut order = Vec::new();
        collect_frames(&tree.tree, root, &mut order);
        drop(tree);
        let mut nested = HashMap::new();
        for (parent, child, container) in order.into_iter().rev() {
            let Some(document) = self.frames.get(&child) else {
                continue;
            };
            let world = document.world();
            let world = world.borrow();
            let Some(parsed) = world.main_document_mut() else {
                continue;
            };
            let base = &parsed.document.base;
            let mut lines = Vec::new();
            collect_text(base, child, &nested, &mut lines);
            let scroll = base.viewport_scroll();
            let (width, height) = base.viewport().logical_size();
            let visible: Vec<TextLine> = lines
                .into_iter()
                .map(|line| line.translated(-scroll.x, -scroll.y))
                .filter(|line| {
                    line.bottom > 0.0 && line.top < f64::from(height) && line.x < f64::from(width)
                })
                .collect();
            nested.insert((parent, container.node), visible);
        }
        nested
    }
}

fn collect_frames(
    tree: &crate::messaging::FrameTree,
    parent: FrameId,
    order: &mut Vec<(FrameId, FrameId, crate::dom::tree::NodeId)>,
) {
    for &child in tree.children(parent) {
        let Some(container) = tree.container(child) else {
            continue;
        };
        order.push((parent, child, container));
        collect_frames(tree, child, order);
    }
}

// https://drafts.csswg.org/css-page-3/#page-model — the page raster keeps whole device pixels per CSS pixel where it can, and shrinks to stay within the paint surface limit.
fn page_pixel_ratio(request: &PrintRequest) -> f64 {
    let limit = f64::from(crate::render::MAX_VIEWPORT_SIDE);
    PRINT_PIXEL_RATIO
        .min(limit / request.page_width.max(1.0))
        .min(limit / request.page_height.max(1.0))
}

// https://drafts.csswg.org/css-page-3/#page-model — the page area starts and ends on whole device pixels, as box edges inside it do, so a box at the page area edge paints the same as one moved there by a margin.
fn snap_page_area(request: &PrintRequest, pixel_ratio: f64) -> PrintRequest {
    let snap = |value: f64| (value * pixel_ratio).round() / pixel_ratio;
    let (width, height) = (snap(request.page_width), snap(request.page_height));
    let (left, top) = (snap(request.margin_left), snap(request.margin_top));
    let right = snap(request.page_width - request.margin_right);
    let bottom = snap(request.page_height - request.margin_bottom);
    PrintRequest {
        margin_left: left,
        margin_top: top,
        margin_right: width - right,
        margin_bottom: height - bottom,
        ..request.clone()
    }
}

fn enter_print_mode(base: &mut BaseDocument, request: &PrintRequest) -> SavedState {
    let saved = SavedState {
        viewport: base.get_viewport(),
        media_type: base.media_type().clone(),
        scroll: base.viewport_scroll(),
        sheet: (!request.background)
            .then(|| blitz_dom::UserAgentStylesheet::parse(NO_BACKGROUND_CSS)),
    };
    if let Some(sheet) = &saved.sheet {
        base.add_user_agent_stylesheet(sheet.clone());
    }
    // https://w3c.github.io/webdriver-bidi/#command-browsingContext-print — "with the CSS media type set to print".
    base.set_media_type(MediaType::print());
    base.set_viewport_scroll(blitz_dom::Point { x: 0.0, y: 0.0 });
    saved
}

fn leave_print_mode(base: &mut BaseDocument, saved: SavedState, animation_seconds: f64) {
    if let Some(sheet) = &saved.sheet {
        base.remove_user_agent_stylesheet(sheet);
    }
    base.set_media_type(saved.media_type);
    base.set_viewport(saved.viewport);
    base.set_viewport_scroll(saved.scroll);
    crate::render::resolve_until_settled(base, animation_seconds);
}

// https://w3c.github.io/webdriver-bidi/#command-browsingContext-print — "Zoom the size of the content by a factor scale", and with shrinkToFit "Resize the content to match the page width".
fn lay_out_for_print(
    base: &mut BaseDocument,
    request: &PrintRequest,
    pixel_ratio: f64,
    animation_seconds: f64,
) -> PrintLayout {
    let page_area_width =
        (request.page_width - request.margin_left - request.margin_right).max(MIN_PAGE_AREA);
    let page_area_height =
        (request.page_height - request.margin_top - request.margin_bottom).max(MIN_PAGE_AREA);
    let mut zoom = request.scale;
    let mut area_width = page_area_width / zoom;
    base.set_viewport(print_viewport(
        area_width,
        page_area_height / zoom,
        pixel_ratio * zoom,
    ));
    crate::render::resolve_until_settled(base, animation_seconds);
    if request.shrink_to_fit {
        let content_width = document_width(base);
        if content_width > area_width + EPSILON {
            zoom *= area_width / content_width;
            area_width = content_width;
            base.set_viewport(print_viewport(
                area_width,
                page_area_height / zoom,
                pixel_ratio * zoom,
            ));
            crate::render::resolve_until_settled(base, animation_seconds);
        }
    }
    PrintLayout {
        zoom,
        area_width,
        document_height: document_height(base),
    }
}

fn is_uniform(image: &crate::RgbaImage) -> bool {
    let (pixels, _) = image.data.as_chunks::<4>();
    pixels
        .first()
        .is_none_or(|first| pixels.iter().all(|pixel| pixel == first))
}

fn lines_in(lines: &[TextLine], slice: Slice) -> impl Iterator<Item = &TextLine> {
    lines
        .iter()
        .filter(move |line| line.top >= slice.top - EPSILON && line.top < slice.bottom - EPSILON)
}

fn page_text(
    lines: &[TextLine],
    slice: Slice,
    request: &PrintRequest,
    zoom: f64,
) -> Vec<crate::render::PdfText> {
    lines_in(lines, slice)
        .map(|line| crate::render::PdfText {
            x: request.margin_left + line.x * zoom,
            baseline: request.margin_top + (line.baseline - slice.top) * zoom,
            font_size: line.font_size * zoom,
            width: line.width * zoom,
            text: line.text.clone(),
        })
        .collect()
}

// https://drafts.csswg.org/css-break-3/#breaking-rules — forced breaks end a page early; otherwise a page ends at the page area height, moved up so no line box is cut (Rule B break points between line boxes).
pub(crate) fn paginate(
    document_height: f64,
    page_height: f64,
    breaks: &[f64],
    lines: &[TextLine],
) -> Vec<Slice> {
    let page_height = page_height.max(MIN_PAGE_AREA);
    let mut slices = Vec::new();
    let mut top = 0.0;
    while top < document_height - EPSILON && slices.len() < MAX_PAGES {
        let mut bottom = top + page_height;
        let forced = breaks
            .iter()
            .copied()
            .filter(|&position| position > top + EPSILON && position < bottom - EPSILON)
            .reduce(f64::min);
        if let Some(position) = forced {
            bottom = position;
        } else if bottom < document_height {
            loop {
                let cut = lines
                    .iter()
                    .filter(|line| {
                        line.top > top + EPSILON
                            && line.top < bottom - EPSILON
                            && line.bottom > bottom + EPSILON
                    })
                    .map(|line| line.top)
                    .reduce(f64::min);
                match cut {
                    Some(position) => bottom = position,
                    None => break,
                }
            }
        }
        slices.push(Slice { top, bottom });
        top = bottom;
    }
    if slices.is_empty() {
        slices.push(Slice {
            top: 0.0,
            bottom: page_height,
        });
    }
    slices
}

// https://w3c.github.io/webdriver/#dfn-parse-a-page-range — returns zero-based page indexes in page order.
pub(crate) fn select_pages(
    ranges: &[crate::PageRange],
    total: usize,
) -> Result<Vec<usize>, TabError> {
    if ranges.is_empty() {
        return Ok((0..total).collect());
    }
    let total_pages = u32::try_from(total).unwrap_or(u32::MAX);
    let mut pages = BTreeSet::new();
    for range in ranges {
        let last = range.last.unwrap_or(total_pages);
        if range.first > last {
            return Err(TabError::InvalidPageRange {
                first: range.first,
                last,
            });
        }
        for page in range.first.max(1)..=last.min(total_pages) {
            pages.insert(page);
        }
    }
    Ok(pages
        .into_iter()
        .filter_map(|page| usize::try_from(page - 1).ok())
        .collect())
}

// https://drafts.csswg.org/css-break-3/#break-between — Stylo's servo engine does not parse break-before/break-after or the legacy page-break-* aliases, so forced breaks are read from the document's style sheets and style attributes.
fn forced_breaks(base: &BaseDocument) -> Vec<f64> {
    let mut sheets = Vec::new();
    let mut inline = Vec::new();
    base.visit(|id, node| {
        let Some(element) = node.element_data() else {
            return;
        };
        if element.name.local == markup5ever::local_name!("style") {
            sheets.push(node.text_content());
        }
        if let Some(style) = element.attr(markup5ever::local_name!("style")) {
            let (before, after) = break_declarations(style);
            if before || after {
                inline.push((id, before, after));
            }
        }
    });
    let mut targets = inline;
    for sheet in &sheets {
        for (selector, before, after) in break_rules(sheet) {
            if let Ok(nodes) = base.query_selector_all(&selector) {
                targets.extend(nodes.into_iter().map(|id| (id, before, after)));
            }
        }
    }
    let mut positions = Vec::new();
    for (id, before, after) in targets {
        let Some(node) = base.get_node(id) else {
            continue;
        };
        if node.final_layout().size.height <= 0.0 && node.final_layout().size.width <= 0.0 {
            continue;
        }
        let origin = node.absolute_position(0.0, 0.0);
        let top = f64::from(origin.y);
        if before {
            positions.push(top);
        }
        if after {
            positions.push(top + f64::from(node.final_layout().size.height));
        }
    }
    positions.sort_by(f64::total_cmp);
    positions.dedup_by(|a, b| (*a - *b).abs() < EPSILON);
    positions
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start + 2..]
            .find("*/")
            .map_or("", |end| &rest[start + 2 + end + 2..]);
    }
    out.push_str(rest);
    out
}

fn matching_brace(text: &str) -> usize {
    let mut depth = 0usize;
    for (index, ch) in text.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return index;
                }
            }
            _ => {}
        }
    }
    text.len()
}

// https://drafts.csswg.org/mediaqueries-4/#media-types — only rules that apply to print media count.
fn media_matches_print(prelude: &str) -> bool {
    let query = prelude.to_ascii_lowercase();
    query.split(',').any(|part| {
        let part = part.trim();
        let negated = part.starts_with("not ");
        let print = part.contains("print") || part.contains("all");
        let screen = part.contains("screen");
        if negated { !print } else { print || !screen }
    })
}

pub(crate) fn break_rules(css: &str) -> Vec<(String, bool, bool)> {
    let css = strip_comments(css);
    let mut rules = Vec::new();
    collect_break_rules(&css, &mut rules);
    rules
}

fn collect_break_rules(css: &str, rules: &mut Vec<(String, bool, bool)>) {
    let mut rest = css;
    while let Some(open) = rest.find('{') {
        let prelude = rest[..open].trim();
        let prelude = prelude.rsplit(';').next().unwrap_or(prelude).trim();
        let block_end = open + matching_brace(&rest[open..]);
        let block = rest.get(open + 1..block_end).unwrap_or("");
        if let Some(at_rule) = prelude.strip_prefix('@') {
            if let Some(query) = at_rule.strip_prefix("media")
                && media_matches_print(query)
            {
                collect_break_rules(block, rules);
            }
        } else if !prelude.is_empty() {
            let (before, after) = break_declarations(block);
            if before || after {
                rules.push((prelude.to_owned(), before, after));
            }
        }
        rest = rest.get(block_end + 1..).unwrap_or("");
    }
}

// https://drafts.csswg.org/css-break-3/#page-break-properties — page-break-before/after "always", "left" and "right" alias the forced break values of break-before/after.
pub(crate) fn break_declarations(block: &str) -> (bool, bool) {
    let mut before = false;
    let mut after = false;
    for declaration in block.split(';') {
        let Some((name, value)) = declaration.split_once(':') else {
            continue;
        };
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim().to_ascii_lowercase();
        let value = value.trim_end_matches("!important").trim();
        if !FORCED_BREAK_VALUES.contains(&value) {
            continue;
        }
        match name.as_str() {
            "break-before" | "page-break-before" => before = true,
            "break-after" | "page-break-after" => after = true,
            _ => {}
        }
    }
    (before, after)
}

// https://drafts.csswg.org/css-inline-3/#line-box — one text item per line box, positioned at its first glyph run and baseline.
fn collect_text(
    base: &BaseDocument,
    frame: FrameId,
    nested: &HashMap<(FrameId, NodeId), Vec<TextLine>>,
    out: &mut Vec<TextLine>,
) {
    base.visit(|id, node| {
        let Some(element) = node.element_data() else {
            return;
        };
        let hidden = node.primary_styles().is_some_and(|style| {
            style.get_inherited_box().visibility != style::values::computed::Visibility::Visible
        });
        let layout = node.final_layout();
        let origin = node.absolute_position(0.0, 0.0);
        let content_x = f64::from(origin.x) + f64::from(layout.padding.left + layout.border.left);
        let content_y = f64::from(origin.y) + f64::from(layout.padding.top + layout.border.top);
        if let Some(lines) = nested.get(&(frame, id)) {
            out.extend(
                lines
                    .iter()
                    .map(|line| line.translated(content_x, content_y)),
            );
        }
        if hidden || !node.flags.is_inline_root() {
            return;
        }
        let Some(text_layout) = element.inline_layout_data.as_ref() else {
            return;
        };
        let scale = f64::from(text_layout.layout.scale()).max(f64::MIN_POSITIVE);
        let x = content_x + f64::from(text_layout.content_box_subpixel_offset.x);
        let y = content_y
            + f64::from(text_layout.content_box_subpixel_offset.y)
            + f64::from(text_layout.block_offset);
        for line in text_layout.layout.lines() {
            let metrics = line.metrics();
            let mut text = String::new();
            let mut start = None;
            let mut font_size = 0.0_f32;
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                    continue;
                };
                let run = glyph_run.run();
                if let Some(slice) = text_layout.text.get(run.text_range()) {
                    text.push_str(slice);
                }
                start.get_or_insert(glyph_run.offset());
                font_size = font_size.max(run.font_size());
            }
            let trimmed = text.trim();
            if trimmed.is_empty() {
                continue;
            }
            let start = f64::from(start.unwrap_or(metrics.offset));
            out.push(TextLine {
                x: x + start / scale,
                top: y + f64::from(metrics.block_min_coord) / scale,
                bottom: y + f64::from(metrics.block_max_coord) / scale,
                baseline: y + f64::from(metrics.baseline) / scale,
                font_size: f64::from(font_size) / scale,
                width: f64::from(metrics.advance - metrics.hanging_advance) / scale,
                text: trimmed.to_owned(),
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{Slice, TextLine, break_declarations, break_rules, paginate, select_pages};
    use crate::{PageRange, TabError};

    fn line(top: f64, bottom: f64) -> TextLine {
        TextLine {
            x: 0.0,
            top,
            bottom,
            baseline: bottom,
            font_size: 16.0,
            width: 10.0,
            text: "x".to_owned(),
        }
    }

    // https://drafts.csswg.org/css-break-3/#breaking-rules
    #[test]
    fn paginates_at_forced_breaks_and_between_lines() {
        assert_eq!(
            paginate(250.0, 100.0, &[], &[]),
            vec![
                Slice {
                    top: 0.0,
                    bottom: 100.0
                },
                Slice {
                    top: 100.0,
                    bottom: 200.0
                },
                Slice {
                    top: 200.0,
                    bottom: 300.0
                }
            ]
        );
        assert_eq!(
            paginate(150.0, 100.0, &[30.0], &[])[0],
            Slice {
                top: 0.0,
                bottom: 30.0
            }
        );
        assert_eq!(
            paginate(150.0, 100.0, &[], &[line(90.0, 110.0)])[0],
            Slice {
                top: 0.0,
                bottom: 90.0
            }
        );
        assert_eq!(paginate(0.0, 100.0, &[], &[]).len(), 1);
    }

    // https://w3c.github.io/webdriver/#dfn-parse-a-page-range
    #[test]
    fn selects_page_ranges() {
        let range = |first, last| PageRange { first, last };
        assert_eq!(select_pages(&[], 3).expect("all"), vec![0, 1, 2]);
        assert_eq!(
            select_pages(&[range(2, Some(4)), range(3, Some(5))], 10).expect("union"),
            vec![1, 2, 3, 4]
        );
        assert_eq!(
            select_pages(&[range(9, None)], 10).expect("open"),
            vec![8, 9]
        );
        assert_eq!(
            select_pages(&[range(0, Some(0))], 2).expect("zero"),
            Vec::<usize>::new()
        );
        assert_eq!(
            select_pages(&[range(9, None)], 3),
            Err(TabError::InvalidPageRange { first: 9, last: 3 })
        );
    }

    // https://drafts.csswg.org/css-break-3/#page-break-properties
    #[test]
    fn reads_forced_breaks_from_css() {
        assert_eq!(
            break_declarations("page-break-after: always"),
            (false, true)
        );
        assert_eq!(
            break_declarations("break-before: PAGE !important"),
            (true, false)
        );
        assert_eq!(break_declarations("break-after: avoid"), (false, false));
        assert_eq!(
            break_rules(
                "/* x */ div {page-break-after: always} @media screen { p { break-before: page } } @media print { h1 { break-before: page } }"
            ),
            vec![
                ("div".to_owned(), false, true),
                ("h1".to_owned(), true, false)
            ]
        );
    }
}
