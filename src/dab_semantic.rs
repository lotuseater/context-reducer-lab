use std::collections::BTreeMap;
use std::time::Instant;

use image::DynamicImage;
use image::GenericImageView;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn from_xywh(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            left: x,
            top: y,
            right: x.saturating_add(width.max(0)),
            bottom: y.saturating_add(height.max(0)),
        }
    }

    pub fn width(self) -> i32 {
        (self.right - self.left).max(0)
    }

    pub fn height(self) -> i32 {
        (self.bottom - self.top).max(0)
    }

    pub fn area(self) -> i32 {
        self.width().saturating_mul(self.height())
    }

    pub fn center(self) -> Point {
        Point {
            x: self.left + self.width() / 2,
            y: self.top + self.height() / 2,
        }
    }

    pub fn inset(self, amount: i32) -> Self {
        let max_inset = (self.width().min(self.height()) / 2).max(0);
        let amount = amount.clamp(0, max_inset);
        Self {
            left: self.left + amount,
            top: self.top + amount,
            right: self.right - amount,
            bottom: self.bottom - amount,
        }
    }

    pub fn shift(self, dx: i32, dy: i32) -> Self {
        Self {
            left: self.left + dx,
            top: self.top + dy,
            right: self.right + dx,
            bottom: self.bottom + dy,
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.left < other.right
            && self.right > other.left
            && self.top < other.bottom
            && self.bottom > other.top
    }

    pub fn intersection_area(self, other: Self) -> i32 {
        if !self.intersects(other) {
            return 0;
        }
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        let right = self.right.min(other.right);
        let bottom = self.bottom.min(other.bottom);
        (right - left).max(0).saturating_mul((bottom - top).max(0))
    }

    pub fn iou(self, other: Self) -> f64 {
        let intersection = self.intersection_area(other) as f64;
        if intersection <= 0.0 {
            return 0.0;
        }
        let union = (self.area() + other.area()) as f64 - intersection;
        if union <= 0.0 {
            0.0
        } else {
            intersection / union
        }
    }

    pub fn center_distance(self, other: Self) -> f64 {
        let a = self.center();
        let b = other.center();
        let dx = (a.x - b.x) as f64;
        let dy = (a.y - b.y) as f64;
        (dx * dx + dy * dy).sqrt()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextElement {
    pub text: String,
    pub rect: Rect,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SemanticControl {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub confidence: f64,
    pub source_layers: Vec<String>,
    pub outer_rect: Rect,
    pub inner_rect: Rect,
    pub label_rect: Option<Rect>,
    pub click_point: Point,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen_outer_rect: Option<Rect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen_click_point: Option<Point>,
    pub label_source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_dropdown_arrow: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SemanticMap {
    pub controls: Vec<SemanticControl>,
    pub text_elements: Vec<TextElement>,
    pub timing_ms: BTreeMap<String, f64>,
}

pub fn normalize_kind(kind: &str) -> String {
    match kind.trim().to_ascii_lowercase().as_str() {
        "" | "all" | "*" => "all".to_string(),
        "combo" | "combobox" | "select" | "dropdownlist" => "dropdown".to_string(),
        "textbox" | "textfield" | "edit" => "input".to_string(),
        "check" | "check_box" => "checkbox".to_string(),
        "captcha" | "turnstile" | "challenge" => "captcha".to_string(),
        "generic" | "box" => "generic_box".to_string(),
        other => other.to_string(),
    }
}

pub fn parse_roi(value: Option<&str>) -> Option<Rect> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    if let Ok(json) = serde_json::from_str::<Value>(value) {
        if let Some(rect) = rect_from_value(&json) {
            return Some(rect);
        }
        let x = json.get("x").and_then(number_as_i32)?;
        let y = json.get("y").and_then(number_as_i32)?;
        let width = json.get("width").and_then(number_as_i32)?;
        let height = json.get("height").and_then(number_as_i32)?;
        return Some(Rect::from_xywh(x, y, width, height));
    }
    let parts = value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>();
    if parts.len() != 4 {
        return None;
    }
    let x = parts[0].parse::<i32>().ok()?;
    let y = parts[1].parse::<i32>().ok()?;
    let width = parts[2].parse::<i32>().ok()?;
    let height = parts[3].parse::<i32>().ok()?;
    Some(Rect::from_xywh(x, y, width, height))
}

pub fn locate_visual_controls(
    image: &DynamicImage,
    kind: &str,
    max_candidates: usize,
    roi: Option<Rect>,
    screen_offset: Option<Point>,
) -> SemanticMap {
    let started = Instant::now();
    let kind = normalize_kind(kind);
    let mut controls = Vec::new();
    let kinds = if kind == "all" {
        vec!["checkbox", "dropdown", "input", "button"]
    } else {
        vec![kind.as_str()]
    };

    let components = dark_components(image, roi);
    for target_kind in kinds {
        for component in &components {
            if let Some(mut control) =
                component_to_control(image, component, target_kind, screen_offset)
            {
                if target_kind == "dropdown" && control.has_dropdown_arrow != Some(true) {
                    control.confidence = (control.confidence - 0.10).max(0.0);
                }
                controls.push(control);
            }
        }
    }

    controls.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    controls = dedupe_controls(controls);
    controls.truncate(max_candidates.max(1));

    let mut timing_ms = BTreeMap::new();
    timing_ms.insert("algorithm".to_string(), elapsed_ms(started));
    SemanticMap {
        controls,
        text_elements: Vec::new(),
        timing_ms,
    }
}

pub fn build_semantic_map(
    image: &DynamicImage,
    kind: &str,
    max_candidates: usize,
    roi: Option<Rect>,
    text_elements: Vec<TextElement>,
    uia_controls: Vec<SemanticControl>,
    screen_offset: Option<Point>,
) -> SemanticMap {
    let started = Instant::now();
    let mut visual = locate_visual_controls(
        image,
        kind,
        max_candidates.saturating_mul(3).max(24),
        roi,
        screen_offset,
    )
    .controls;
    for control in &mut visual {
        apply_text_labels(control, &text_elements);
    }
    let controls = merge_control_layers(visual, uia_controls, kind, max_candidates);
    let mut timing_ms = BTreeMap::new();
    timing_ms.insert("algorithm".to_string(), elapsed_ms(started));
    SemanticMap {
        controls,
        text_elements,
        timing_ms,
    }
}

pub fn text_elements_from_uia(
    elements: &[Value],
    screen_offset: Option<Point>,
) -> Vec<TextElement> {
    let mut text_elements = Vec::new();
    for element in elements {
        let text = first_nonempty_str(element, &["name", "automation_id"]);
        let Some(text) = text else {
            continue;
        };
        let Some(screen_rect) = element.get("rect").and_then(rect_from_value) else {
            continue;
        };
        if screen_rect.width() <= 0 || screen_rect.height() <= 0 {
            continue;
        }
        let rect = if let Some(offset) = screen_offset {
            screen_rect.shift(-offset.x, -offset.y)
        } else {
            screen_rect
        };
        text_elements.push(TextElement {
            text: text.to_string(),
            rect,
            source: "uia".to_string(),
        });
    }
    text_elements
}

pub fn controls_from_uia(elements: &[Value], screen_offset: Option<Point>) -> Vec<SemanticControl> {
    let mut controls = Vec::new();
    for element in elements {
        let control_type = element
            .get("control_type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let Some(kind) = uia_kind(control_type) else {
            continue;
        };
        let Some(screen_rect) = element.get("rect").and_then(rect_from_value) else {
            continue;
        };
        if screen_rect.width() <= 0 || screen_rect.height() <= 0 {
            continue;
        }
        let local_rect = if let Some(offset) = screen_offset {
            screen_rect.shift(-offset.x, -offset.y)
        } else {
            screen_rect
        };
        let name = first_nonempty_str(element, &["name", "automation_id"]).map(str::to_string);
        let automation_id = element
            .get("automation_id")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map(str::to_string);
        let click_point = local_rect.center();
        let screen_click_point = screen_offset.map(|offset| Point {
            x: click_point.x + offset.x,
            y: click_point.y + offset.y,
        });
        controls.push(SemanticControl {
            kind: kind.to_string(),
            name,
            confidence: 0.88,
            source_layers: vec!["uia".to_string()],
            outer_rect: local_rect,
            inner_rect: local_rect.inset(2),
            label_rect: None,
            click_point,
            screen_outer_rect: screen_offset.map(|_| screen_rect),
            screen_click_point,
            label_source: "uia".to_string(),
            has_dropdown_arrow: None,
            automation_id,
            control_type: Some(control_type.to_string()),
        });
    }
    controls
}

pub fn find_control<'a>(
    controls: &'a [SemanticControl],
    text: &str,
    occurrence: usize,
    required_kind: Option<&str>,
) -> Option<&'a SemanticControl> {
    let needle = text.trim().to_ascii_lowercase();
    let required_kind = required_kind.map(normalize_kind);
    let mut seen = 0_usize;
    for control in controls {
        if let Some(kind) = required_kind.as_ref()
            && normalize_kind(&control.kind) != *kind
        {
            continue;
        }
        if needle.is_empty() || control_matches(control, &needle) {
            if seen == occurrence {
                return Some(control);
            }
            seen += 1;
        }
    }
    None
}

fn component_to_control(
    image: &DynamicImage,
    component: &Component,
    kind: &str,
    screen_offset: Option<Point>,
) -> Option<SemanticControl> {
    let width = component.rect.width();
    let height = component.rect.height();
    let confidence = score_component(kind, width, height, component.count)?;
    let has_arrow = if matches!(kind, "dropdown" | "input" | "generic_box") {
        rect_has_dropdown_arrow(image, component.rect)
    } else {
        false
    };
    if kind == "dropdown" && !has_arrow {
        return None;
    }
    if kind == "input" && has_arrow {
        return None;
    }
    let click_point = if kind == "checkbox" {
        component.rect.center()
    } else {
        Point {
            x: component.rect.left + width / 2,
            y: component.rect.top + height / 2,
        }
    };
    let screen_click_point = screen_offset.map(|offset| Point {
        x: click_point.x + offset.x,
        y: click_point.y + offset.y,
    });
    Some(SemanticControl {
        kind: kind.to_string(),
        name: None,
        confidence,
        source_layers: vec!["visual".to_string()],
        outer_rect: component.rect,
        inner_rect: component.rect.inset(if kind == "checkbox" { 3 } else { 4 }),
        label_rect: None,
        click_point,
        screen_outer_rect: screen_offset.map(|offset| component.rect.shift(offset.x, offset.y)),
        screen_click_point,
        label_source: "none".to_string(),
        has_dropdown_arrow: if matches!(kind, "dropdown" | "input" | "generic_box") {
            Some(has_arrow)
        } else {
            None
        },
        automation_id: None,
        control_type: None,
    })
}

fn apply_text_labels(control: &mut SemanticControl, text_elements: &[TextElement]) {
    if control.name.is_some() {
        return;
    }
    let label = match control.kind.as_str() {
        "checkbox" => best_right_label(control.outer_rect, text_elements),
        "button" => best_inside_label(control.outer_rect, text_elements),
        "input" => best_left_or_above_label(control.outer_rect, text_elements),
        "dropdown" => best_left_or_above_label(control.outer_rect, text_elements)
            .or_else(|| best_inside_label(control.outer_rect, text_elements)),
        _ => best_inside_label(control.outer_rect, text_elements),
    };
    if let Some(label) = label {
        control.name = Some(label.text.clone());
        control.label_rect = Some(label.rect);
        control.label_source = label.source.clone();
    }
}

fn merge_control_layers(
    visual: Vec<SemanticControl>,
    mut uia_controls: Vec<SemanticControl>,
    kind: &str,
    max_candidates: usize,
) -> Vec<SemanticControl> {
    let requested = normalize_kind(kind);
    let mut merged = Vec::new();
    for mut visual_control in visual {
        let mut best_index = None;
        let mut best_score = 0.0_f64;
        for (index, uia) in uia_controls.iter().enumerate() {
            if !kinds_compatible(&visual_control.kind, &uia.kind) {
                continue;
            }
            let overlap = visual_control.outer_rect.iou(uia.outer_rect);
            let center_distance = visual_control.outer_rect.center_distance(uia.outer_rect);
            let proximity = if center_distance <= 24.0 { 0.40 } else { 0.0 };
            let score = overlap + proximity;
            if score > best_score {
                best_score = score;
                best_index = Some(index);
            }
        }
        if let Some(index) = best_index
            && best_score >= 0.25
        {
            let uia = uia_controls.remove(index);
            if visual_control.name.is_none() {
                visual_control.name = uia.name.clone();
                visual_control.label_source = uia.label_source.clone();
            }
            visual_control.automation_id = uia.automation_id.clone();
            visual_control.control_type = uia.control_type.clone();
            visual_control.confidence = visual_control.confidence.max(0.92);
            add_layer(&mut visual_control.source_layers, "uia");
        }
        merged.push(visual_control);
    }
    merged.extend(uia_controls);
    let mut merged = dedupe_controls(
        merged
            .into_iter()
            .filter(|control| requested == "all" || normalize_kind(&control.kind) == requested)
            .collect(),
    );
    merged.sort_by_key(|control| (control.outer_rect.top, control.outer_rect.left));
    merged.truncate(max_candidates.max(1));
    merged
}

fn dedupe_controls(mut controls: Vec<SemanticControl>) -> Vec<SemanticControl> {
    let mut keep: Vec<SemanticControl> = Vec::new();
    controls.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    'candidate: for control in controls {
        for existing in &mut keep {
            let overlaps = control.outer_rect.iou(existing.outer_rect) >= 0.55;
            let close_centers = control.outer_rect.center_distance(existing.outer_rect)
                <= (control
                    .outer_rect
                    .width()
                    .min(control.outer_rect.height())
                    .max(18) as f64);
            if kinds_compatible(&control.kind, &existing.kind) && (overlaps || close_centers) {
                if existing.name.is_none() {
                    existing.name = control.name.clone();
                }
                if existing.label_rect.is_none() {
                    existing.label_rect = control.label_rect;
                }
                if existing.automation_id.is_none() {
                    existing.automation_id = control.automation_id.clone();
                }
                if existing.control_type.is_none() {
                    existing.control_type = control.control_type.clone();
                }
                for layer in &control.source_layers {
                    add_layer(&mut existing.source_layers, layer);
                }
                continue 'candidate;
            }
        }
        keep.push(control);
    }
    keep
}

fn add_layer(layers: &mut Vec<String>, layer: &str) {
    if !layers.iter().any(|existing| existing == layer) {
        layers.push(layer.to_string());
    }
}

fn kinds_compatible(left: &str, right: &str) -> bool {
    let left = normalize_kind(left);
    let right = normalize_kind(right);
    left == right || left == "generic_box" || right == "generic_box"
}

fn control_matches(control: &SemanticControl, needle: &str) -> bool {
    let mut haystacks = vec![control.kind.to_ascii_lowercase()];
    if let Some(name) = &control.name {
        haystacks.push(name.to_ascii_lowercase());
    }
    if let Some(automation_id) = &control.automation_id {
        haystacks.push(automation_id.to_ascii_lowercase());
    }
    if let Some(control_type) = &control.control_type {
        haystacks.push(control_type.to_ascii_lowercase());
    }
    haystacks.iter().any(|haystack| haystack.contains(needle))
}

#[derive(Debug, Clone)]
struct Component {
    rect: Rect,
    count: u32,
}

fn dark_components(image: &DynamicImage, roi: Option<Rect>) -> Vec<Component> {
    let rgba = image.to_rgba8();
    let (image_width, image_height) = rgba.dimensions();
    let image_width_usize = image_width as usize;
    let raw = rgba.as_raw();
    let bounds = roi.unwrap_or(Rect {
        left: 0,
        top: 0,
        right: image_width as i32,
        bottom: image_height as i32,
    });
    let left = bounds.left.clamp(0, image_width as i32) as u32;
    let top = bounds.top.clamp(0, image_height as i32) as u32;
    let right = bounds.right.clamp(0, image_width as i32) as u32;
    let bottom = bounds.bottom.clamp(0, image_height as i32) as u32;
    if right <= left || bottom <= top {
        return Vec::new();
    }
    #[derive(Debug, Clone, Copy)]
    struct Run {
        y: i32,
        left: i32,
        right: i32,
    }

    let mut runs = Vec::new();
    for y in top..bottom {
        let source_row = y as usize * image_width_usize;
        let mut x = left;
        while x < right {
            let offset = (source_row + x as usize) * 4;
            if !is_dark_raw(
                raw[offset],
                raw[offset + 1],
                raw[offset + 2],
                raw[offset + 3],
            ) {
                x += 1;
                continue;
            }
            let run_left = x;
            x += 1;
            while x < right {
                let offset = (source_row + x as usize) * 4;
                if !is_dark_raw(
                    raw[offset],
                    raw[offset + 1],
                    raw[offset + 2],
                    raw[offset + 3],
                ) {
                    break;
                }
                x += 1;
            }
            if x - run_left >= 8 {
                runs.push(Run {
                    y: y as i32,
                    left: run_left as i32,
                    right: x as i32,
                });
            }
        }
    }

    let mut components = Vec::new();
    for (index, top_run) in runs.iter().enumerate() {
        for bottom_run in runs.iter().skip(index + 1) {
            let height = bottom_run.y - top_run.y + 1;
            if height < 12 {
                continue;
            }
            if height > 90 {
                break;
            }
            let width = top_run
                .right
                .max(bottom_run.right)
                .saturating_sub(top_run.left.min(bottom_run.left));
            if !(12..=720).contains(&width) {
                continue;
            }
            let spans_roi_edges = top_run.left.min(bottom_run.left) <= left as i32 + 2
                && top_run.right.max(bottom_run.right) >= right as i32 - 2
                && width as f64 >= (right - left) as f64 * 0.90;
            if spans_roi_edges {
                continue;
            }
            let left_delta = (top_run.left - bottom_run.left).abs();
            let right_delta = (top_run.right - bottom_run.right).abs();
            let top_width = top_run.right - top_run.left;
            let bottom_width = bottom_run.right - bottom_run.left;
            let width_delta = (top_width - bottom_width).abs();
            let overlap =
                (top_run.right.min(bottom_run.right) - top_run.left.max(bottom_run.left)).max(0);
            let overlap_ratio = overlap as f64 / top_width.min(bottom_width).max(1) as f64;
            if left_delta > 8 || right_delta > 8 || width_delta > 12 || overlap_ratio < 0.82 {
                continue;
            }
            let rect = Rect {
                left: top_run.left.min(bottom_run.left),
                top: top_run.y,
                right: top_run.right.max(bottom_run.right),
                bottom: bottom_run.y + 1,
            };
            if !has_vertical_edge_support(raw, image_width_usize, rect) {
                continue;
            }
            let count = ((top_width + bottom_width + height * 2).max(1)) as u32;
            components.push(Component { rect, count });
        }
    }
    dedupe_components(components)
}

fn has_vertical_edge_support(raw: &[u8], image_width: usize, rect: Rect) -> bool {
    let height = rect.height().max(1);
    let mut left_hits = 0_i32;
    let mut right_hits = 0_i32;
    for y in rect.top..rect.bottom {
        if vertical_edge_dark_at(raw, image_width, rect.left, y) {
            left_hits += 1;
        }
        if vertical_edge_dark_at(raw, image_width, rect.right - 1, y) {
            right_hits += 1;
        }
    }
    left_hits as f64 / height as f64 >= 0.35 && right_hits as f64 / height as f64 >= 0.35
}

fn vertical_edge_dark_at(raw: &[u8], image_width: usize, x: i32, y: i32) -> bool {
    for dx in -2..=2 {
        let candidate_x = x + dx;
        if candidate_x < 0 || y < 0 {
            continue;
        }
        let offset = (y as usize * image_width + candidate_x as usize) * 4;
        if offset + 3 >= raw.len() {
            continue;
        }
        if is_dark_raw(
            raw[offset],
            raw[offset + 1],
            raw[offset + 2],
            raw[offset + 3],
        ) {
            return true;
        }
    }
    false
}

fn dedupe_components(mut components: Vec<Component>) -> Vec<Component> {
    components.sort_by(|left, right| {
        left.rect
            .top
            .cmp(&right.rect.top)
            .then(left.rect.left.cmp(&right.rect.left))
            .then(right.rect.area().cmp(&left.rect.area()))
    });
    let mut deduped: Vec<Component> = Vec::new();
    'candidate: for component in components {
        for existing in &deduped {
            if component.rect.iou(existing.rect) >= 0.72
                || (component.rect.center_distance(existing.rect) <= 3.0
                    && (component.rect.width() - existing.rect.width()).abs() <= 6
                    && (component.rect.height() - existing.rect.height()).abs() <= 6)
            {
                continue 'candidate;
            }
        }
        deduped.push(component);
    }
    deduped
}

fn is_dark(pixel: [u8; 4]) -> bool {
    is_dark_raw(pixel[0], pixel[1], pixel[2], pixel[3])
}

fn is_dark_raw(r: u8, g: u8, b: u8, a: u8) -> bool {
    if a < 80 {
        return false;
    }
    let r = r as u16;
    let g = g as u16;
    let b = b as u16;
    ((r * 30 + g * 59 + b * 11) / 100) < 175
}

fn score_component(kind: &str, width: i32, height: i32, count: u32) -> Option<f64> {
    if width <= 0 || height <= 0 {
        return None;
    }
    let ratio = width as f64 / height as f64;
    let perimeter = (width + height).max(1) as f64 * 2.0;
    let density = count as f64 / perimeter;
    match kind {
        "checkbox" => {
            if !(12..=42).contains(&width) || !(12..=42).contains(&height) {
                return None;
            }
            if !(0.70..=1.35).contains(&ratio) {
                return None;
            }
            Some((0.70 + density.min(0.25)).min(0.97))
        }
        "button" => {
            if !(38..=260).contains(&width) || !(18..=80).contains(&height) {
                return None;
            }
            if !(1.1..=8.0).contains(&ratio) {
                return None;
            }
            Some((0.62 + density.min(0.26)).min(0.93))
        }
        "input" | "dropdown" => {
            if !(55..=700).contains(&width) || !(18..=72).contains(&height) {
                return None;
            }
            if ratio < 1.8 {
                return None;
            }
            Some((0.64 + density.min(0.24)).min(0.94))
        }
        "captcha" => {
            if !(12..=120).contains(&width) || !(12..=120).contains(&height) {
                return None;
            }
            if !(0.65..=1.45).contains(&ratio) {
                return None;
            }
            Some((0.75 + density.min(0.25)).min(0.98))
        }
        "generic_box" => {
            if width < 10 || height < 10 {
                return None;
            }
            Some((0.50 + density.min(0.25)).min(0.86))
        }
        _ => None,
    }
}

fn rect_has_dropdown_arrow(image: &DynamicImage, rect: Rect) -> bool {
    let (image_width, image_height) = image.dimensions();
    let rgba = image.to_rgba8();
    let inset = 4_i32;
    let stripe_width = (rect.width() / 4).clamp(14, 38);
    let x0 = (rect.right - stripe_width)
        .max(rect.left + inset)
        .clamp(0, image_width as i32);
    let x1 = (rect.right - inset).max(x0).clamp(0, image_width as i32);
    let y0 = (rect.top + inset).clamp(0, image_height as i32);
    let y1 = (rect.bottom - inset).max(y0).clamp(0, image_height as i32);
    if x1 <= x0 || y1 <= y0 {
        return false;
    }
    let mut count = 0_u32;
    let mut min_x = x1;
    let mut min_y = y1;
    let mut max_x = x0;
    let mut max_y = y0;
    for y in y0..y1 {
        for x in x0..x1 {
            let pixel = rgba.get_pixel(x as u32, y as u32).0;
            if is_dark(pixel) {
                count += 1;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    count >= 8 && (max_x - min_x) >= 5 && (max_y - min_y) >= 4
}

fn best_right_label<'a>(rect: Rect, text_elements: &'a [TextElement]) -> Option<&'a TextElement> {
    text_elements
        .iter()
        .filter(|text| text.rect.left >= rect.right && vertical_overlap(rect, text.rect) >= 0.45)
        .min_by_key(|text| (text.rect.left - rect.right).abs())
}

fn best_left_or_above_label<'a>(
    rect: Rect,
    text_elements: &'a [TextElement],
) -> Option<&'a TextElement> {
    let left = text_elements
        .iter()
        .filter(|text| text.rect.right <= rect.left && vertical_overlap(rect, text.rect) >= 0.35)
        .min_by_key(|text| (rect.left - text.rect.right).abs());
    if left.is_some() {
        return left;
    }
    text_elements
        .iter()
        .filter(|text| text.rect.bottom <= rect.top && horizontal_overlap(rect, text.rect) >= 0.25)
        .min_by_key(|text| (rect.top - text.rect.bottom).abs())
}

fn best_inside_label<'a>(rect: Rect, text_elements: &'a [TextElement]) -> Option<&'a TextElement> {
    text_elements
        .iter()
        .filter(|text| rect.intersection_area(text.rect) > 0)
        .max_by_key(|text| rect.intersection_area(text.rect))
}

fn vertical_overlap(left: Rect, right: Rect) -> f64 {
    let overlap = (left.bottom.min(right.bottom) - left.top.max(right.top)).max(0) as f64;
    let denom = left.height().min(right.height()).max(1) as f64;
    overlap / denom
}

fn horizontal_overlap(left: Rect, right: Rect) -> f64 {
    let overlap = (left.right.min(right.right) - left.left.max(right.left)).max(0) as f64;
    let denom = left.width().min(right.width()).max(1) as f64;
    overlap / denom
}

fn rect_from_value(value: &Value) -> Option<Rect> {
    if value.get("left").is_some() {
        return Some(Rect {
            left: value.get("left").and_then(number_as_i32)?,
            top: value.get("top").and_then(number_as_i32)?,
            right: value.get("right").and_then(number_as_i32)?,
            bottom: value.get("bottom").and_then(number_as_i32)?,
        });
    }
    let x = value.get("x").and_then(number_as_i32)?;
    let y = value.get("y").and_then(number_as_i32)?;
    let width = value.get("width").and_then(number_as_i32)?;
    let height = value.get("height").and_then(number_as_i32)?;
    Some(Rect::from_xywh(x, y, width, height))
}

fn number_as_i32(value: &Value) -> Option<i32> {
    if let Some(number) = value.as_i64() {
        return i32::try_from(number).ok();
    }
    value.as_f64().map(|number| number.round() as i32)
}

fn first_nonempty_str<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .filter_map(|key| value.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .find(|text| !text.is_empty())
}

fn uia_kind(control_type: &str) -> Option<&'static str> {
    let lower = control_type.to_ascii_lowercase();
    if lower.contains("checkbox") {
        Some("checkbox")
    } else if lower.contains("combobox") {
        Some("dropdown")
    } else if lower.contains("edit") || lower.contains("document") {
        Some("input")
    } else if lower.contains("button") || lower.contains("hyperlink") || lower.contains("menuitem")
    {
        Some("button")
    } else {
        None
    }
}

fn elapsed_ms(started: Instant) -> f64 {
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    (ms * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;
    use image::RgbaImage;

    fn fixture_image() -> DynamicImage {
        let mut image = RgbaImage::from_pixel(420, 240, Rgba([255, 255, 255, 255]));
        draw_rect(&mut image, 24, 34, 48, 58, Rgba([0, 0, 0, 255]));
        draw_rect(&mut image, 92, 78, 310, 110, Rgba([45, 45, 45, 255]));
        draw_rect(&mut image, 92, 124, 310, 156, Rgba([45, 45, 45, 255]));
        draw_triangle(&mut image, 286, 136);
        draw_rect(&mut image, 92, 174, 178, 210, Rgba([45, 45, 45, 255]));
        DynamicImage::ImageRgba8(image)
    }

    fn draw_rect(
        image: &mut RgbaImage,
        left: u32,
        top: u32,
        right: u32,
        bottom: u32,
        color: Rgba<u8>,
    ) {
        for x in left..=right {
            image.put_pixel(x, top, color);
            image.put_pixel(x, top + 1, color);
            image.put_pixel(x, bottom, color);
            image.put_pixel(x, bottom - 1, color);
        }
        for y in top..=bottom {
            image.put_pixel(left, y, color);
            image.put_pixel(left + 1, y, color);
            image.put_pixel(right, y, color);
            image.put_pixel(right - 1, y, color);
        }
    }

    fn draw_triangle(image: &mut RgbaImage, x: u32, y: u32) {
        for dy in 0..8 {
            for dx in dy..(12 - dy) {
                image.put_pixel(x + dx, y + dy, Rgba([25, 25, 25, 255]));
            }
        }
    }

    fn text_elements() -> Vec<TextElement> {
        vec![
            TextElement {
                text: "Enable logs".to_string(),
                rect: Rect::from_xywh(58, 32, 90, 26),
                source: "fixture".to_string(),
            },
            TextElement {
                text: "Name".to_string(),
                rect: Rect::from_xywh(24, 84, 50, 24),
                source: "fixture".to_string(),
            },
            TextElement {
                text: "Mode".to_string(),
                rect: Rect::from_xywh(24, 130, 50, 24),
                source: "fixture".to_string(),
            },
            TextElement {
                text: "Apply".to_string(),
                rect: Rect::from_xywh(112, 182, 50, 20),
                source: "fixture".to_string(),
            },
        ]
    }

    #[test]
    fn detects_basic_control_geometry() {
        let image = fixture_image();
        let result = locate_visual_controls(&image, "all", 20, None, None);
        assert!(
            result
                .controls
                .iter()
                .any(|control| control.kind == "checkbox")
        );
        assert!(
            result
                .controls
                .iter()
                .any(|control| control.kind == "input")
        );
        assert!(
            result
                .controls
                .iter()
                .any(|control| control.kind == "dropdown")
        );
        assert!(
            result
                .controls
                .iter()
                .any(|control| control.kind == "button")
        );
        let dropdown = result
            .controls
            .iter()
            .find(|control| control.kind == "dropdown")
            .unwrap();
        assert_eq!(dropdown.has_dropdown_arrow, Some(true));
        assert!(dropdown.outer_rect.width() > 180);
        assert!(dropdown.inner_rect.width() < dropdown.outer_rect.width());
    }

    #[test]
    fn infers_labels_from_text_elements() {
        let image = fixture_image();
        let result = build_semantic_map(&image, "all", 20, None, text_elements(), Vec::new(), None);
        assert!(
            result
                .controls
                .iter()
                .any(|control| control.kind == "checkbox"
                    && control.name.as_deref() == Some("Enable logs"))
        );
        assert!(
            result.controls.iter().any(
                |control| control.kind == "dropdown" && control.name.as_deref() == Some("Mode")
            )
        );
        assert!(
            result
                .controls
                .iter()
                .any(|control| control.kind == "button" && control.name.as_deref() == Some("Apply"))
        );
    }

    #[test]
    fn merges_uia_with_visual_controls() {
        let image = fixture_image();
        let uia = vec![SemanticControl {
            kind: "checkbox".to_string(),
            name: Some("Enable logs".to_string()),
            confidence: 0.88,
            source_layers: vec!["uia".to_string()],
            outer_rect: Rect::from_xywh(24, 34, 24, 24),
            inner_rect: Rect::from_xywh(26, 36, 20, 20),
            label_rect: None,
            click_point: Point { x: 36, y: 46 },
            screen_outer_rect: None,
            screen_click_point: None,
            label_source: "uia".to_string(),
            has_dropdown_arrow: None,
            automation_id: Some("EnableLogs".to_string()),
            control_type: Some("ControlType.CheckBox".to_string()),
        }];
        let result = build_semantic_map(&image, "checkbox", 10, None, Vec::new(), uia, None);
        let checkbox = result.controls.first().unwrap();
        assert_eq!(checkbox.name.as_deref(), Some("Enable logs"));
        assert!(checkbox.source_layers.contains(&"visual".to_string()));
        assert!(checkbox.source_layers.contains(&"uia".to_string()));
        assert_eq!(checkbox.automation_id.as_deref(), Some("EnableLogs"));
    }

    #[test]
    fn dense_surface_algorithm_stays_millisecond_scale() {
        let mut image = RgbaImage::from_pixel(1280, 900, Rgba([255, 255, 255, 255]));
        for row in 0..24_u32 {
            let y = 24 + row * 34;
            draw_rect(&mut image, 32, y, 54, y + 22, Rgba([0, 0, 0, 255]));
            draw_rect(&mut image, 300, y - 4, 620, y + 28, Rgba([45, 45, 45, 255]));
            draw_rect(
                &mut image,
                770,
                y - 4,
                1090,
                y + 28,
                Rgba([45, 45, 45, 255]),
            );
            draw_triangle(&mut image, 1065, y + 8);
        }
        let image = DynamicImage::ImageRgba8(image);
        let started = Instant::now();
        let result = locate_visual_controls(&image, "all", 100, None, None);
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        assert!(
            result.controls.len() >= 48,
            "found {} controls in dense synthetic surface",
            result.controls.len()
        );
        assert!(
            elapsed < 1000.0,
            "semantic visual pass took {elapsed:.3}ms for dense synthetic surface"
        );
    }
}
