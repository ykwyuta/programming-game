//! しわけゲームの え: にもつ、いきさき、そら、タイトル

use super::engine::{Game, Parcel, Tint};
use crate::theme::INK;
use crate::workshop::WorkshopArt;
use eframe::egui::{
    self, Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2,
    pos2, vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Goods {
    Boxes,
    Fruit,
    Animals,
}

impl Goods {
    pub const ALL: [Self; 3] = [Self::Boxes, Self::Fruit, Self::Animals];

    pub fn label(self) -> &'static str {
        match self {
            Self::Boxes => "はこ",
            Self::Fruit => "くだもの",
            Self::Animals => "どうぶつ",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Place {
    Boats,
    Houses,
}

impl Place {
    pub const ALL: [Self; 2] = [Self::Boats, Self::Houses];

    pub fn label(self) -> &'static str {
        match self {
            Self::Boats => "ふね",
            Self::Houses => "おうち",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Sky {
    Day,
    Sunset,
    Night,
}

impl Sky {
    pub const ALL: [Self; 3] = [Self::Day, Self::Sunset, Self::Night];

    pub fn label(self) -> &'static str {
        match self {
            Self::Day => "あおぞら",
            Self::Sunset => "ゆうやけ",
            Self::Night => "よる",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Look {
    pub goods: Goods,
    pub place: Place,
    pub sky: Sky,
}

pub(super) fn ink_on(fill: Color32) -> Color32 {
    if fill.r() > 190 && fill.g() > 170 {
        INK
    } else {
        Color32::WHITE
    }
}

/// おもい にもつは おおきく、かるい にもつは ちいさく かく
pub(super) fn draw_goods(
    painter: &Painter,
    center: Pos2,
    size: f32,
    parcel: Parcel,
    goods: Goods,
    weighs: bool,
    opacity: f32,
) {
    let side = if weighs && !parcel.heavy {
        size * 0.76
    } else {
        size
    };
    let fill = parcel.tint.color();
    let fade = |color: Color32| color.gamma_multiply(opacity);
    let line = Stroke::new(2.0, fade(INK));
    let at = |x: f32, y: f32| center + vec2(x, y) * side;
    match goods {
        Goods::Boxes => {
            let rect = Rect::from_center_size(center, Vec2::splat(side));
            painter.rect(rect, side * 0.14, fade(fill), line, StrokeKind::Inside);
            painter.rect_filled(
                Rect::from_min_size(at(-0.08, -0.46), vec2(0.16, 0.24) * side),
                1.0,
                fade(Color32::from_white_alpha(180)),
            );
        }
        Goods::Fruit => {
            let leaf = fade(Color32::from_rgb(70, 130, 60));
            painter.line_segment(
                [at(0.0, -0.3), at(0.05, -0.5)],
                Stroke::new(3.0, line.color),
            );
            painter.add(Shape::convex_polygon(
                vec![
                    at(0.05, -0.38),
                    at(0.22, -0.5),
                    at(0.32, -0.38),
                    at(0.18, -0.32),
                ],
                leaf,
                Stroke::NONE,
            ));
            match parcel.tint {
                // ぶどう
                Tint::Blue => {
                    for (x, y) in [
                        (-0.26, -0.16),
                        (0.0, -0.18),
                        (0.26, -0.16),
                        (-0.14, 0.08),
                        (0.14, 0.08),
                        (0.0, 0.3),
                    ] {
                        painter.circle(at(x, y), side * 0.17, fade(fill), line);
                    }
                }
                // レモン
                Tint::Yellow => {
                    painter.add(egui::epaint::EllipseShape {
                        center: at(0.0, 0.07),
                        radius: vec2(0.46, 0.34) * side,
                        fill: fade(fill),
                        stroke: line,
                    });
                }
                // りんごと メロン
                _ => {
                    painter.circle(at(0.0, 0.07), side * 0.4, fade(fill), line);
                    if parcel.tint == Tint::Green {
                        let net = Stroke::new(1.5, fade(Color32::from_rgb(190, 225, 170)));
                        for x in [-0.2_f32, 0.0, 0.2] {
                            let y = (0.36_f32 * 0.36 - x * x).sqrt();
                            painter.line_segment([at(x, 0.07 - y), at(x, 0.07 + y)], net);
                        }
                    }
                }
            }
        }
        Goods::Animals => {
            for ear in [-1.0, 1.0] {
                painter.add(Shape::convex_polygon(
                    vec![
                        at(0.42 * ear, -0.48),
                        at(0.38 * ear, -0.05),
                        at(0.08 * ear, -0.3),
                    ],
                    fade(fill),
                    line,
                ));
            }
            painter.circle(at(0.0, 0.06), side * 0.4, fade(fill), line);
            let face = fade(ink_on(fill));
            for eye in [-1.0, 1.0] {
                painter.circle_filled(at(0.15 * eye, -0.06), side * 0.05, face);
                for tilt in [0.0, 0.06] {
                    painter.line_segment(
                        [
                            at(0.24 * eye, 0.04 + tilt),
                            at(0.44 * eye, 0.01 + tilt * 2.0),
                        ],
                        Stroke::new(1.2, line.color),
                    );
                }
            }
            painter.circle_filled(
                at(0.0, 0.05),
                side * 0.04,
                fade(Color32::from_rgb(255, 190, 190)),
            );
        }
    }
    if weighs {
        let height = if goods == Goods::Animals { 0.25 } else { 0.12 };
        painter.text(
            at(0.0, height),
            Align2::CENTER_CENTER,
            if parcel.heavy {
                "おもい"
            } else {
                "かるい"
            },
            FontId::proportional(
                (side * if goods == Goods::Animals { 0.22 } else { 0.27 }).max(9.0),
            ),
            if opacity < 1.0 { INK } else { ink_on(fill) },
        );
    }
}

pub(super) fn draw_place(painter: &Painter, rect: Rect, place: Place, art: &WorkshopArt) {
    match place {
        Place::Boats => {
            painter.image(
                art.boat.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        Place::Houses => {
            let at = |x: f32, y: f32| rect.min + rect.size() * vec2(x, y);
            let line = Stroke::new(1.5, Color32::from_rgb(94, 60, 45));
            let area = |x0, y0, x1, y1| Rect::from_min_max(at(x0, y0), at(x1, y1));
            painter.rect(
                area(0.2, 0.42, 0.8, 0.97),
                2.0,
                Color32::from_rgb(255, 241, 214),
                line,
                StrokeKind::Inside,
            );
            painter.add(Shape::convex_polygon(
                vec![at(0.5, 0.03), at(0.92, 0.48), at(0.08, 0.48)],
                Color32::from_rgb(208, 98, 70),
                line,
            ));
            painter.rect_filled(
                area(0.42, 0.62, 0.58, 0.97),
                2.0,
                Color32::from_rgb(142, 90, 60),
            );
            for x in [0.26, 0.64] {
                painter.rect_filled(
                    area(x, 0.58, x + 0.1, 0.72),
                    1.0,
                    Color32::from_rgb(130, 195, 215),
                );
            }
        }
    }
}

pub(super) fn draw_sky(painter: &Painter, rect: Rect, sky: Sky) {
    let (top, bottom) = match sky {
        Sky::Day => (
            Color32::from_rgb(132, 203, 240),
            Color32::from_rgb(222, 243, 250),
        ),
        Sky::Sunset => (
            Color32::from_rgb(240, 134, 100),
            Color32::from_rgb(255, 221, 158),
        ),
        Sky::Night => (
            Color32::from_rgb(28, 38, 88),
            Color32::from_rgb(88, 92, 152),
        ),
    };
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

/// たいようや ほしも ある、タイトルの え
pub(super) fn draw_cover(
    painter: &Painter,
    rect: Rect,
    game: &Game,
    art: &WorkshopArt,
    time: Option<f64>,
) {
    let look = game.look;
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(rect));
    let (width, height) = (rect.width(), rect.height());
    let at = |x: f32, y: f32| rect.min + rect.size() * vec2(x, y);
    draw_sky(&painter, rect, look.sky);
    match look.sky {
        Sky::Day => {
            painter.circle_filled(at(0.9, 0.16), height * 0.1, Color32::from_rgb(255, 214, 92));
            for (x, y) in [(0.1, 0.14), (0.7, 0.1)] {
                for (dx, r) in [(-0.07, 0.04), (0.0, 0.06), (0.07, 0.04)] {
                    painter.circle_filled(
                        at(x, y) + vec2(dx * height, 0.0),
                        r * height,
                        Color32::WHITE,
                    );
                }
            }
        }
        Sky::Sunset => {
            painter.circle_filled(
                at(0.5, 0.68),
                height * 0.2,
                Color32::from_rgb(255, 238, 170),
            );
        }
        Sky::Night => {
            let moon = at(0.9, 0.17);
            painter.circle_filled(moon, height * 0.09, Color32::from_rgb(255, 240, 180));
            painter.circle_filled(
                moon + vec2(height * 0.045, -height * 0.02),
                height * 0.08,
                Color32::from_rgb(34, 44, 94),
            );
            for (x, y) in [
                (0.06, 0.1),
                (0.18, 0.2),
                (0.3, 0.07),
                (0.45, 0.14),
                (0.62, 0.06),
                (0.76, 0.18),
                (0.96, 0.42),
                (0.03, 0.42),
            ] {
                painter.circle_filled(at(x, y), (height * 0.011).max(1.0), Color32::WHITE);
            }
        }
    }
    let ground = match look.place {
        Place::Boats => Color32::from_rgb(74, 160, 182),
        Place::Houses => Color32::from_rgb(124, 180, 96),
    };
    painter.rect_filled(Rect::from_min_max(at(0.0, 0.72), rect.max), 0.0, ground);
    let places = game.rules.len() + 1;
    let place_size = vec2(0.36, 0.3) * height;
    for index in 0..places {
        let x = (index as f32 + 0.5) / places as f32;
        draw_place(
            &painter,
            Rect::from_center_size(at(x, 0.62), place_size),
            look.place,
            art,
        );
    }
    let size = (height * 0.2).min(width / 7.0);
    let count = game.parcels.len() as f32;
    for (index, &parcel) in game.parcels.iter().enumerate() {
        let bob = time.map_or(0.0, |time| {
            ((time * 3.0 + index as f64 * 0.8).sin() as f32).abs() * height * 0.05
        });
        let x = rect.center().x + (index as f32 - (count - 1.0) / 2.0) * size * 1.12;
        draw_goods(
            &painter,
            pos2(x, at(0.0, 0.87).y - bob),
            size,
            parcel,
            look.goods,
            false,
            1.0,
        );
    }
    let title = game.title();
    let letters = title.chars().count().max(1) as f32;
    let font = (height * 0.15).min((width - 36.0) / letters).max(9.0);
    let plaque = Rect::from_center_size(
        at(0.5, 0.3),
        vec2((font * letters + 24.0).min(width - 8.0), font * 1.7),
    );
    painter.rect(
        plaque,
        font * 0.45,
        Color32::from_rgba_unmultiplied(255, 253, 243, 235),
        Stroke::new(2.0, INK),
        StrokeKind::Inside,
    );
    painter.text(
        plaque.center(),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(font),
        INK,
    );
}
