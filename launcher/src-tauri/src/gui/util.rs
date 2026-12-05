use eframe::egui;
use serde_json::{json, Value};

use crate::gui::App;

// ---- 内置矢量图标：原界面 lucide 图标的最小手绘集，随主题着色 ----

#[derive(Clone, Copy)]
pub enum Icon {
    Overview,
    Instances,
    Kernels,
    Market,
    Packs,
    Releases,
    Profile,
    Achievements,
    Tasks,
    Settings,
    Plus,
    Radio,
    Sun,
    Moon,
    SkinPixel,
    SkinStandard,
}

pub fn paint_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    icon: Icon,
    color: egui::Color32,
) {
    let stroke = egui::Stroke::new(1.5, color);
    let s = size * 0.5;
    let c = center;
    let pt = |dx: f32, dy: f32| egui::pos2(c.x + dx * s, c.y + dy * s);
    let line = |points: Vec<egui::Pos2>| painter.add(egui::Shape::line(points, stroke));
    let seg = |a: egui::Pos2, b: egui::Pos2| painter.line_segment([a, b], stroke);
    let kind = egui::StrokeKind::Middle;
    match icon {
        Icon::Overview => {
            for (dx, dy) in [
                (-0.42f32, -0.42f32),
                (0.42, -0.42),
                (-0.42, 0.42),
                (0.42, 0.42),
            ] {
                let rect = egui::Rect::from_center_size(pt(dx, dy), egui::vec2(0.48 * s, 0.48 * s));
                painter.rect_stroke(rect, egui::CornerRadius::same(2), stroke, kind);
            }
        }
        Icon::Instances => {
            // 立方体
            painter.add(egui::Shape::closed_line(
                vec![
                    pt(0.0, -0.68),
                    pt(-0.6, -0.34),
                    pt(-0.6, 0.34),
                    pt(0.0, 0.68),
                    pt(0.6, 0.34),
                    pt(0.6, -0.34),
                ],
                stroke,
            ));
            line(vec![pt(-0.6, -0.34), pt(0.0, 0.0), pt(0.6, -0.34)]);
            line(vec![pt(0.0, 0.0), pt(0.0, 0.68)]);
        }
        Icon::Kernels => {
            for dy in [-0.45f32, 0.0, 0.45] {
                line(vec![pt(-0.62, dy), pt(0.0, dy + 0.22), pt(0.62, dy)]);
            }
        }
        Icon::Market => {
            let rect = egui::Rect::from_center_size(c, egui::vec2(1.0 * s, 1.3 * s));
            painter.rect_stroke(rect, egui::CornerRadius::same(2), stroke, kind);
            seg(
                egui::pos2(rect.right() - 0.35 * s, rect.top()),
                egui::pos2(rect.right(), rect.top() + 0.35 * s),
            );
            let inner = egui::Rect::from_center_size(pt(0.0, 0.2), egui::vec2(0.5 * s, 0.5 * s));
            painter.rect_stroke(inner, egui::CornerRadius::same(1), stroke, kind);
        }
        Icon::Packs => {
            let rect = egui::Rect::from_center_size(c, egui::vec2(1.25 * s, 1.25 * s));
            painter.rect_stroke(rect, egui::CornerRadius::same(2), stroke, kind);
            let y = rect.top() + 0.38 * s;
            seg(egui::pos2(rect.left(), y), egui::pos2(rect.right(), y));
            seg(pt(0.0, y), pt(0.0, y + 0.32 * s));
        }
        Icon::Releases => {
            seg(pt(0.0, -0.62), pt(0.0, 0.25));
            line(vec![pt(-0.35, -0.12), pt(0.0, 0.25), pt(0.35, -0.12)]);
            seg(pt(-0.55, 0.6), pt(0.55, 0.6));
        }
        Icon::Profile => {
            painter.circle(pt(0.0, -0.28), 0.3 * s, egui::Color32::TRANSPARENT, stroke);
            let mut pts = Vec::new();
            for i in 0..=12 {
                let a = std::f32::consts::PI * (1.0 - i as f32 / 12.0);
                pts.push(egui::pos2(
                    c.x + (0.55 * s) * a.cos(),
                    c.y + 0.62 * s - (0.42 * s) * a.sin(),
                ));
            }
            line(pts);
        }
        Icon::Achievements => {
            seg(pt(-0.42, -0.5), pt(0.42, -0.5));
            line(vec![
                pt(-0.42, -0.5),
                pt(-0.3, 0.1),
                pt(0.3, 0.1),
                pt(0.42, -0.5),
            ]);
            seg(pt(0.0, 0.1), pt(0.0, 0.42));
            seg(pt(-0.25, 0.42), pt(-0.25, 0.55));
            seg(pt(0.25, 0.42), pt(0.25, 0.55));
            seg(pt(-0.35, 0.55), pt(0.35, 0.55));
        }
        Icon::Tasks => {
            line(vec![
                pt(-0.68, 0.0),
                pt(-0.32, 0.0),
                pt(-0.1, -0.55),
                pt(0.14, 0.55),
                pt(0.34, 0.0),
                pt(0.68, 0.0),
            ]);
        }
        Icon::Settings => {
            seg(pt(-0.6, -0.28), pt(0.6, -0.28));
            painter.circle(
                pt(0.18, -0.28),
                0.16 * s,
                egui::Color32::TRANSPARENT,
                stroke,
            );
            seg(pt(-0.6, 0.3), pt(0.6, 0.3));
            painter.circle(pt(-0.2, 0.3), 0.16 * s, egui::Color32::TRANSPARENT, stroke);
        }
        Icon::Plus => {
            seg(pt(-0.5, 0.0), pt(0.5, 0.0));
            seg(pt(0.0, -0.5), pt(0.0, 0.5));
        }
        Icon::Radio => {
            painter.circle(c, 0.14 * s, color, egui::Stroke::NONE);
            for r in [0.32f32, 0.58] {
                let mut pts = Vec::new();
                for i in 0..=8 {
                    let a = -std::f32::consts::FRAC_PI_4
                        + std::f32::consts::FRAC_PI_2 * (i as f32 / 8.0);
                    pts.push(egui::pos2(c.x + r * s * a.cos(), c.y - r * s * a.sin()));
                }
                line(pts);
            }
        }
        Icon::Sun => {
            for d in 0..8 {
                let a = std::f32::consts::FRAC_PI_4 * d as f32;
                let dir = egui::vec2(a.cos(), a.sin());
                seg(
                    pt(dir.x * 0.62, dir.y * 0.62),
                    pt(dir.x * 0.82, dir.y * 0.82),
                );
            }
            painter.circle(c, 0.34 * s, egui::Color32::TRANSPARENT, stroke);
        }
        Icon::Moon => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    pt(0.1, -0.62),
                    pt(0.45, -0.38),
                    pt(0.55, 0.0),
                    pt(0.45, 0.38),
                    pt(0.1, 0.62),
                    pt(-0.1, 0.38),
                    pt(-0.55, 0.22),
                    pt(-0.62, 0.0),
                    pt(-0.55, -0.22),
                    pt(-0.1, -0.38),
                ],
                egui::Color32::TRANSPARENT,
                stroke,
            ));
        }
        Icon::SkinPixel => {
            // 鲸鱼形像素块
            for (dx, dy) in [
                (-0.5f32, 0.0),
                (-0.3, -0.25),
                (0.0, -0.3),
                (0.3, -0.25),
                (0.5, 0.0),
                (0.3, 0.25),
                (-0.3, 0.25),
            ] {
                let r = egui::Rect::from_center_size(pt(dx, dy), egui::vec2(0.3 * s, 0.3 * s));
                painter.rect(
                    egui::Rect::from_center_size(
                        r.center(),
                        r.size() - egui::vec2(0.05 * s, 0.05 * s),
                    ),
                    egui::CornerRadius::ZERO,
                    color,
                    egui::Stroke::NONE,
                    egui::StrokeKind::Inside,
                );
            }
        }
        Icon::SkinStandard => {
            let rect = egui::Rect::from_center_size(c, egui::vec2(1.1 * s, 0.8 * s));
            painter.rect_filled(rect, egui::CornerRadius::same(2), color.gamma_multiply(0.1));
            for y in [-0.24f32, 0.0, 0.24] {
                seg(
                    egui::pos2(rect.left() + 0.22 * s, c.y + y * s),
                    egui::pos2(rect.right() - 0.06 * s, c.y + y * s),
                );
            }
        }
    }
}

/// 在当前布局里画一个图标占位。
pub fn icon(ui: &mut egui::Ui, icon: Icon, color: egui::Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    paint_icon(ui.painter(), rect.center(), size, icon, color);
}

/// 原版鲸鱼 logo（窗口图标同一张图）。
pub fn logo(ui: &mut egui::Ui, texture: &egui::TextureHandle, size: f32) {
    ui.add(egui::Image::from_texture((
        texture.id(),
        egui::vec2(size, size),
    )));
}

// ---- 像素鲸鱼与驾驶舱装饰（数据来自原 pixel-world.tsx）----

type Px = (f32, f32, f32, f32);

const WHALE_BODY_LIGHT: &[Px] = &[
    (92.0, 12.0, 12.0, 4.0),
    (84.0, 16.0, 40.0, 4.0),
    (76.0, 20.0, 72.0, 4.0),
    (68.0, 24.0, 104.0, 4.0),
    (60.0, 28.0, 144.0, 4.0),
    (52.0, 32.0, 176.0, 4.0),
    (44.0, 36.0, 192.0, 4.0),
    (36.0, 40.0, 192.0, 4.0),
    (36.0, 44.0, 184.0, 4.0),
    (32.0, 48.0, 184.0, 4.0),
    (24.0, 52.0, 184.0, 4.0),
    (20.0, 56.0, 180.0, 4.0),
    (16.0, 60.0, 176.0, 4.0),
    (12.0, 64.0, 176.0, 4.0),
    (8.0, 68.0, 172.0, 4.0),
    (8.0, 72.0, 164.0, 4.0),
    (4.0, 76.0, 160.0, 4.0),
    (4.0, 80.0, 152.0, 4.0),
    (8.0, 84.0, 144.0, 4.0),
    (12.0, 88.0, 132.0, 4.0),
    (16.0, 92.0, 116.0, 4.0),
    (24.0, 96.0, 100.0, 4.0),
    (32.0, 100.0, 84.0, 4.0),
    (44.0, 104.0, 60.0, 4.0),
];
const WHALE_BODY_MID: &[Px] = &[
    (92.0, 44.0, 124.0, 4.0),
    (80.0, 48.0, 144.0, 4.0),
    (68.0, 52.0, 156.0, 4.0),
    (56.0, 56.0, 164.0, 4.0),
    (44.0, 60.0, 168.0, 4.0),
    (36.0, 64.0, 164.0, 4.0),
    (32.0, 68.0, 160.0, 4.0),
    (28.0, 72.0, 152.0, 4.0),
    (28.0, 76.0, 144.0, 4.0),
    (32.0, 80.0, 132.0, 4.0),
    (40.0, 84.0, 120.0, 4.0),
    (52.0, 88.0, 104.0, 4.0),
    (68.0, 92.0, 84.0, 4.0),
];
const WHALE_BODY_DARK: &[Px] = &[
    (48.0, 88.0, 108.0, 4.0),
    (60.0, 92.0, 96.0, 4.0),
    (76.0, 96.0, 80.0, 4.0),
    (96.0, 100.0, 64.0, 4.0),
    (120.0, 104.0, 40.0, 4.0),
    (128.0, 108.0, 24.0, 4.0),
];
const WHALE_BODY_WHITE: &[Px] = &[
    (36.0, 64.0, 12.0, 8.0),
    (52.0, 72.0, 12.0, 4.0),
    (68.0, 80.0, 16.0, 4.0),
    (88.0, 84.0, 20.0, 4.0),
    (112.0, 88.0, 16.0, 4.0),
    (136.0, 88.0, 16.0, 4.0),
];
const WHALE_BODY_NAVY: &[Px] = &[
    (64.0, 72.0, 8.0, 8.0),
    (104.0, 84.0, 20.0, 4.0),
    (112.0, 92.0, 16.0, 4.0),
    (124.0, 100.0, 12.0, 4.0),
    (144.0, 104.0, 8.0, 4.0),
];
const WHALE_BODY_PALE: &[Px] = &[
    (56.0, 28.0, 8.0, 4.0),
    (72.0, 32.0, 12.0, 4.0),
    (88.0, 40.0, 12.0, 4.0),
    (112.0, 48.0, 20.0, 4.0),
    (132.0, 56.0, 16.0, 4.0),
    (156.0, 64.0, 12.0, 4.0),
];
const WHALE_TAIL_LIGHT: &[Px] = &[
    (208.0, 48.0, 16.0, 4.0),
    (216.0, 44.0, 12.0, 4.0),
    (224.0, 40.0, 12.0, 4.0),
    (228.0, 32.0, 16.0, 4.0),
    (232.0, 24.0, 16.0, 4.0),
    (240.0, 16.0, 16.0, 4.0),
    (244.0, 8.0, 16.0, 4.0),
    (252.0, 4.0, 20.0, 4.0),
    (264.0, 8.0, 12.0, 4.0),
    (260.0, 16.0, 16.0, 4.0),
    (256.0, 20.0, 12.0, 4.0),
    (248.0, 28.0, 12.0, 4.0),
    (244.0, 36.0, 12.0, 4.0),
    (236.0, 44.0, 16.0, 4.0),
    (228.0, 52.0, 16.0, 4.0),
    (224.0, 60.0, 12.0, 4.0),
    (216.0, 64.0, 16.0, 4.0),
    (212.0, 72.0, 12.0, 4.0),
    (204.0, 76.0, 16.0, 4.0),
    (196.0, 80.0, 16.0, 4.0),
];
const WHALE_TAIL_WHITE: &[Px] = &[
    (252.0, 4.0, 20.0, 4.0),
    (260.0, 8.0, 12.0, 4.0),
    (244.0, 16.0, 8.0, 4.0),
];
const WHALE_TAIL_MID: &[Px] = &[
    (216.0, 52.0, 12.0, 4.0),
    (224.0, 60.0, 12.0, 4.0),
    (212.0, 68.0, 12.0, 4.0),
    (204.0, 76.0, 12.0, 4.0),
];
const WHALE_BELLY: &[(f32, f32, f32, f32, egui::Color32)] = &[
    (
        36.0,
        92.0,
        12.0,
        4.0,
        egui::Color32::from_rgb(0xbd, 0xe7, 0xff),
    ),
    (
        52.0,
        96.0,
        16.0,
        4.0,
        egui::Color32::from_rgb(0xbd, 0xe7, 0xff),
    ),
    (
        72.0,
        100.0,
        20.0,
        4.0,
        egui::Color32::from_rgb(0x8f, 0xd0, 0xff),
    ),
    (
        96.0,
        104.0,
        24.0,
        4.0,
        egui::Color32::from_rgb(0x6f, 0xb8, 0xff),
    ),
];

/// 按原版 viewBox (280×124) 绘制像素鲸鱼；scale=1 时逐像素清晰。
pub fn paint_whale(painter: &egui::Painter, origin: egui::Pos2, scale: f32) {
    let light = egui::Color32::from_rgb(0x72, 0xb9, 0xff);
    let mid = egui::Color32::from_rgb(0x2f, 0x7c, 0xff);
    let dark = egui::Color32::from_rgb(0x15, 0x50, 0xb8);
    let white = egui::Color32::from_rgb(0xea, 0xf7, 0xff);
    let navy = egui::Color32::from_rgb(0x0a, 0x23, 0x4f);
    let pale = egui::Color32::from_rgb(0x9e, 0xd8, 0xff);
    let draw = |rects: &[Px], color: egui::Color32| {
        for (x, y, w, h) in rects {
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(origin.x + x * scale, origin.y + y * scale),
                    egui::vec2(w * scale, h * scale),
                ),
                egui::CornerRadius::same(0),
                color,
            );
        }
    };
    draw(WHALE_TAIL_LIGHT, light);
    draw(WHALE_TAIL_WHITE, white);
    draw(WHALE_TAIL_MID, mid);
    draw(WHALE_BODY_LIGHT, light);
    draw(WHALE_BODY_MID, mid);
    draw(WHALE_BODY_DARK, dark);
    draw(WHALE_BODY_WHITE, white);
    draw(WHALE_BODY_NAVY, navy);
    draw(WHALE_BODY_PALE, pale);
    for (x, y, w, h, color) in WHALE_BELLY {
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(origin.x + x * scale, origin.y + y * scale),
                egui::vec2(w * scale, h * scale),
            ),
            egui::CornerRadius::same(0),
            *color,
        );
    }
}

/// 驾驶舱四角的 ⌐ 括号。
pub fn cockpit_corners(painter: &egui::Painter, rect: egui::Rect, pal: &Palette) {
    let stroke = egui::Stroke::new(1.5, pal.text.gamma_multiply(0.45));
    let inset = 6.0;
    let length = 16.0;
    let tl = egui::pos2(rect.left() + inset, rect.top() + inset);
    painter.line_segment([tl, egui::pos2(tl.x + length, tl.y)], stroke);
    painter.line_segment([tl, egui::pos2(tl.x, tl.y + length)], stroke);
    let tr = egui::pos2(rect.right() - inset, rect.top() + inset);
    painter.line_segment([egui::pos2(tr.x - length, tr.y), tr], stroke);
    painter.line_segment([tr, egui::pos2(tr.x, tr.y + length)], stroke);
    let bl = egui::pos2(rect.left() + inset, rect.bottom() - inset);
    painter.line_segment([bl, egui::pos2(bl.x + length, bl.y)], stroke);
    painter.line_segment([egui::pos2(bl.x, bl.y - length), bl], stroke);
    let br = egui::pos2(rect.right() - inset, rect.bottom() - inset);
    painter.line_segment([egui::pos2(br.x - length, br.y), br], stroke);
    painter.line_segment([egui::pos2(br.x, br.y - length), br], stroke);
}

/// 顶部遥测条里的 8 根小柱。
pub fn telemetry_bars(ui: &mut egui::Ui, pal: &Palette) {
    let heights = [5.0f32, 9.0, 6.0, 12.0, 7.0, 10.0, 4.0, 8.0];
    let (area, _) = ui.allocate_exact_size(egui::vec2(38.0, 12.0), egui::Sense::hover());
    for (index, height) in heights.iter().enumerate() {
        let color = match index % 3 {
            0 => pal.accent,
            1 => pal.muted,
            _ => pal.text.gamma_multiply(0.55),
        };
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(area.left() + index as f32 * 4.6, area.bottom() - height),
                egui::vec2(3.0, *height),
            ),
            egui::CornerRadius::same(1),
            color,
        );
    }
}

/// 舞台右下角的均衡器小柱。
pub fn stage_pixels(ui: &mut egui::Ui, pal: &Palette) {
    let heights = [8.0f32, 14.0, 6.0, 11.0];
    let colors = [pal.accent, pal.text, pal.coral, pal.muted];
    let (area, _) = ui.allocate_exact_size(egui::vec2(46.0, 14.0), egui::Sense::hover());
    for (index, height) in heights.iter().enumerate() {
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(
                    area.right() - 5.0 - index as f32 * 11.0,
                    area.bottom() - height,
                ),
                egui::vec2(5.0, *height),
            ),
            egui::CornerRadius::same(1),
            colors[index],
        );
    }
}

/// 像素小鱼（32×16，variant 翻转配色）。
pub fn paint_fish(painter: &egui::Painter, origin: egui::Pos2, scale: f32, variant: usize) {
    let (body, fin) = if variant % 2 == 1 {
        (
            egui::Color32::from_rgb(0xea, 0xf7, 0xff),
            egui::Color32::from_rgb(0x6f, 0xb8, 0xff),
        )
    } else {
        (
            egui::Color32::from_rgb(0x6f, 0xb8, 0xff),
            egui::Color32::from_rgb(0xea, 0xf7, 0xff),
        )
    };
    let eye = egui::Color32::from_rgb(0x08, 0x1a, 0x3a);
    let rect = |x: f32, y: f32, w: f32, h: f32, color: egui::Color32| {
        painter.rect_filled(
            egui::Rect::from_min_size(
                origin + egui::vec2(x * scale, y * scale),
                egui::vec2(w * scale, h * scale),
            ),
            egui::CornerRadius::same(0),
            color,
        );
    };
    rect(0.0, 8.0, 8.0, 4.0, fin);
    rect(8.0, 4.0, 24.0, 4.0, body);
    rect(4.0, 8.0, 20.0, 4.0, body);
    rect(8.0, 12.0, 12.0, 4.0, body);
    rect(20.0, 8.0, 4.0, 4.0, eye);
    rect(12.0, 12.0, 8.0, 4.0, fin);
}

/// 像素云。
pub fn paint_cloud(painter: &egui::Painter, origin: egui::Pos2, scale: f32, color: egui::Color32) {
    for (x, y, w, h) in [
        (0.0f32, 6.0, 8.0, 4.0),
        (5.0, 2.0, 9.0, 8.0),
        (13.0, 6.0, 8.0, 4.0),
    ] {
        painter.rect_filled(
            egui::Rect::from_min_size(
                origin + egui::vec2(x * scale, y * scale),
                egui::vec2(w * scale, h * scale),
            ),
            egui::CornerRadius::same(0),
            color,
        );
    }
}

/// 全窗环境粒子（原 AmbientWorld 画布的移植）。
pub fn ambient_particles(ui: &mut egui::Ui, _pal: &Palette, t: f32) {
    let area = ui.max_rect();
    let w = area.width();
    let h = area.height();
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let count = ((w * h / 18000.0) as usize).min(90);
    for i in 0..count {
        let base_x = ((i as f32 * 137.51) % 997.0) / 997.0 * w;
        let base_y = ((i as f32 * 283.73) % 991.0) / 991.0 * h;
        let depth = 0.2 + (i % 7) as f32 / 9.0;
        let size = if i % 10 == 0 {
            4.0
        } else if i % 3 == 0 {
            3.0
        } else {
            2.0
        };
        let phase = i as f32 * 1.618;
        let cross = i % 12 == 0;
        let x = (((base_x + t * 6.0 * depth + w) % w) / 2.0).floor() * 2.0;
        let y = ((base_y + (t * 0.4 + phase).sin() * 9.0) / 2.0).floor() * 2.0;
        let alpha = (0.1 + depth * 0.32 + (t + phase).sin() * 0.09).clamp(0.06, 0.6);
        let alpha = (alpha * 255.0) as u8;
        let color = if cross {
            egui::Color32::from_rgba_unmultiplied(226, 245, 255, alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(71, 151, 255, alpha)
        };
        let painter = ui.painter();
        let origin = area.min + egui::vec2(x, y);
        painter.rect_filled(
            egui::Rect::from_min_size(origin, egui::vec2(size, size)),
            egui::CornerRadius::same(0),
            color,
        );
        if cross {
            painter.rect_filled(
                egui::Rect::from_min_size(origin + egui::vec2(-5.0, 1.0), egui::vec2(15.0, 2.0)),
                egui::CornerRadius::same(0),
                color,
            );
            painter.rect_filled(
                egui::Rect::from_min_size(origin + egui::vec2(1.0, -5.0), egui::vec2(2.0, 15.0)),
                egui::CornerRadius::same(0),
                color,
            );
        }
    }
}

/// 图标 + 文字整体居中的主按钮。
pub fn primary_icon_button(
    ui: &mut egui::Ui,
    pal: &Palette,
    icon: Icon,
    text: &str,
) -> egui::Response {
    let font = egui::FontId::new(
        13.0,
        if pal.pixel {
            egui::FontFamily::Name("pixel".into())
        } else {
            egui::FontFamily::Proportional
        },
    );
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE);
    let gap = 6.0;
    let content = 13.0 + gap + galley.size().x;
    let pad_x = 14.0;
    let response = button_response(
        ui,
        pal,
        egui::vec2(content + pad_x * 2.0, galley.size().y),
        pal.accent,
        if pal.pixel {
            egui::Stroke::new(2.0, pal.text)
        } else {
            egui::Stroke::NONE
        },
        egui::Color32::WHITE,
        pal.radius(6),
    );
    let start = response.rect.center().x - (content + pad_x * 2.0) * 0.5 + pad_x;
    let cy = response.rect.center().y;
    paint_icon(
        ui.painter(),
        egui::pos2(start + 6.5, cy),
        13.0,
        icon,
        egui::Color32::WHITE,
    );
    ui.painter().text(
        egui::pos2(start + 13.0 + gap, cy),
        egui::Align2::LEFT_CENTER,
        text,
        font,
        egui::Color32::WHITE,
    );
    response
}

// ---- 轻量 JSON 读取：引擎返回的都是 serde_json::Value，直接按字段取，
// 缺字段一律回落为空值，避免为了展示再造一套镜像类型。 ----

pub fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn opt<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

pub fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn f(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

pub fn i(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

pub fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

// ---- 格式化 ----

pub fn date_time(raw: &str) -> String {
    if raw.trim().is_empty() {
        return "未知".into();
    }
    chrono::DateTime::parse_from_rfc3339(raw)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%m月%d日 %H:%M")
                .to_string()
        })
        .unwrap_or_else(|_| raw.to_string())
}

pub fn bytes(value: f64) -> String {
    if !value.is_finite() || value < 0.0 {
        return "大小未知".into();
    }
    if value == 0.0 {
        return "0 B".into();
    }
    let units = ["B", "KB", "MB", "GB"];
    let idx = ((value.ln() / 1024f64.ln()).floor() as usize).min(units.len() - 1);
    if idx == 0 {
        format!("{} {}", value as u64, units[0])
    } else {
        format!("{:.1} {}", value / 1024f64.powi(idx as i32), units[idx])
    }
}

pub fn tokens(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        return "0".into();
    }
    if value >= 1_000_000_000.0 {
        format!("{:.1}B", value / 1_000_000_000.0)
    } else if value >= 1_000_000.0 {
        format!("{:.1}M", value / 1_000_000.0)
    } else if value >= 1_000.0 {
        format!("{:.1}K", value / 1_000.0)
    } else {
        format!("{}", value as u64)
    }
}

pub fn speed(value: f64) -> String {
    if value > 0.0 {
        format!("{:.1} tok/s", value)
    } else {
        "—".into()
    }
}

pub fn cost(value: Option<f64>) -> String {
    match value {
        None => "未配置".into(),
        Some(v) if v > 0.0 && v < 0.01 => "< ¥0.01".into(),
        Some(v) => format!("¥{:.2}", v),
    }
}

pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "harness" => "Harness",
        "eac-desktop" => "EAC Desktop",
        "official-desktop" => "Official Desktop",
        _ => "未知类型",
    }
}

pub fn status_label(status: &str) -> &str {
    match status {
        "stopped" => "已停止",
        "starting" => "启动中",
        "running" => "运行中",
        "error" => "异常",
        "offline" => "离线",
        "online" => "已连接",
        "completed" => "已完成",
        "failed" => "失败",
        "cancelled" => "已取消",
        _ => status,
    }
}

pub fn status_color(pal: &Palette, status: &str) -> egui::Color32 {
    match status {
        "running" | "online" | "completed" => pal.green,
        "starting" => pal.yellow,
        "error" | "failed" => pal.coral,
        _ => pal.muted,
    }
}

pub fn tier_label(tier: &str) -> &'static str {
    match tier {
        "common" => "普通",
        "rare" => "稀有",
        "epic" => "史诗",
        "legendary" => "传说",
        _ => "普通",
    }
}

// ---- 主题配色：像素深海（深蓝）与简洁工作台（浅色）两套。 ----

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    /// 像素皮肤用直角、2px 描边和硬投影；简洁皮肤保持圆角与细描边。
    pub pixel: bool,
    pub bg: egui::Color32,
    pub panel: egui::Color32,
    pub card: egui::Color32,
    pub text: egui::Color32,
    pub muted: egui::Color32,
    pub accent: egui::Color32,
    pub accent_soft: egui::Color32,
    pub coral: egui::Color32,
    pub yellow: egui::Color32,
    pub green: egui::Color32,
    pub line: egui::Color32,
}

impl Palette {
    pub fn radius(&self, standard: u8) -> egui::CornerRadius {
        egui::CornerRadius::same(if self.pixel { 0 } else { standard })
    }

    pub fn border(&self) -> f32 {
        if self.pixel {
            2.0
        } else {
            1.0
        }
    }

    /// 像素皮肤硬投影（零模糊），简洁皮肤柔和阴影（现代层次感）。
    pub fn shadow(&self) -> egui::epaint::Shadow {
        if self.pixel {
            egui::epaint::Shadow {
                offset: [3, 3],
                blur: 0,
                spread: 0,
                color: egui::Color32::from_black_alpha(if self.dark { 130 } else { 55 }),
            }
        } else if self.dark {
            egui::epaint::Shadow {
                offset: [0, 4],
                blur: 14,
                spread: 0,
                color: egui::Color32::from_black_alpha(70),
            }
        } else {
            egui::epaint::Shadow {
                offset: [0, 3],
                blur: 10,
                spread: 0,
                color: egui::Color32::from_black_alpha(24),
            }
        }
    }
}

fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    // 直接对 gamma 字节插值；egui::Rgba 是线性空间，混完会整体变暗。
    let mix = |x: u8, y: u8| {
        (x as f32 + (y as f32 - x as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    egui::Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// 在明暗两套配色间按 t 插值，用于主题切换的平滑过渡。
pub fn blend_palette(from: Palette, to: Palette, t: f32) -> Palette {
    let t = t.clamp(0.0, 1.0);
    Palette {
        dark: to.dark,
        pixel: to.pixel,
        bg: lerp_color(from.bg, to.bg, t),
        panel: lerp_color(from.panel, to.panel, t),
        card: lerp_color(from.card, to.card, t),
        text: lerp_color(from.text, to.text, t),
        muted: lerp_color(from.muted, to.muted, t),
        accent: lerp_color(from.accent, to.accent, t),
        accent_soft: lerp_color(from.accent_soft, to.accent_soft, t),
        coral: lerp_color(from.coral, to.coral, t),
        yellow: lerp_color(from.yellow, to.yellow, t),
        green: lerp_color(from.green, to.green, t),
        line: lerp_color(from.line, to.line, t),
    }
}

pub fn palette(dark: bool, pixel: bool) -> Palette {
    match (dark, pixel) {
        (true, true) => Palette {
            dark,
            pixel,
            bg: egui::Color32::from_rgb(6, 23, 43),
            panel: egui::Color32::from_rgb(8, 30, 56),
            card: egui::Color32::from_rgb(11, 38, 69),
            text: egui::Color32::from_rgb(226, 240, 255),
            muted: egui::Color32::from_rgb(137, 166, 198),
            accent: egui::Color32::from_rgb(61, 135, 247),
            accent_soft: egui::Color32::from_rgb(21, 60, 110),
            coral: egui::Color32::from_rgb(255, 122, 108),
            yellow: egui::Color32::from_rgb(240, 196, 84),
            green: egui::Color32::from_rgb(82, 214, 170),
            line: egui::Color32::from_rgb(28, 62, 102),
        },
        (true, false) => Palette {
            dark,
            pixel,
            bg: egui::Color32::from_rgb(16, 24, 35),
            panel: egui::Color32::from_rgb(21, 30, 43),
            card: egui::Color32::from_rgb(26, 37, 52),
            text: egui::Color32::from_rgb(232, 238, 246),
            muted: egui::Color32::from_rgb(140, 153, 170),
            accent: egui::Color32::from_rgb(86, 143, 255),
            accent_soft: egui::Color32::from_rgb(35, 55, 86),
            coral: egui::Color32::from_rgb(235, 118, 106),
            yellow: egui::Color32::from_rgb(222, 184, 96),
            green: egui::Color32::from_rgb(96, 200, 164),
            line: egui::Color32::from_rgb(41, 53, 70),
        },
        (false, true) => Palette {
            dark,
            pixel,
            bg: egui::Color32::from_rgb(233, 242, 252),
            panel: egui::Color32::from_rgb(255, 255, 255),
            card: egui::Color32::from_rgb(255, 255, 255),
            text: egui::Color32::from_rgb(18, 43, 74),
            muted: egui::Color32::from_rgb(66, 92, 122),
            accent: egui::Color32::from_rgb(29, 105, 214),
            accent_soft: egui::Color32::from_rgb(219, 234, 253),
            coral: egui::Color32::from_rgb(206, 82, 68),
            yellow: egui::Color32::from_rgb(176, 128, 24),
            green: egui::Color32::from_rgb(26, 148, 108),
            line: egui::Color32::from_rgb(199, 219, 241),
        },
        (false, false) => Palette {
            dark,
            pixel,
            bg: egui::Color32::from_rgb(244, 247, 251),
            panel: egui::Color32::from_rgb(255, 255, 255),
            card: egui::Color32::from_rgb(255, 255, 255),
            text: egui::Color32::from_rgb(23, 34, 53),
            muted: egui::Color32::from_rgb(78, 93, 116),
            accent: egui::Color32::from_rgb(37, 99, 235),
            accent_soft: egui::Color32::from_rgb(226, 237, 252),
            coral: egui::Color32::from_rgb(206, 82, 68),
            yellow: egui::Color32::from_rgb(176, 128, 24),
            green: egui::Color32::from_rgb(26, 148, 108),
            line: egui::Color32::from_rgb(219, 228, 241),
        },
    }
}

pub fn apply_visuals(ctx: &egui::Context, pal: &Palette) {
    let theme = if pal.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(theme);
    let mut style = (*ctx.style_of(theme)).clone();
    style.spacing.button_padding = egui::vec2(11.0, 8.0);
    // 原版按钮最小高：像素 35 / 简洁 37；输入框小 38 高在其单行 helper 内覆盖。
    style.spacing.interact_size.y = if pal.pixel { 35.0 } else { 37.0 };
    if let Some(font) = style.text_styles.get_mut(&egui::TextStyle::Button) {
        font.size = 13.0;
    }
    for (text_style, font) in &mut style.text_styles {
        font.family = if *text_style == egui::TextStyle::Monospace {
            egui::FontFamily::Monospace
        } else if pal.pixel {
            egui::FontFamily::Name("pixel".into())
        } else {
            egui::FontFamily::Proportional
        };
    }
    ctx.set_style_of(theme, style);

    let mut visuals = if pal.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.text_edit_bg_color = Some(if pal.pixel {
        if pal.dark {
            egui::Color32::from_rgb(10, 35, 64)
        } else {
            egui::Color32::WHITE
        }
    } else if pal.dark {
        egui::Color32::from_rgb(23, 34, 50)
    } else {
        egui::Color32::WHITE
    });
    visuals.panel_fill = pal.bg;
    visuals.window_fill = pal.panel;
    visuals.extreme_bg_color = if pal.dark {
        egui::Color32::from_rgb(4, 16, 30)
    } else {
        egui::Color32::from_rgb(238, 243, 250)
    };
    visuals.faint_bg_color = pal.card;
    visuals.override_text_color = Some(pal.text);
    visuals.widgets.noninteractive.bg_fill = pal.card;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(pal.border(), pal.line);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, pal.text);
    visuals.widgets.inactive.bg_fill = pal.card;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(pal.border(), pal.line);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, pal.text);
    visuals.widgets.hovered.bg_fill = pal.accent_soft;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(pal.border(), pal.accent);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, pal.text);
    visuals.widgets.active.bg_fill = pal.accent_soft;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(pal.border(), pal.accent);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, pal.text);
    visuals.widgets.open = visuals.widgets.hovered;
    visuals.selection.bg_fill = pal.accent_soft;
    visuals.selection.stroke = egui::Stroke::new(if pal.pixel { 2.0 } else { 1.0 }, pal.accent);
    visuals.window_stroke = egui::Stroke::new(pal.border(), pal.line);
    visuals.window_corner_radius = pal.radius(14);
    visuals.menu_corner_radius = pal.radius(10);
    if pal.pixel {
        visuals.window_shadow = pal.shadow();
        visuals.popup_shadow = pal.shadow();
    }
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = pal.radius(6);
        // egui 按钮读取 weak_bg_fill，复选框等控件读取 bg_fill。
        widget.weak_bg_fill = widget.bg_fill;
    }
    ctx.set_visuals_of(theme, visuals);
}

// ---- 通用小部件 ----

/// 单行文本框：原版 `input` min-height 38px；返回 builder 以保留 hint/宽度等链式调用。
pub fn singleline(text: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).min_size(egui::vec2(0.0, 38.0))
}

/// 下拉框：原版 `select` min-height 38px；按钮高度在局部交互高度内对齐。
pub fn combo<R>(
    ui: &mut egui::Ui,
    combo: egui::ComboBox<'_>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    ui.scope(|ui| {
        ui.style_mut().spacing.interact_size.y = 38.0;
        combo.show_ui(ui, add)
    })
    .inner
}

pub fn heading(ui: &mut egui::Ui, pal: &Palette, eyebrow: &str, title: &str, subtitle: &str) {
    label(ui, egui::RichText::new(eyebrow).size(11.0).color(pal.muted));
    label(
        ui,
        egui::RichText::new(title)
            .size(27.0)
            .strong()
            .color(pal.text),
    );
    if !subtitle.is_empty() {
        label(
            ui,
            egui::RichText::new(subtitle).size(13.0).color(pal.muted),
        );
    }
    ui.add_space(6.0);
}

pub fn section(ui: &mut egui::Ui, pal: &Palette, title: &str, badge_text: Option<&str>) {
    ui.horizontal(|ui| {
        if pal.pixel {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, pal.accent);
        }
        label(
            ui,
            egui::RichText::new(title)
                .size(16.0)
                .strong()
                .color(pal.text),
        );
        if let Some(text) = badge_text {
            badge(ui, pal, text, Tone::Neutral);
        }
    });
    ui.add_space(4.0);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Coral,
    Yellow,
    Green,
    Info,
    Success,
    Error,
}

pub fn tone_color(pal: &Palette, tone: Tone) -> egui::Color32 {
    match tone {
        Tone::Neutral => pal.muted,
        Tone::Accent => pal.accent,
        Tone::Coral => pal.coral,
        Tone::Yellow => pal.yellow,
        Tone::Green | Tone::Success => pal.green,
        Tone::Info => pal.accent,
        Tone::Error => pal.coral,
    }
}

pub fn badge(ui: &mut egui::Ui, pal: &Palette, text: &str, tone: Tone) {
    badge_response(ui, pal, text, tone);
}

fn badge_response(ui: &mut egui::Ui, pal: &Palette, text: &str, tone: Tone) -> egui::Response {
    let color = tone_color(pal, tone);
    let bg = color.gamma_multiply(0.10);
    egui::Frame::new()
        .fill(bg)
        .stroke(egui::Stroke::new(pal.border(), color.gamma_multiply(0.30)))
        .corner_radius(pal.radius(4))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.spacing_mut().interact_size.y = 16.0;
            ui.set_min_height(16.0);
            label(ui, egui::RichText::new(text).size(11.0).color(color));
        })
        .response
}

pub fn status_chip(ui: &mut egui::Ui, pal: &Palette, status: &str) {
    let color = status_color(pal, status);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, color);
        label(
            ui,
            egui::RichText::new(status_label(status))
                .size(11.5)
                .color(color),
        );
    });
}

/// 复选框：原版 13px 方框、21px 行高；交互最小高度在调用点压回紧凑行高。
pub fn check(
    ui: &mut egui::Ui,
    checked: &mut bool,
    text: impl Into<egui::WidgetText>,
) -> egui::Response {
    ui.scope(|ui| {
        ui.style_mut().spacing.interact_size.y = 21.0;
        ui.checkbox(checked, text)
    })
    .inner
}

/// 36×21 开关，对应原版 `.switch`；键盘空格可切换，role 为 Switch。
pub fn switch(ui: &mut egui::Ui, pal: &Palette, checked: &mut bool) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(egui::vec2(36.0, 21.0), egui::Sense::click());
    let toggle = response.clicked()
        || (response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Space)));
    if toggle {
        *checked = !*checked;
        response.mark_changed();
    }
    let knob = egui::Rect::from_center_size(
        egui::pos2(
            if *checked {
                rect.right() - 10.5
            } else {
                rect.left() + 10.5
            },
            rect.center().y,
        ),
        egui::vec2(13.0, 13.0),
    );
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(10),
        if *checked { pal.accent } else { pal.line },
        egui::Stroke::new(pal.border(), if *checked { pal.accent } else { pal.line }),
        egui::StrokeKind::Inside,
    );
    painter.circle_filled(knob.center(), 6.5, pal.panel);
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            egui::CornerRadius::same(10),
            egui::Stroke::new(pal.border(), pal.accent),
            egui::StrokeKind::Outside,
        );
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Switch, ui.is_enabled(), *checked, "")
    });
    response
}

fn button_response(
    ui: &mut egui::Ui,
    pal: &Palette,
    content_size: egui::Vec2,
    fill: egui::Color32,
    stroke: egui::Stroke,
    text_color: egui::Color32,
    corner: egui::CornerRadius,
) -> egui::Response {
    ui.scope(|ui| {
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = fill;
        widgets.inactive.bg_stroke = stroke;
        widgets.inactive.fg_stroke = egui::Stroke::new(1.0, text_color);
        widgets.hovered.bg_fill = if fill == egui::Color32::TRANSPARENT {
            pal.accent_soft
        } else {
            lerp_color(fill, egui::Color32::WHITE, 0.15)
        };
        widgets.hovered.bg_stroke = egui::Stroke::new(stroke.width, stroke.color);
        widgets.hovered.fg_stroke = egui::Stroke::new(1.0, text_color);
        widgets.active.bg_fill = fill;
        widgets.active.bg_stroke = stroke;
        widgets.active.fg_stroke = egui::Stroke::new(1.0, text_color);
        widgets.noninteractive.weak_bg_fill = fill;
        widgets.noninteractive.bg_stroke = stroke;
        widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, text_color);
        for widget in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            widget.weak_bg_fill = widget.bg_fill;
        }
        ui.add(
            egui::Button::new(egui::RichText::new(" "))
                .small()
                .corner_radius(corner)
                .min_size(egui::vec2(content_size.x, button_min_height(corner))),
        )
    })
    .inner
}

fn styled_button(
    ui: &mut egui::Ui,
    pal: &Palette,
    text: &str,
    fill: egui::Color32,
    stroke: egui::Stroke,
    text_color: egui::Color32,
    corner: egui::CornerRadius,
) -> egui::Response {
    let font = egui::FontId::new(
        13.0,
        if pal.pixel {
            egui::FontFamily::Name("pixel".into())
        } else {
            egui::FontFamily::Proportional
        },
    );
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, text_color);
    // 水平留白，避免文字紧贴按钮边缘；垂直由按钮最小高撑起、文字 center 居中。
    let pad_x = 14.0;
    let response = button_response(
        ui,
        pal,
        galley.size() + egui::vec2(pad_x * 2.0, 0.0),
        fill,
        stroke,
        text_color,
        corner,
    );
    let pos = response.rect.center() - galley.size() * 0.5;
    ui.painter().galley(pos, galley, text_color);
    response
}

fn button_min_height(corner: egui::CornerRadius) -> f32 {
    if corner == egui::CornerRadius::ZERO {
        35.0
    } else {
        37.0
    }
}

pub fn primary_button(ui: &mut egui::Ui, pal: &Palette, text: &str) -> egui::Response {
    styled_button(
        ui,
        pal,
        text,
        pal.accent,
        if pal.pixel {
            egui::Stroke::new(2.0, pal.text)
        } else {
            egui::Stroke::NONE
        },
        egui::Color32::WHITE,
        pal.radius(6),
    )
}

pub fn ghost_button(ui: &mut egui::Ui, pal: &Palette, text: &str) -> egui::Response {
    styled_button(
        ui,
        pal,
        text,
        egui::Color32::TRANSPARENT,
        egui::Stroke::new(pal.border(), pal.line),
        pal.text,
        pal.radius(6),
    )
}

pub fn danger_button(ui: &mut egui::Ui, pal: &Palette, text: &str) -> egui::Response {
    styled_button(
        ui,
        pal,
        text,
        pal.coral,
        egui::Stroke::new(pal.border(), pal.coral),
        egui::Color32::WHITE,
        pal.radius(6),
    )
}

/// egui 0.37 移除了 SelectableLabel，用无边框的 selectable Button 保持原样。
pub struct SelectableLabel {
    selected: bool,
    text: egui::RichText,
}

impl SelectableLabel {
    pub fn new(selected: bool, text: egui::RichText) -> Self {
        Self { selected, text }
    }
}

impl egui::Widget for SelectableLabel {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        ui.add(egui::Button::selectable(self.selected, self.text).frame(false))
    }
}

pub fn card(
    ui: &mut egui::Ui,
    pal: &Palette,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::InnerResponse<()> {
    egui::Frame::new()
        .fill(pal.card)
        .stroke(egui::Stroke::new(pal.border(), pal.line))
        .corner_radius(pal.radius(6))
        .shadow(pal.shadow())
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        })
}

/// 设置页等处的薄面板：card 填充、8 圆角、12 内边距（与原版设置分区一致）。
pub fn panel(
    ui: &mut egui::Ui,
    pal: &Palette,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::InnerResponse<()> {
    egui::Frame::new()
        .fill(pal.card)
        .stroke(egui::Stroke::new(pal.border(), pal.line))
        .corner_radius(pal.radius(8))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        })
}

/// 列表行卡片：card 填充、10 圆角、12 内边距（与 card/panel 一致）。
pub fn row_card(
    ui: &mut egui::Ui,
    pal: &Palette,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::InnerResponse<()> {
    egui::Frame::new()
        .fill(pal.card)
        .stroke(egui::Stroke::new(pal.border(), pal.line))
        .corner_radius(pal.radius(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        })
}

pub fn empty(ui: &mut egui::Ui, pal: &Palette, title: &str, desc: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(18.0);
        label(
            ui,
            egui::RichText::new(title)
                .size(14.0)
                .strong()
                .color(pal.text),
        );
        if !desc.is_empty() {
            label(ui, egui::RichText::new(desc).size(12.0).color(pal.muted));
        }
        ui.add_space(18.0);
    });
}

pub fn kv(ui: &mut egui::Ui, pal: &Palette, key: &str, value: &str) {
    label(ui, egui::RichText::new(key).size(11.5).color(pal.muted));
    label(
        ui,
        egui::RichText::new(value)
            .size(12.5)
            .color(pal.text)
            .monospace(),
    );
}

#[derive(Default)]
struct LabelCopy {
    menu_selection: Option<egui::text_selection::LabelSelectionState>,
    requested_text: Option<String>,
    fallback_text: Option<String>,
}

impl egui::Plugin for LabelCopy {
    fn debug_name(&self) -> &'static str {
        "LabelCopy"
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        let Some(text) = self.requested_text.take() else {
            return;
        };
        if let Some(selection) = self.menu_selection.take() {
            *ctx.plugin::<egui::text_selection::LabelSelectionState>()
                .lock() = selection;
            input.events.push(egui::Event::Copy);
        }
        self.fallback_text = Some(text);
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        if let Some(text) = self.fallback_text.take() {
            let commands = &mut output.platform_output.commands;
            if !commands
                .iter()
                .any(|cmd| matches!(cmd, egui::OutputCommand::CopyText(_)))
            {
                commands.push(egui::OutputCommand::CopyText(text));
            }
        }
    }
}

/// 右键复制当前选区，无选区时复制整段。
pub fn label(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) -> egui::Response {
    use egui::text_selection::LabelSelectionState;

    let label = egui::Label::new(text).selectable(true);
    let value = label.text().to_owned();
    let secondary_only = ui.input(|input| {
        let pointer = &input.pointer;
        (pointer.button_down(egui::PointerButton::Secondary) || pointer.secondary_pressed())
            && !pointer.button_down(egui::PointerButton::Primary)
            && !pointer.primary_pressed()
    });
    let response = if secondary_only {
        let (pos, galley, response) = label.layout_in_ui(ui);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), galley.text())
        });
        if ui.is_rect_visible(response.rect) {
            // egui 0.37 treats any button press as the start of a selection.
            let mut selection_response = response.clone();
            selection_response.flags.remove(
                egui::response::Flags::CONTAINS_POINTER
                    | egui::response::Flags::IS_POINTER_BUTTON_DOWN_ON,
            );
            let color = ui.visuals().text_color();
            let underline = if response.has_focus() || response.highlighted() {
                egui::Stroke::new(1.0, color)
            } else {
                egui::Stroke::NONE
            };
            LabelSelectionState::label_text_selection(
                ui,
                &selection_response,
                pos,
                galley,
                color,
                underline,
            );
        }
        response
    } else {
        ui.add(label)
    };
    if response.secondary_clicked() {
        let selection = ui.ctx().plugin::<LabelSelectionState>();
        let selection = selection.lock();
        let snapshot = selection.has_selection().then(|| selection.clone());
        ui.ctx().add_plugin(LabelCopy::default());
        ui.ctx().plugin::<LabelCopy>().lock().menu_selection = snapshot;
    }
    response.context_menu(|ui| {
        if ui.button("复制").clicked() {
            // The menu click can clear the live selection before egui handles Copy.
            ui.ctx().plugin::<LabelCopy>().lock().requested_text = Some(value);
            ui.ctx().request_repaint();
            ui.close();
        }
    });
    response
}

pub fn code(ui: &mut egui::Ui, pal: &Palette, value: &str) {
    label(
        ui,
        egui::RichText::new(value)
            .size(11.5)
            .color(pal.muted)
            .monospace(),
    );
}

pub fn copyable(ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32) -> egui::Response {
    label(ui, egui::RichText::new(text).size(size).color(color))
}

pub fn progress(ui: &mut egui::Ui, pal: &Palette, fraction: f32, width: f32) {
    // 细条进度条：默认 ~37px 高的原版胶囊在卡片里太笨重，改贴合内容的细条。
    ui.add(
        egui::ProgressBar::new(fraction.clamp(0.0, 1.0))
            .desired_width(width)
            .desired_height(if pal.pixel { 10.0 } else { 6.0 })
            .fill(pal.accent)
            .corner_radius(pal.radius(6)),
    );
}

pub fn task_row(ui: &mut egui::Ui, pal: &Palette, task: &Value, app: &mut App) {
    let status = s(task, "status");
    let color = status_color(pal, status);
    let id = s(task, "id").to_string();
    egui::Frame::new()
        .fill(pal.card)
        .stroke(egui::Stroke::new(pal.border(), pal.line))
        .corner_radius(pal.radius(8))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                label(
                    ui,
                    egui::RichText::new(format!("● {}", status_label(status)))
                        .size(11.0)
                        .color(color),
                );
                label(
                    ui,
                    egui::RichText::new(s(task, "label"))
                        .size(13.0)
                        .strong()
                        .color(pal.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    label(
                        ui,
                        egui::RichText::new(date_time(s(task, "timestamp")))
                            .size(10.5)
                            .color(pal.muted),
                    );
                });
            });
            let message = s(task, "message");
            if !message.is_empty() {
                // 失败任务可能带回整段进程日志，卡片里只留开头，完整内容在控制台。
                let mut clipped: String = message.chars().take(320).collect();
                if message.chars().count() > 320 {
                    clipped.push('…');
                }
                copyable(ui, &clipped, 11.5, pal.muted);
            }
            if status == "running" {
                if let Some(p) = task.get("progress").and_then(Value::as_f64) {
                    let frac = if p <= 1.0 { p } else { p / 100.0 };
                    progress(ui, pal, frac as f32, ui.available_width());
                } else {
                    ui.spinner();
                }
                ui.horizontal(|ui| {
                    label(
                        ui,
                        egui::RichText::new("该操作可能仍在占用进程。")
                            .size(10.0)
                            .color(pal.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("强行终止").clicked() {
                            app.run("kill_task", json!({ "id": id }), "强制终止任务");
                        }
                    });
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_click_preserves_and_copies_label_selection() {
        const TEXT: &str = "prefix SELECTED suffix";
        for kind in ["label", "code", "copyable", "multiple labels"] {
            for select in [true, false] {
                let ctx = egui::Context::default();
                let frame =
                    |events| {
                        let output = ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    egui::vec2(400.0, 200.0),
                                )),
                                events,
                                ..Default::default()
                            },
                            |ui| match kind {
                                "code" => code(ui, &palette(true, false), TEXT),
                                "copyable" => {
                                    copyable(ui, TEXT, 13.0, egui::Color32::WHITE);
                                }
                                "multiple labels" => {
                                    label(ui, "prefix ");
                                    label(ui, "SELECTED");
                                    label(ui, " suffix");
                                }
                                _ => {
                                    label(ui, TEXT);
                                }
                            },
                        );
                        let mut rects = Vec::new();
                        let mut menu = None;
                        for shape in &output.shapes {
                            if let egui::Shape::Text(text) = &shape.shape {
                                if text.galley.text() == "复制" {
                                    menu = Some(text.pos + text.galley.rect.center().to_vec2());
                                } else {
                                    rects.push(text.galley.rect.translate(text.pos.to_vec2()));
                                }
                            }
                        }
                        let copied =
                            output.platform_output.commands.iter().find_map(
                                |command| match command {
                                    egui::OutputCommand::CopyText(text) => Some(text.clone()),
                                    _ => None,
                                },
                            );
                        output.drop_without_applying_deltas();
                        (rects, menu, copied)
                    };
                let button = |pos, button, pressed| egui::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                let primary = egui::PointerButton::Primary;
                let secondary = egui::PointerButton::Secondary;
                let (rects, _, _) = frame(vec![]);
                let first = rects[0];
                let last = *rects.last().unwrap();
                let start = egui::pos2(first.left() + first.width() * 0.30, first.center().y);
                let end = egui::pos2(last.left() + last.width() * 0.70, last.center().y);
                let selected = if select {
                    frame(vec![
                        egui::Event::PointerMoved(start),
                        button(start, primary, true),
                    ]);
                    frame(vec![egui::Event::PointerMoved(end)]);
                    frame(vec![button(end, primary, false)]);
                    let (_, _, selected) = frame(vec![egui::Event::Copy]);
                    let selected = selected.expect("drag should select text");
                    assert!(selected.contains("SELECTED") && selected != TEXT, "{kind}");
                    if kind == "multiple labels" {
                        assert!(selected.lines().count() > 1);
                    }
                    Some(selected)
                } else {
                    None
                };
                let right = if kind == "multiple labels" {
                    rects[1].center()
                } else {
                    start.lerp(end, 0.5)
                };
                let (_, _, copied) = frame(vec![
                    egui::Event::PointerMoved(right),
                    button(right, secondary, true),
                ]);
                assert_eq!(
                    copied, None,
                    "opening a menu must leave the clipboard alone"
                );
                if let Some(selected) = &selected {
                    let (_, _, copied) = frame(vec![egui::Event::Copy]);
                    assert_eq!(copied.as_deref(), Some(selected.as_str()), "{kind}");
                }
                frame(vec![button(right, secondary, false)]);
                let (_, menu, _) = frame(vec![]);
                let menu = menu.expect("right-click should open the copy menu");
                frame(vec![
                    egui::Event::PointerMoved(menu),
                    button(menu, primary, true),
                ]);
                let (_, _, copied_on_click) = frame(vec![button(menu, primary, false)]);
                let (_, _, copied_after_click) = frame(vec![]);
                let expected = selected.unwrap_or_else(|| {
                    if kind == "multiple labels" {
                        "SELECTED"
                    } else {
                        TEXT
                    }
                    .to_owned()
                });
                assert_eq!(
                    copied_on_click.or(copied_after_click),
                    Some(expected),
                    "{kind}"
                );
            }
        }
    }

    #[test]
    fn skin_palette_changes_visible_geometry() {
        let pixel = palette(true, true);
        let standard = palette(true, false);

        assert_ne!(pixel.bg, standard.bg);
        assert_eq!(pixel.radius(8), egui::CornerRadius::same(0));
        assert_eq!(standard.radius(8), egui::CornerRadius::same(8));
        assert_eq!(pixel.border(), 2.0);
        assert_eq!(standard.border(), 1.0);
        assert!(pixel.shadow().blur == 0, "pixel keeps hard shadow");
        assert!(standard.shadow().blur > 0, "standard gets soft shadow");
    }

    #[test]
    fn theme_switch_icons_paint_without_panicking() {
        let ctx = egui::Context::default();
        let mut painted = 0u32;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(200.0, 60.0),
                )),
                ..Default::default()
            },
            |ui| {
                let colors = [egui::Color32::WHITE, egui::Color32::BLACK];
                for icon in [Icon::Sun, Icon::Moon, Icon::SkinPixel, Icon::SkinStandard] {
                    for color in colors {
                        paint_icon(ui.painter(), egui::Pos2::new(16.0, 16.0), 18.0, icon, color);
                        painted += 1;
                    }
                }
            },
        );
        output.drop_without_applying_deltas();
        assert_eq!(painted, 8);
    }

    #[test]
    fn panel_and_card_render_with_expected_geometry() {
        let cx = egui::Context::default();
        let mut row_h = 0.0;
        let mut panel_h = 0.0;
        let mut card_h = 0.0;
        let output = cx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 200.0),
                )),
                ..Default::default()
            },
            |ui| {
                let pal = palette(true, false);
                apply_visuals(ui.ctx(), &pal);
                let top = ui.cursor().top();
                panel(ui, &pal, |ui| {
                    label(ui, "panel");
                });
                panel_h = ui.cursor().top() - top;
                let top = ui.cursor().top();
                card(ui, &pal, |ui| {
                    label(ui, "card");
                });
                card_h = ui.cursor().top() - top;
                let top = ui.cursor().top();
                row_card(ui, &pal, |ui| {
                    label(ui, "row");
                });
                row_h = ui.cursor().top() - top;
            },
        );
        output.drop_without_applying_deltas();
        // card 带柔和阴影，panel/row_card 是普通卡片：三者高度都应在合理区间且 card≥panel。
        assert!(
            card_h >= panel_h,
            "card adds shadow so should not be shorter"
        );
        assert!(
            (row_h - panel_h).abs() < 8.0,
            "row card height {row_h} ~ panel height {panel_h}"
        );
    }

    #[test]
    fn pixel_skin_uses_pixel_type_except_for_monospace_text() {
        let ctx = egui::Context::default();
        apply_visuals(&ctx, &palette(true, true));
        let style = ctx.style_of(egui::Theme::Dark);

        assert_eq!(style.spacing.button_padding, egui::vec2(11.0, 8.0));
        assert_eq!(style.spacing.interact_size.y, 35.0);
        assert_eq!(style.text_styles[&egui::TextStyle::Button].size, 13.0);

        for (text_style, font) in &style.text_styles {
            if *text_style == egui::TextStyle::Monospace {
                assert_eq!(font.family, egui::FontFamily::Monospace);
            } else {
                assert_eq!(font.family, egui::FontFamily::Name("pixel".into()));
            }
        }

        apply_visuals(&ctx, &palette(true, false));
        let style = ctx.style_of(egui::Theme::Dark);
        assert!(style.text_styles.values().all(|font| {
            font.family == egui::FontFamily::Proportional
                || font.family == egui::FontFamily::Monospace
        }));
    }

    #[test]
    fn button_minimum_height_matches_skin_css() {
        assert_eq!(button_min_height(egui::CornerRadius::ZERO), 35.0);
        assert_eq!(button_min_height(egui::CornerRadius::same(10)), 37.0);
    }

    #[test]
    fn button_frames_use_palette_weak_backgrounds() {
        let ctx = egui::Context::default();
        for (dark, pixel) in [(false, false), (false, true), (true, false), (true, true)] {
            let pal = palette(dark, pixel);
            apply_visuals(&ctx, &pal);
            let theme = if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            };
            let widgets = &ctx.style_of(theme).visuals.widgets;
            assert_eq!(ctx.theme(), theme);
            assert_eq!(widgets.noninteractive.weak_bg_fill, pal.card);
            assert_eq!(widgets.inactive.weak_bg_fill, pal.card);
            assert_eq!(widgets.hovered.weak_bg_fill, pal.accent_soft);
            assert_eq!(widgets.active.weak_bg_fill, pal.accent_soft);
            assert_eq!(widgets.active.fg_stroke.color, pal.text);
            assert_eq!(widgets.open.weak_bg_fill, pal.accent_soft);
        }
    }

    #[test]
    fn rendered_buttons_keep_their_fills_when_disabled() {
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        fonts.families.insert(
            egui::FontFamily::Name("pixel".into()),
            fonts.families[&egui::FontFamily::Proportional].clone(),
        );
        ctx.set_fonts(fonts);
        for (dark, pixel) in [(false, false), (false, true), (true, false), (true, true)] {
            let pal = palette(dark, pixel);
            apply_visuals(&ctx, &pal);
            for enabled in [true, false] {
                let mut buttons = Vec::new();
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(400.0, 400.0),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        buttons.clear();
                        ui.add_enabled_ui(enabled, |ui| {
                            for (response, fill) in [
                                (ui.button("Native"), pal.card),
                                (ghost_button(ui, &pal, "Browse"), egui::Color32::TRANSPARENT),
                                (primary_button(ui, &pal, "Create"), pal.accent),
                                (danger_button(ui, &pal, "Remove"), pal.coral),
                                (primary_icon_button(ui, &pal, Icon::Plus, "New"), pal.accent),
                            ] {
                                assert_eq!(response.enabled(), enabled);
                                buttons.push((response.rect, fill));
                            }
                        });
                    },
                );
                output.textures_delta.clear();
                for (rect, fill) in buttons {
                    let painted = output.shapes.iter().find_map(|shape| match &shape.shape {
                        egui::Shape::Rect(shape) if shape.rect.contains(rect.center()) => {
                            Some(shape.fill)
                        }
                        _ => None,
                    });
                    assert_eq!(
                        painted,
                        Some(fill.gamma_multiply(if enabled { 1.0 } else { 0.5 })),
                        "dark={dark}, pixel={pixel}, enabled={enabled}, rect={rect:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn text_edit_background_matches_skin_and_theme() {
        let ctx = egui::Context::default();
        for (dark, pixel, expected) in [
            (true, true, egui::Color32::from_rgb(10, 35, 64)),
            (false, true, egui::Color32::WHITE),
            (true, false, egui::Color32::from_rgb(23, 34, 50)),
            (false, false, egui::Color32::WHITE),
        ] {
            apply_visuals(&ctx, &palette(dark, pixel));
            let theme = if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            };
            assert_eq!(ctx.style_of(theme).visuals.text_edit_bg_color(), expected);
        }
    }

    #[test]
    fn light_theme_muted_text_keeps_wcag_contrast() {
        // 浅色下次要文字（muted）相对卡片/背景的对比度须 ≥ 4.5:1（WCAG AA），
        // 否则在浅色屏幕上看不清。回归：曾把浅色 muted 调制 (78,93,116)。
        fn lum(c: egui::Color32) -> f32 {
            let f = |v: u8| {
                let s = v as f32 / 255.0;
                if s <= 0.03928 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
        }
        let contrast = |a: egui::Color32, b: egui::Color32| {
            let (l1, l2) = (lum(a), lum(b));
            let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
            (hi + 0.05) / (lo + 0.05)
        };
        for pixel in [false, true] {
            let pal = palette(false, pixel);
            // muted 文字落在面板(#fff)和卡片(#fff)上，取较差的背景比对。
            for bg in [pal.panel, pal.card, pal.bg] {
                let ratio = contrast(pal.muted, bg);
                assert!(
                    ratio >= 4.5,
                    "light skin muted on {:?} too faint: {ratio:.2} (pixel={pixel})",
                    bg
                );
            }
        }
    }

    #[test]
    fn light_theme_panels_and_nav_render_without_overflow() {
        // 浅色（standard, light）下：设置页控件集（panel/row_card/slider/singleline/check/switch）
        // 布局几何应正常且不 panic、不溢出视口。
        let ctx = egui::Context::default();
        let pal = palette(false, false);
        apply_visuals(&ctx, &pal);
        let mut max_right = 0.0f32;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(720.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                let pal2 = pal;
                heading(
                    ui,
                    &pal2,
                    "SYSTEM / PREFERENCES",
                    "偏好设置.",
                    "舒服的界面。",
                );
                panel(ui, &pal2, |ui| {
                    label(ui, "设置面板");
                    let mut text = String::from("input");
                    ui.add(singleline(&mut text));
                    let mut on = true;
                    check(ui, &mut on, "开");
                    switch(ui, &pal2, &mut on);
                });
                row_card(ui, &pal2, |ui| {
                    label(ui, "行卡片");
                });
                ui.add(egui::Slider::new(&mut 0.5f32, 0.5..=2.0));
                max_right = ui.min_rect().right();
                // 导航项模拟：选中强调条 + 单行文本，直接复用 paint_icon。
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(196.0, 40.0), egui::Sense::click());
                paint_icon(
                    ui.painter(),
                    egui::pos2(rect.left() + 26.0, rect.center().y),
                    16.0,
                    Icon::Overview,
                    pal.accent,
                );
                max_right = max_right.max(rect.right());
            },
        );
        output.drop_without_applying_deltas();
        assert!(
            max_right <= 720.0 + 1.0,
            "light theme layout must stay inside viewport, got right edge {max_right}"
        );
    }

    #[test]
    fn light_theme_visuals_land_on_light_palette() {
        // 无真实窗口时，用无头 Context 断言浅色主题下 apply_visuals 的配色落位。
        let ctx = egui::Context::default();
        let pal = palette(false, false); // light, standard
        assert!(!pal.dark && !pal.pixel);
        apply_visuals(&ctx, &pal);
        let style = ctx.style_of(egui::Theme::Light);
        let visuals = &style.visuals;
        // 面板/内容底色应是浅色，且输入框为白色（标准浅色主题）。
        assert_eq!(visuals.panel_fill, pal.bg);
        assert_eq!(visuals.window_fill, pal.panel);
        assert_eq!(visuals.text_edit_bg_color(), egui::Color32::WHITE);
        // 控件交互圆角：浅色标准皮肤应有非零圆角（现代化观感）。
        assert!(
            visuals.widgets.inactive.corner_radius != egui::CornerRadius::ZERO,
            "light standard skin should keep rounded interact widgets"
        );
        // 选择/强调色落在浅色 accent_soft。
        assert_eq!(visuals.selection.bg_fill, pal.accent_soft);
    }

    #[test]
    fn rendered_standard_button_and_badge_match_css_heights() {
        let ctx = egui::Context::default();
        apply_visuals(&ctx, &palette(true, false));
        let mut button_height = 0.0;
        let mut badge_height = 0.0;
        let mut side_padding = 0.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(600.0, 400.0),
            )),
            ..Default::default()
        };
        let pal = palette(true, false);
        let output = ctx.run_ui(input, |ui| {
            let r = primary_button(ui, &pal, "Apply");
            button_height = r.rect.height();
            // 用与自绘按钮同源的布局量取文字真实宽度。
            let galley = ui.painter().layout_no_wrap(
                "Apply".to_owned(),
                egui::FontId::proportional(13.0),
                pal.text,
            );
            side_padding = (r.rect.width() - galley.size().x) * 0.5;
            badge_height = badge_response(ui, &pal, "Ready", Tone::Accent)
                .rect
                .height();
        });
        output.drop_without_applying_deltas();
        assert_eq!(button_height, 37.0);
        assert_eq!(badge_height, 22.0);
        // 水平留白：单侧 padding ≥ 8px，文字不贴左右边缘。
        assert!(
            side_padding >= 8.0,
            "self-drawn buttons need horizontal padding, got {side_padding:.1}px/side"
        );
    }

    #[test]
    fn self_drawn_buttons_keep_horizontal_gap_for_icon_and_padding() {
        let ctx = egui::Context::default();
        apply_visuals(&ctx, &palette(false, false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(700.0, 400.0),
            )),
            ..Default::default()
        };
        let pal = palette(false, false); // 浅色简洁：自绘按钮文字在浅色下也应有边距
        let output = ctx.run_ui(input, |ui| {
            for (i, (label, h)) in [("新建实例", 0.0f32), ("浏览插件  →", 0.0), ("保存", 0.0)]
                .into_iter()
                .enumerate()
            {
                let (b, _) = if i == 0 {
                    (
                        primary_icon_button(ui, &pal, Icon::Plus, label)
                            .rect
                            .width(),
                        0.0,
                    )
                } else if i == 1 {
                    (ghost_button(ui, &pal, label).rect.width(), 0.0)
                } else {
                    (primary_button(ui, &pal, label).rect.width(), 0.0)
                };
                let _ = h;
                let galley_w = ui
                    .painter()
                    .layout_no_wrap(label.to_owned(), egui::FontId::proportional(13.0), pal.text)
                    .size()
                    .x;
                // 含图标按钮文字并非唯一内容；此处校验最小可读 padding 仍存在。
                assert!(
                    b >= galley_w + 16.0,
                    "button '{label}' too tight ({b}px vs text {galley_w:.0}px)"
                );
            }
        });
        output.drop_without_applying_deltas();
    }

    #[test]
    fn default_controls_match_reference_minimum_heights() {
        let ctx = egui::Context::default();
        let pixel = palette(true, true);
        let mut input = String::new();
        let mut checked = false;
        let (mut field, mut select, mut checkbox, mut pixel_button, mut switch_h) =
            (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut switched = false;
        apply_visuals(&ctx, &pixel);
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 400.0),
                )),
                ..Default::default()
            },
            |ui| {
                field = ui.add(singleline(&mut input)).rect.height();
                select = combo(
                    ui,
                    egui::ComboBox::from_id_salt("control-height").selected_text("All"),
                    |_| {},
                )
                .response
                .rect
                .height();
                checkbox = check(ui, &mut checked, "Check").rect.height();
                switch_h = switch(ui, &pixel, &mut switched).rect.height();
                pixel_button = ghost_button(ui, &palette(true, true), "Pixel")
                    .rect
                    .height();
            },
        );
        output.drop_without_applying_deltas();

        apply_visuals(&ctx, &palette(true, false));
        let mut standard_button = 0.0;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 400.0),
                )),
                ..Default::default()
            },
            |ui| {
                standard_button = ghost_button(ui, &palette(true, false), "Standard")
                    .rect
                    .height()
            },
        );
        output.drop_without_applying_deltas();

        assert_eq!(pixel_button, 35.0, "pixel button: {pixel_button}");
        assert_eq!(standard_button, 37.0, "standard button: {standard_button}");
        assert_eq!(checkbox, 21.0, "checkbox row: {checkbox}");
        assert_eq!(switch_h, 21.0, "switch: {switch_h}");
        assert_eq!(field, 38.0, "text field: {field}");
        assert_eq!(select, 38.0, "select: {select}");
    }
}
