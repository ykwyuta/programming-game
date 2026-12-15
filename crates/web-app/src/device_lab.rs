//! どうぐの島のレベル1・2。道具を使って、しらべたり くふうしたりするパズル。

use crate::audio::{VoiceCue, VoicePlayer};
use crate::data_lab::DataLab;
use crate::theme::{
    INK, MUTED, PicoMood, card_frame, draw_pico_avatar, draw_pico_guide, highlight_target,
    pill_button,
};
use eframe::egui::{
    self, Align2, Button, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    Ui, Vec2, pos2, vec2,
};

const VIOLET: Color32 = Color32::from_rgb(103, 70, 157);
const GREEN: Color32 = Color32::from_rgb(28, 113, 78);

pub enum DeviceDataGame {
    Power(Power),
    Camera(Camera),
    Pattern(Pattern),
    Free(Free),
    Files(Files),
    Video(Video),
    Data(DataLab),
}

impl Default for DeviceDataGame {
    fn default() -> Self {
        Self::for_stage(1, 1)
    }
}

impl DeviceDataGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        match (level, step) {
            (1, 1) => Self::Power(Power::default()),
            (1, 2..=4) => Self::Camera(Camera::new(step)),
            (1, 5..=11) => Self::Pattern(Pattern::new(step)),
            (1, _) => Self::Free(Free::default()),
            (2, 1..=4) => Self::Files(Files::new(step)),
            (2, _) => Self::Video(Video::new(step)),
            _ => Self::Data(DataLab::new(level, step)),
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        match self {
            Self::Power(game) => game.ui(ui, voice),
            Self::Camera(game) => game.ui(ui, voice),
            Self::Pattern(game) => game.ui(ui, voice),
            Self::Free(game) => game.ui(ui, voice),
            Self::Files(game) => game.ui(ui, voice),
            Self::Video(game) => game.ui(ui, voice),
            Self::Data(game) => game.ui(ui, voice),
        }
    }
}

fn wide_button(ui: &mut Ui, label: &str) -> bool {
    ui.add(Button::new(label).min_size(vec2(48.0, 44.0)))
        .clicked()
}

// ---- パソコンが つかない！ ----

#[derive(Default)]
pub struct Power {
    plug: bool,
    tap: bool,
    monitor: bool,
    pc: bool,
    note: Option<(&'static str, &'static str)>,
}

#[derive(Clone, Copy)]
enum Part {
    Plug,
    Tap,
    Monitor,
    Pc,
}

impl Power {
    fn powered(&self) -> bool {
        self.plug && self.tap
    }

    fn cleared(&self) -> bool {
        self.powered() && self.monitor && self.pc
    }

    fn press(&mut self, part: Part) {
        match part {
            Part::Plug => self.plug = !self.plug,
            Part::Tap => self.tap = !self.tap,
            Part::Monitor if self.powered() => self.monitor = !self.monitor,
            Part::Pc if self.powered() => self.pc = !self.pc,
            Part::Monitor | Part::Pc => {}
        }
        if !self.powered() {
            self.monitor = false;
            self.pc = false;
        }
        self.note = Some(match part {
            Part::Monitor | Part::Pc if !self.powered() => (
                "しーん… ランプも つかないよ。でんきは どこから くるのかな？",
                "device.power.dead",
            ),
            Part::Plug | Part::Tap if !self.powered() => (
                "まだ タップの ランプが きえているよ。でんきの みちを たどってみよう。",
                "device.power.path",
            ),
            _ if !self.monitor && !self.pc => (
                "タップの ランプは ついているよ。でんきは きたみたい。つぎは どこを しらべる？",
                "device.power.lamp",
            ),
            _ if self.pc => (
                "パソコンから おとが するよ。でも、がめんは くらいまま。どうしてかな？",
                "device.power.screen",
            ),
            _ => (
                "がめんの ランプは ついたけど、なにも うつらないよ。どうしてかな？",
                "device.power.signal",
            ),
        });
    }

    fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let cleared = self.cleared();
        let (mood, text, cue) = if cleared {
            (
                PicoMood::Happy,
                "ついた！ でんきの みちを たどって、げんいんを みつけたね！",
                VoiceCue::Clear,
            )
        } else if let Some((text, key)) = self.note {
            (PicoMood::Surprised, text, VoiceCue::Guide(key))
        } else {
            (
                PicoMood::Normal,
                "たいへん！ パソコンが つかないよ。いろいろ さわって、げんいんを みつけよう。",
                VoiceCue::Guide("device.power"),
            )
        };
        draw_pico_guide(ui, mood, text, voice, cue);
        ui.add_space(8.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(part) = self.desk(ui, cleared)
                && !cleared
            {
                self.press(part);
            }
            ui.colored_label(
                MUTED,
                "ボタンの よこの まるい ランプは、でんきが きていると みどりに ひかるよ。",
            );
        });
        cleared
    }

    fn desk(&self, ui: &mut Ui, cleared: bool) -> Option<Part> {
        let width = ui.available_width().min(600.0);
        let scale = width / 600.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, 360.0 * scale), Sense::hover());
        let painter = ui.painter_at(rect);
        let area = |x: f32, y: f32, w: f32, h: f32| {
            Rect::from_min_size(rect.min + vec2(x, y) * scale, vec2(w, h) * scale)
        };
        let dark = Color32::from_rgb(34, 38, 46);
        let case = Color32::from_rgb(86, 94, 108);
        let cable = Color32::from_rgb(70, 76, 88);
        let line = Stroke::new(5.0 * scale, cable);
        let outline = Stroke::new(2.0, Color32::GRAY);
        painter.rect_filled(rect, 12.0, Color32::from_rgb(232, 238, 232));
        painter.rect_filled(
            area(0.0, 232.0, 600.0, 14.0),
            0.0,
            Color32::from_rgb(176, 128, 82),
        );

        // でんきの みち
        let screen = area(70.0, 30.0, 250.0, 160.0);
        let tower = area(400.0, 50.0, 110.0, 182.0);
        let wall = area(470.0, 266.0, 120.0, 70.0);
        let tap = area(120.0, 272.0, 220.0, 62.0);
        let end = if self.plug {
            wall.left_center()
        } else {
            area(405.0, 336.0, 0.0, 0.0).min
        };
        painter.line_segment([tap.right_center(), end], line);
        painter.circle_filled(end, 10.0 * scale, cable);
        for from in [screen.center_bottom(), tower.center_bottom()] {
            let x = from.x.clamp(tap.left() + 10.0, tap.right() - 10.0);
            painter.line_segment([from, pos2(x, tap.top())], line);
        }
        painter.rect(wall, 6.0, Color32::WHITE, outline, StrokeKind::Inside);
        painter.rect(
            tap,
            8.0,
            Color32::from_rgb(250, 248, 240),
            outline,
            StrokeKind::Inside,
        );

        let picture = match (self.monitor, self.pc) {
            (true, true) => Color32::from_rgb(120, 196, 244),
            (true, false) => Color32::from_rgb(62, 74, 98),
            _ => dark,
        };
        painter.rect_filled(area(175.0, 190.0, 40.0, 42.0), 2.0, dark);
        painter.rect(
            screen,
            8.0,
            picture,
            Stroke::new(8.0 * scale, case),
            StrokeKind::Inside,
        );
        painter.rect_filled(tower, 8.0, case);
        if cleared {
            draw_pico_avatar(&painter, screen.center(), 1.6 * scale, PicoMood::Happy);
        }

        let mut pressed = None;
        let parts = [
            (Part::Monitor, (270.0, 168.0), "がめん", Some(self.monitor)),
            (Part::Pc, (455.0, 100.0), "パソコン", Some(self.pc)),
            (Part::Tap, (200.0, 303.0), "スイッチ", Some(self.powered())),
            (Part::Plug, (530.0, 301.0), "コンセント", None),
        ];
        for (part, (x, y), name, lamp) in parts {
            let size = vec2((92.0 * scale).max(66.0), (44.0 * scale).max(36.0));
            let place = Rect::from_center_size(area(x, y, 0.0, 0.0).min, size);
            let label = egui::RichText::new(name).size(12.5).color(INK);
            let button = Button::new(label).fill(Color32::from_white_alpha(235));
            if ui.put(place, button).clicked() {
                pressed = Some(part);
            }
            if let Some(on) = lamp {
                let color = if on {
                    Color32::from_rgb(60, 208, 104)
                } else {
                    Color32::from_rgb(120, 44, 44)
                };
                ui.painter().circle(
                    place.right_top(),
                    6.0,
                    color,
                    Stroke::new(1.5, Color32::WHITE),
                );
            }
        }
        // ボタンを おいた あと、絵の したから つづける
        ui.advance_cursor_after_rect(rect);
        pressed
    }
}

// ---- おだいの しゃしんを とろう ----

#[derive(Clone, Copy, PartialEq)]
enum Thing {
    Pico,
    Tree,
    Flower,
    Bin,
    House,
}

impl Thing {
    fn name(self) -> &'static str {
        match self {
            Self::Pico => "ピコ",
            Self::Tree => "木",
            Self::Flower => "はな",
            Self::Bin => "ごみばこ",
            Self::House => "いえ",
        }
    }

    fn size(self) -> Vec2 {
        match self {
            Self::Pico => vec2(70.0, 80.0),
            Self::Tree => vec2(110.0, 150.0),
            Self::Flower => vec2(40.0, 50.0),
            Self::Bin => vec2(50.0, 70.0),
            Self::House => vec2(120.0, 120.0),
        }
    }
}

struct Shot {
    task: &'static str,
    things: &'static [(Thing, f32, f32)],
    want: &'static [Thing],
    avoid: &'static [Thing],
    /// ピコが、しゃしんの たかさの どれだけを しめるか
    large: f32,
}

const WORLD: Vec2 = vec2(640.0, 400.0);
/// カメラに うつる はば。ズームすると せまくなる
const FRAMES: [f32; 4] = [480.0, 360.0, 240.0, 160.0];
const SHOTS: [Shot; 3] = [
    Shot {
        task: "ピコと 木を、どちらも きれないように とってね。",
        things: &[
            (Thing::House, 80.0, 190.0),
            (Thing::Pico, 330.0, 230.0),
            (Thing::Tree, 500.0, 190.0),
            (Thing::Flower, 220.0, 290.0),
        ],
        want: &[Thing::Pico, Thing::Tree],
        avoid: &[],
        large: 0.0,
    },
    Shot {
        task: "ピコと はなを いっしょに。でも、ごみばこは うつさないでね。",
        things: &[
            (Thing::Bin, 110.0, 250.0),
            (Thing::Flower, 200.0, 280.0),
            (Thing::Pico, 310.0, 220.0),
            (Thing::Tree, 500.0, 190.0),
        ],
        want: &[Thing::Pico, Thing::Flower],
        avoid: &[Thing::Bin],
        large: 0.0,
    },
    Shot {
        task: "ピコだけを、できるだけ おおきく とってね。ほかの ものは うつさないで。",
        things: &[
            (Thing::Bin, 205.0, 230.0),
            (Thing::Pico, 320.0, 220.0),
            (Thing::Tree, 460.0, 190.0),
            (Thing::Flower, 310.0, 330.0),
        ],
        want: &[Thing::Pico],
        avoid: &[Thing::Bin, Thing::Tree, Thing::Flower],
        large: 0.8,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Photo {
    Good,
    Cut(&'static str),
    Extra(&'static str),
    Small,
}

pub struct Camera {
    shot: &'static Shot,
    step: u8,
    center: Vec2,
    zoom: usize,
    photo: Option<Photo>,
}

impl Camera {
    fn new(step: u8) -> Self {
        Self {
            shot: &SHOTS[usize::from(step - 2)],
            step,
            center: vec2(240.0, 200.0),
            zoom: 1,
            photo: None,
        }
    }

    fn frame(&self) -> Rect {
        let width = FRAMES[self.zoom];
        Rect::from_center_size(self.center.to_pos2(), vec2(width, width * 0.6))
    }

    fn judge(&self) -> Photo {
        let frame = self.frame();
        let place = |thing: Thing| {
            let found = self.shot.things.iter().find(|other| other.0 == thing);
            let &(_, x, y) = found.expect("the thing is in the scene");
            Rect::from_center_size(pos2(x, y), thing.size())
        };
        if let Some(thing) = self
            .shot
            .want
            .iter()
            .find(|&&thing| !frame.contains_rect(place(thing)))
        {
            return Photo::Cut(thing.name());
        }
        if let Some(thing) = self.shot.avoid.iter().find(|&&thing| {
            let shared = frame.intersect(place(thing));
            shared.width() > 0.5 && shared.height() > 0.5
        }) {
            return Photo::Extra(thing.name());
        }
        if Thing::Pico.size().y / frame.height() < self.shot.large {
            return Photo::Small;
        }
        Photo::Good
    }

    fn slide(&mut self, by: Vec2) {
        self.center = (self.center + by).clamp(Vec2::ZERO, WORLD);
        self.photo = None;
    }

    fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let cleared = self.photo == Some(Photo::Good);
        let (mood, text, cue) = match self.photo {
            Some(Photo::Good) => (
                PicoMood::Happy,
                "パシャッ！ おだいに ぴったりの しゃしんが とれたね！".to_owned(),
                VoiceCue::Clear,
            ),
            Some(Photo::Cut(name)) => (
                PicoMood::Surprised,
                format!("「{name}」が はみだしているよ。うごかす？ それとも ズームを かえる？"),
                VoiceCue::Guide("device.camera_cut"),
            ),
            Some(Photo::Extra(name)) => (
                PicoMood::Surprised,
                format!("「{name}」も うつっちゃった。どうしたら かくれるかな？"),
                VoiceCue::Guide("device.camera_extra"),
            ),
            Some(Photo::Small) => (
                PicoMood::Surprised,
                "ピコが ちいさいよ。もっと おおきく うつせるかな？".to_owned(),
                VoiceCue::Guide("device.camera_small"),
            ),
            None => (
                PicoMood::Normal,
                self.shot.task.to_owned(),
                VoiceCue::Indexed("device.camera", self.step),
            ),
        };
        draw_pico_guide(ui, mood, &text, voice, cue);
        ui.add_space(8.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.photo.is_some() && !cleared {
                ui.colored_label(MUTED, format!("おだい：{}", self.shot.task));
            }
            self.finder(ui, cleared);
            ui.add_space(6.0);
            ui.add_enabled_ui(!cleared, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (label, by) in [
                        ("←", vec2(-20.0, 0.0)),
                        ("↑", vec2(0.0, -20.0)),
                        ("↓", vec2(0.0, 20.0)),
                        ("→", vec2(20.0, 0.0)),
                    ] {
                        if wide_button(ui, label) {
                            self.slide(by);
                        }
                    }
                    if wide_button(ui, "ズーム ＋") {
                        self.zoom = (self.zoom + 1).min(FRAMES.len() - 1);
                        self.photo = None;
                    }
                    if wide_button(ui, "ズーム −") {
                        self.zoom = self.zoom.saturating_sub(1);
                        self.photo = None;
                    }
                    if pill_button(ui, "シャッター", GREEN).clicked() {
                        self.photo = Some(self.judge());
                    }
                });
            });
        });
        cleared
    }

    fn finder(&self, ui: &mut Ui, cleared: bool) {
        let width = ui.available_width().min(560.0);
        let (rect, _) = ui.allocate_exact_size(vec2(width, width * 0.6), Sense::hover());
        let painter = ui.painter_at(rect);
        let frame = self.frame();
        let scale = width / frame.width();
        let at = |x: f32, y: f32| rect.min + (pos2(x, y) - frame.min) * scale;
        painter.rect_filled(rect, 0.0, Color32::from_rgb(175, 225, 255));
        let ground = at(0.0, 250.0).y.clamp(rect.top(), rect.bottom());
        painter.rect_filled(
            Rect::from_min_max(pos2(rect.left(), ground), rect.max),
            0.0,
            Color32::from_rgb(132, 206, 124),
        );
        for &(thing, x, y) in self.shot.things {
            paint_thing(&painter, thing, at(x, y), scale);
        }
        let border = if cleared {
            GREEN
        } else {
            Color32::from_rgb(44, 48, 56)
        };
        painter.rect_stroke(rect, 0.0, Stroke::new(5.0, border), StrokeKind::Inside);
    }
}

fn paint_thing(painter: &Painter, thing: Thing, center: Pos2, scale: f32) {
    let size = thing.size() * scale;
    let rect = Rect::from_center_size(center, size);
    let at = |x: f32, y: f32| rect.min + vec2(x * size.x, y * size.y);
    let part = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_max(at(x, y), at(x + w, y + h));
    let wood = Color32::from_rgb(134, 92, 58);
    match thing {
        Thing::Pico => {
            let center = center + vec2(0.0, 4.0 * scale);
            draw_pico_avatar(painter, center, 1.3 * scale, PicoMood::Happy);
        }
        Thing::Tree => {
            painter.rect_filled(part(0.4, 0.5, 0.2, 0.5), 2.0, wood);
            let leaf = Color32::from_rgb(48, 138, 74);
            painter.circle_filled(at(0.5, 0.3), size.x * 0.4, leaf);
            painter.circle_filled(at(0.28, 0.45), size.x * 0.28, leaf);
            painter.circle_filled(at(0.72, 0.45), size.x * 0.28, leaf);
        }
        Thing::Flower => {
            let stem = Color32::from_rgb(46, 130, 62);
            painter.rect_filled(part(0.45, 0.4, 0.1, 0.6), 0.0, stem);
            let middle = at(0.5, 0.36);
            for petal in 0..5 {
                let turn = petal as f32 * std::f32::consts::TAU / 5.0;
                let offset = vec2(turn.sin(), -turn.cos()) * size.x * 0.25;
                let pink = Color32::from_rgb(240, 96, 150);
                painter.circle_filled(middle + offset, size.x * 0.2, pink);
            }
            painter.circle_filled(middle, size.x * 0.15, Color32::from_rgb(255, 214, 80));
        }
        Thing::Bin => {
            let body = Color32::from_rgb(112, 120, 132);
            painter.rect_filled(part(0.1, 0.18, 0.8, 0.82), 3.0, body);
            let lid = Color32::from_rgb(74, 80, 92);
            painter.rect_filled(part(0.0, 0.0, 1.0, 0.16), 3.0, lid);
        }
        Thing::House => {
            let wall = Color32::from_rgb(250, 226, 176);
            painter.rect_filled(part(0.1, 0.45, 0.8, 0.55), 0.0, wall);
            painter.add(Shape::convex_polygon(
                vec![at(0.5, 0.0), at(1.0, 0.48), at(0.0, 0.48)],
                Color32::from_rgb(206, 84, 70),
                Stroke::NONE,
            ));
            painter.rect_filled(part(0.4, 0.65, 0.2, 0.35), 0.0, wood);
        }
    }
}

// ---- かさねて つくる もよう ----

const CELLS: usize = 5;
const PAINTS: [(&str, Color32); 3] = [
    ("あか", Color32::from_rgb(226, 78, 84)),
    ("きいろ", Color32::from_rgb(250, 200, 60)),
    ("あお", Color32::from_rgb(62, 124, 214)),
];

#[derive(Clone, Copy)]
enum Band {
    Row(usize, usize),
    Column(usize, usize),
}

use Band::{Column, Row};

/// 1つめの数が場所、2つめが色。うしろの線が上に重なる
const PATTERNS: [&[Band]; 7] = [
    &[Row(1, 0), Row(3, 2)],
    &[Column(2, 1), Row(2, 0)],
    &[Row(0, 2), Column(0, 0), Row(4, 2)],
    &[Column(1, 1), Row(2, 0), Column(3, 1)],
    &[Row(0, 2), Column(0, 0), Row(4, 2), Column(4, 0)],
    &[Row(1, 0), Column(1, 2), Row(3, 0), Column(3, 2)],
    &[Row(2, 1), Column(1, 0), Row(1, 2), Column(3, 0), Row(3, 1)],
];

type Canvas = [[Option<usize>; CELLS]; CELLS];

fn paint(bands: &[Band]) -> Canvas {
    let mut canvas = Canvas::default();
    for band in bands {
        match *band {
            Row(row, color) => canvas[row] = [Some(color); CELLS],
            Column(column, color) => canvas.iter_mut().for_each(|row| row[column] = Some(color)),
        }
    }
    canvas
}

pub struct Pattern {
    sample: &'static [Band],
    bands: Vec<Band>,
    color: usize,
}

impl Pattern {
    fn new(step: u8) -> Self {
        Self {
            sample: PATTERNS[usize::from(step - 5)],
            bands: Vec::new(),
            color: 0,
        }
    }

    fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let goal = paint(self.sample);
        let cleared = paint(&self.bands) == goal;
        let spent = self.bands.len() >= self.sample.len();
        let (mood, text, cue) = if cleared {
            (
                PicoMood::Happy,
                "ぴったり！ かさねる じゅんばんを よく かんがえたね！",
                VoiceCue::Clear,
            )
        } else if spent {
            (
                PicoMood::Surprised,
                "線を つかいきったよ。かさなった ところは、どちらの いろが うえかな？",
                VoiceCue::Guide("device.pattern_spent"),
            )
        } else {
            (
                PicoMood::Normal,
                "すくない 線で、おてほんの もようを つくろう。あとから ひいた 線が、うえに かさなるよ。",
                VoiceCue::Guide("device.pattern"),
            )
        };
        draw_pico_guide(ui, mood, text, voice, cue);
        ui.add_space(8.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.strong("おてほん");
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(120.0), Sense::hover());
                paint_canvas(&ui.painter_at(rect), rect, &goal);
            });
            ui.add_space(6.0);
            ui.add_enabled_ui(!cleared, |ui| self.controls(ui, spent));
        });
        cleared
    }

    fn controls(&mut self, ui: &mut Ui, spent: bool) {
        ui.horizontal_wrapped(|ui| {
            for (index, (name, color)) in PAINTS.into_iter().enumerate() {
                let response = pill_button(ui, name, color);
                if self.color == index {
                    highlight_target(ui, &response);
                }
                if response.clicked() {
                    self.color = index;
                }
            }
            ui.label(format!("線 {} / {}", self.bands.len(), self.sample.len()));
        });
        ui.add_space(4.0);
        let (area, _) = ui.allocate_exact_size(Vec2::splat(276.0), Sense::hover());
        let board = Rect::from_min_size(area.min + Vec2::splat(46.0), Vec2::splat(230.0));
        paint_canvas(&ui.painter_at(area), board, &paint(&self.bands));
        let cell = board.width() / CELLS as f32;
        let tint = PAINTS[self.color].1.gamma_multiply(0.4);
        ui.scope(|ui| {
            if spent {
                ui.disable();
            }
            for index in 0..CELLS {
                let along = (index as f32 + 0.5) * cell;
                let places = [
                    (
                        pos2(board.left() + along, area.top() + 21.0),
                        "↓",
                        Column(index, self.color),
                    ),
                    (
                        pos2(area.left() + 21.0, board.top() + along),
                        "→",
                        Row(index, self.color),
                    ),
                ];
                for (center, arrow, band) in places {
                    let place = Rect::from_center_size(center, Vec2::splat(42.0));
                    let button = ui.interact(place, ui.id().with((arrow, index)), Sense::click());
                    let border = if button.hovered() { 2.5 } else { 1.0 };
                    ui.painter().rect(
                        place,
                        8.0,
                        tint,
                        Stroke::new(border, INK),
                        StrokeKind::Inside,
                    );
                    ui.painter().text(
                        center,
                        Align2::CENTER_CENTER,
                        arrow,
                        FontId::proportional(20.0),
                        INK,
                    );
                    if button.clicked() {
                        self.bands.push(band);
                    }
                }
            }
        });
        ui.horizontal(|ui| {
            if wide_button(ui, "1つ もどす") {
                self.bands.pop();
            }
            if wide_button(ui, "はじめから") {
                self.bands.clear();
            }
        });
    }
}

fn paint_canvas(painter: &Painter, rect: Rect, canvas: &Canvas) {
    let size = rect.width() / CELLS as f32;
    for (y, row) in canvas.iter().enumerate() {
        for (x, color) in row.iter().enumerate() {
            let corner = rect.min + vec2(x as f32, y as f32) * size;
            painter.rect(
                Rect::from_min_size(corner, Vec2::splat(size)),
                0.0,
                color.map_or(Color32::WHITE, |color| PAINTS[color].1),
                Stroke::new(1.0, Color32::from_rgb(196, 200, 204)),
                StrokeKind::Inside,
            );
        }
    }
}

// ---- じゆうに かこう ----

const PALETTE: [(&str, Color32); 6] = [
    ("あお", Color32::from_rgb(40, 120, 240)),
    ("あか", Color32::from_rgb(230, 60, 60)),
    ("みどり", Color32::from_rgb(50, 180, 90)),
    ("オレンジ", Color32::from_rgb(250, 150, 30)),
    ("ピンク", Color32::from_rgb(240, 100, 170)),
    ("くろ", Color32::from_rgb(45, 50, 60)),
];
const PENS: [(&str, f32); 3] = [("ほそい", 3.0), ("ふつう", 6.0), ("ふとい", 14.0)];
const STAMPS: [&str; 3] = ["★", "♥", "●"];

enum Mark {
    Line(Vec<Vec2>, f32),
    Stamp(Vec2, &'static str),
}

#[derive(Default)]
pub struct Free {
    marks: Vec<(Mark, usize)>,
    color: usize,
    /// 0〜2 は ペンの太さ、3〜5 は スタンプ
    tool: usize,
    finished: bool,
}

impl Free {
    fn missing(&self) -> Option<&'static str> {
        let has = |wanted: fn(&Mark) -> bool| self.marks.iter().any(|mark| wanted(&mark.0));
        let colors = (0..PALETTE.len())
            .filter(|color| self.marks.iter().any(|mark| mark.1 == *color))
            .count();
        if colors < 3 {
            Some("いろを 3つ つかうと かんせいだよ。")
        } else if !has(|mark| matches!(mark, Mark::Stamp(..)))
            || !has(|mark| matches!(mark, Mark::Line(..)))
        {
            Some("ペンと スタンプの りょうほうを つかってね。")
        } else {
            None
        }
    }

    fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let (mood, text, cue) = if self.finished {
            (
                PicoMood::Happy,
                "すてき！ せかいに 1つだけの、ひみつきちだね！",
                VoiceCue::Clear,
            )
        } else {
            (
                PicoMood::Normal,
                "さいごは じゆうに かこう。テーマは「ピコの ひみつきち」。どんな へやが あるかな？",
                VoiceCue::Guide("device.free"),
            )
        };
        draw_pico_guide(ui, mood, text, voice, cue);
        ui.add_space(8.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                for (index, (name, color)) in PALETTE.into_iter().enumerate() {
                    let response = pill_button(ui, name, color);
                    if self.color == index {
                        highlight_target(ui, &response);
                    }
                    if response.clicked() {
                        self.color = index;
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let names = PENS.map(|pen| pen.0).into_iter().chain(STAMPS);
                for (index, name) in names.enumerate() {
                    let button = Button::new(name)
                        .selected(self.tool == index)
                        .min_size(vec2(48.0, 44.0));
                    if ui.add(button).clicked() {
                        self.tool = index;
                    }
                }
                if wide_button(ui, "1つ もどす") {
                    self.marks.pop();
                }
            });
            self.paper(ui);
            if !self.finished {
                let missing = self.missing();
                ui.horizontal_wrapped(|ui| {
                    let done = ui.add_enabled_ui(missing.is_none(), |ui| {
                        pill_button(ui, "かんせい！", GREEN)
                    });
                    if done.inner.clicked() {
                        self.finished = true;
                    }
                    ui.colored_label(MUTED, missing.unwrap_or("もっと かいても いいよ。"));
                });
            }
        });
        self.finished
    }

    fn paper(&mut self, ui: &mut Ui) {
        let width = ui.available_width().min(600.0);
        let (rect, response) =
            ui.allocate_exact_size(vec2(width, width * 0.62), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect(
            rect,
            10.0,
            Color32::WHITE,
            Stroke::new(2.0, Color32::from_rgb(190, 212, 238)),
            StrokeKind::Inside,
        );
        if let Some(pointer) = response.interact_pointer_pos() {
            // 画面の大きさが変わっても絵がずれないよう、幅で割っておぼえる
            let place = (pointer - rect.min) / width;
            if let Some(&(_, size)) = PENS.get(self.tool) {
                if response.drag_started() {
                    self.marks.push((Mark::Line(Vec::new(), size), self.color));
                }
                if response.dragged()
                    && let Some((Mark::Line(points, _), _)) = self.marks.last_mut()
                {
                    points.push(place);
                }
            } else if response.clicked() {
                let stamp = STAMPS[self.tool - PENS.len()];
                self.marks.push((Mark::Stamp(place, stamp), self.color));
            }
        }
        for (mark, color) in &self.marks {
            let color = PALETTE[*color].1;
            match mark {
                Mark::Line(points, size) => {
                    let points = points.iter().map(|&point| rect.min + point * width);
                    painter.add(Shape::line(points.collect(), Stroke::new(*size, color)));
                }
                Mark::Stamp(place, stamp) => {
                    painter.text(
                        rect.min + *place * width,
                        Align2::CENTER_CENTER,
                        stamp,
                        FontId::proportional(34.0),
                        color,
                    );
                }
            }
        }
    }
}

// ---- ファイルの せいり ----

struct Shelf {
    task: &'static str,
    hint: &'static str,
    folders: &'static [(&'static str, &'static [&'static str])],
    files: &'static [(&'static str, usize)],
}

const SHELVES: [Shelf; 4] = [
    Shelf {
        task: "なまえに だまされないで！ ファイルの さいごの もじを よく みて、3つの フォルダに わけよう。",
        hint: ".jpg は しゃしん、.txt は ぶんしょう、.mp3 は おんがくだよ。",
        folders: &[("しゃしん", &[]), ("ぶんしょう", &[]), ("おんがく", &[])],
        files: &[
            ("うみの うた.mp3", 2),
            ("うみ.jpg", 0),
            ("うたの かし.txt", 1),
            ("しゃしんの せつめい.txt", 1),
            ("ピアノ.jpg", 0),
            ("ピアノ.mp3", 2),
        ],
    },
    Shelf {
        task: "フォルダの なまえが きえちゃった！ はいっている ファイルから、わけかたの きまりを みつけよう。",
        hint: "さいごの もじが ちがっても、おなじ しゅるいの ファイルが あるよ。しゃしん、おと、ぶんしょう。",
        folders: &[
            ("フォルダ 1", &["いぬ.png", "そら.jpg"]),
            ("フォルダ 2", &["あめのおと.wav", "うた.mp3"]),
            ("フォルダ 3", &["てがみ.txt", "メモ.docx"]),
        ],
        files: &[
            ("かぜ.wav", 1),
            ("にっき.txt", 2),
            ("ねこ.jpg", 0),
            ("なみ.mp3", 1),
            ("ほし.png", 0),
            ("さくぶん.docx", 2),
        ],
    },
    Shelf {
        task: "こんどの フォルダは、しゅるいで わけて いないみたい。どんな きまりかな？",
        hint: "さいごの もじでは なくて、なまえの はじめを くらべてみよう。",
        folders: &[
            ("フォルダ 1", &["4がつ_さくら.jpg", "4がつ_うた.mp3"]),
            ("フォルダ 2", &["7がつ_うみ.jpg", "7がつ_にっき.txt"]),
            ("フォルダ 3", &["12がつ_ゆき.jpg", "12がつ_すず.mp3"]),
        ],
        files: &[
            ("7がつ_はなび.mp3", 1),
            ("12がつ_てがみ.txt", 2),
            ("4がつ_とり.jpg", 0),
            ("12がつ_ツリー.jpg", 2),
            ("4がつ_さくぶん.txt", 0),
            ("7がつ_すいか.jpg", 1),
        ],
    },
    Shelf {
        task: "おなじ ものが いくつも あるよ。それぞれ いちばん あたらしい ファイルだけを「つかう」に いれよう。",
        hint: "なまえの はじめが おなじ ものどうしで、かずや つきを くらべよう。3かいめと 2かいめなら、どちらが あたらしい？",
        folders: &[("つかう", &[]), ("ふるい", &[])],
        files: &[
            ("ちず_5がつ.jpg", 0),
            ("ポスター_2かいめ.txt", 1),
            ("きょく_6がつ.mp3", 1),
            ("ポスター_3かいめ.txt", 0),
            ("ちず_3がつ.jpg", 1),
            ("きょく_9がつ.mp3", 0),
            ("ポスター_1かいめ.txt", 1),
        ],
    },
];

pub struct Files {
    shelf: &'static Shelf,
    step: u8,
    placed: Vec<Option<usize>>,
    right: Option<usize>,
    fails: usize,
}

impl Files {
    fn new(step: u8) -> Self {
        let shelf = &SHELVES[usize::from(step - 1)];
        Self {
            shelf,
            step,
            placed: vec![None; shelf.files.len()],
            right: None,
            fails: 0,
        }
    }

    fn check(&mut self) {
        let pairs = self.placed.iter().zip(self.shelf.files);
        let right = pairs
            .filter(|(placed, file)| **placed == Some(file.1))
            .count();
        self.fails += usize::from(right < self.placed.len());
        self.right = Some(right);
    }

    fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let total = self.placed.len();
        let cleared = self.right == Some(total);
        let (mood, text, cue) = match self.right {
            Some(right) if right == total => (
                PicoMood::Happy,
                "ぜんぶ ぴったり！ きまりを みつけると、さがすのも らくに なるね。".to_owned(),
                VoiceCue::Clear,
            ),
            Some(right) => (
                PicoMood::Surprised,
                format!("{total}この うち、{right}こ あっているよ。どれが ちがうかな？"),
                VoiceCue::Guide("device.files_retry"),
            ),
            None => (
                PicoMood::Normal,
                self.shelf.task.to_owned(),
                VoiceCue::Indexed("device.files", self.step),
            ),
        };
        draw_pico_guide(ui, mood, &text, voice, cue);
        ui.add_space(8.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.right.is_some() && !cleared {
                ui.colored_label(MUTED, format!("おだい：{}", self.shelf.task));
            }
            if self.fails >= 2 && !cleared {
                ui.colored_label(MUTED, format!("ヒント：{}", self.shelf.hint));
            }
            for (name, examples) in self.shelf.folders {
                if !examples.is_empty() {
                    ui.label(format!("{name}の なか：{}", examples.join("、")));
                }
            }
            for (index, (file, _)) in self.shelf.files.iter().enumerate() {
                ui.separator();
                ui.label(egui::RichText::new(*file).size(17.0).strong().color(INK));
                ui.horizontal_wrapped(|ui| {
                    for (folder, (label, _)) in self.shelf.folders.iter().enumerate() {
                        let button = Button::new(*label)
                            .selected(self.placed[index] == Some(folder))
                            .min_size(vec2(78.0, 40.0));
                        if ui.add_enabled(!cleared, button).clicked() {
                            self.placed[index] = Some(folder);
                            self.right = None;
                        }
                    }
                });
            }
            ui.add_space(8.0);
            let ready = self.placed.iter().all(Option::is_some) && self.right.is_none();
            let check = ui.add_enabled_ui(ready, |ui| pill_button(ui, "たしかめる", VIOLET));
            if check.inner.clicked() {
                self.check();
            }
        });
        cleared
    }
}

// ---- どうがの ばめん ----

struct Storyboard {
    prompt: &'static str,
    /// はじめの length 個が、正しい順番のばめん。のこりは つかわない
    clips: &'static [&'static str],
    length: usize,
}

const STORYBOARDS: [Storyboard; 8] = [
    Storyboard {
        prompt: "コップの こおりは、どう かわったかな？ じかんの じゅんに つなげよう。かんけいない ばめんも まざっているよ。",
        clips: &[
            "こおりが いっぱい",
            "こおりが ちいさい",
            "こおりが ない",
            "ゆきだるま",
        ],
        length: 3,
    },
    Storyboard {
        prompt: "あさがおの どうがを つくろう。ばらばらの ばめんから、どれが さきかを かんがえてね。",
        clips: &[
            "たねを うえる",
            "ふたばが でる",
            "つぼみが つく",
            "はなが さく",
            "さかなの えさ",
        ],
        length: 4,
    },
    Storyboard {
        prompt: "いえから としょかんまで あるく どうが。さいごの ばめんから、ぎゃくに かんがえても いいよ。",
        clips: &[
            "いえの ドアを しめる",
            "はしの てまえに つく",
            "はしを わたりおわる",
            "としょかんに はいる",
            "でんしゃに のる",
        ],
        length: 4,
    },
    Storyboard {
        prompt: "かみの おめんの つくりかた。まえの ばめんが おわっていないと、できない ことは どれ？",
        clips: &[
            "かみに まるを かく",
            "まるを きりぬく",
            "きった まるに ひもを つける",
            "おめんを かぶる",
            "カレーを よそう",
        ],
        length: 4,
    },
    Storyboard {
        prompt: "ケーキが きえた！ とけいの じこくを てがかりに、なにが おきたのか つなげよう。",
        clips: &[
            "3じ：ケーキが ある",
            "3じ10ぷん：まどが あく",
            "3じ20ぷん：しろい ひげの ねこ",
            "3じ30ぷん：からの おさら",
            "きのうの しゃしん",
        ],
        length: 4,
    },
    Storyboard {
        prompt: "そらの ようすを どうがに しよう。なにが げんいんで、つぎに なにが おきる？ いらない ばめんは 2つ。",
        clips: &[
            "くろい くもが ひろがる",
            "あめが ふりだす",
            "みずたまりが できる",
            "あめが やんで にじが でる",
            "ゆきがっせん",
            "すなの おしろ",
        ],
        length: 4,
    },
    Storyboard {
        prompt: "じっけんの はっぴょうどうが。みる ひとに つたわる じゅんばんは？ べつの はなしは はずそう。",
        clips: &[
            "しらべたい こと",
            "こうなると おもう（よそう）",
            "ためして みた",
            "けっかは こうだった",
            "わかった ことの まとめ",
            "きょうの おやつ",
            "ペットの しょうかい",
        ],
        length: 5,
    },
    Storyboard {
        prompt: "さいごは りょうりどうが。うめぼしの おにぎりは、どんな じゅんばんで できるかな？",
        clips: &[
            "てを あらう",
            "ごはんを てに のせる",
            "うめぼしを まんなかに おく",
            "ぎゅっと にぎる",
            "のりを まく",
            "ケーキを やく",
            "くつを はく",
        ],
        length: 5,
    },
];

impl Storyboard {
    fn accepts(&self, timeline: &[usize]) -> bool {
        timeline.iter().copied().eq(0..self.length)
    }

    /// ばめんを出す順番。答えの順に見えないように まぜる
    fn shuffled(&self, step: u8) -> Vec<usize> {
        let mut order: Vec<_> = (0..self.clips.len()).collect();
        order.sort_by_key(|&index| (index * 5 + usize::from(step) * 3 + 2) % 11);
        order
    }
}

pub struct Video {
    step: u8,
    clips: Vec<usize>,
    played: bool,
    preview: Option<(usize, f32)>,
    /// まちがえたとき、はじめから いくつ あっていたか
    matched: Option<usize>,
}

impl Video {
    fn new(step: u8) -> Self {
        Self {
            step,
            clips: Vec::new(),
            played: false,
            preview: None,
            matched: None,
        }
    }

    fn play(&mut self, ui: &Ui, board: &Storyboard) {
        let Some((index, time)) = &mut self.preview else {
            return;
        };
        ui.ctx().request_repaint();
        *time += ui.input(|input| input.stable_dt).min(0.05);
        if *time < 0.65 {
            return;
        }
        *index += 1;
        *time = 0.0;
        if *index < self.clips.len() {
            return;
        }
        self.preview = None;
        self.played = board.accepts(&self.clips);
        if !self.played {
            let pairs = self.clips.iter().zip(0..board.length);
            self.matched = Some(pairs.take_while(|(clip, slot)| *clip == slot).count());
        }
    }

    fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let board = &STORYBOARDS[usize::from(self.step - 5)];
        self.play(ui, board);
        let (mood, text, cue) = if self.played {
            (
                PicoMood::Happy,
                "ばめんが つながって、つたわる どうがに なったよ！".to_owned(),
                VoiceCue::Clear,
            )
        } else if let Some(matched) = self.matched {
            let text = if matched == self.clips.len() {
                "ここまでは ばっちり！ でも、まだ つづきが あるよ。".to_owned()
            } else if matched == 0 {
                "さいしょの ばめんは、ほんとうに これかな？".to_owned()
            } else {
                format!("はじめの {matched}つは ばっちり！ その つぎが おかしいみたい。")
            };
            let cue = VoiceCue::Guide("device.video_retry");
            (PicoMood::Surprised, text, cue)
        } else {
            (
                PicoMood::Normal,
                board.prompt.to_owned(),
                VoiceCue::Indexed("device.video", self.step),
            )
        };
        draw_pico_guide(ui, mood, &text, voice, cue);
        ui.add_space(8.0);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.matched.is_some() {
                ui.colored_label(MUTED, format!("おだい：{}", board.prompt));
            }
            if let Some((scene, _)) = self.preview {
                ui.heading(format!("▶ {}", board.clips[self.clips[scene]]));
            }
            let editable = self.preview.is_none() && !self.played;
            ui.add_enabled_ui(editable, |ui| self.timeline(ui, board));
        });
        self.played
    }

    fn timeline(&mut self, ui: &mut Ui, board: &Storyboard) {
        ui.horizontal_wrapped(|ui| {
            for index in board.shuffled(self.step) {
                let label = format!("＋ {}", board.clips[index]);
                let button = Button::new(label).min_size(vec2(48.0, 44.0));
                let unused = !self.clips.contains(&index);
                if ui.add_enabled(unused, button).clicked() {
                    self.clips.push(index);
                    self.matched = None;
                }
            }
        });
        ui.separator();
        ui.strong("どうがの じゅんばん");
        let mut edit = None;
        for (slot, &clip) in self.clips.iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                let small = |text: &str| Button::new(text.to_owned()).min_size(Vec2::splat(40.0));
                if ui.add_enabled(slot > 0, small("↑")).clicked() {
                    edit = Some((slot, true));
                }
                if ui.add(small("×")).clicked() {
                    edit = Some((slot, false));
                }
                ui.label(format!("{}. {}", slot + 1, board.clips[clip]));
            });
        }
        if let Some((slot, earlier)) = edit {
            if earlier {
                self.clips.swap(slot, slot - 1);
            } else {
                self.clips.remove(slot);
            }
            self.matched = None;
        }
        if !self.clips.is_empty() && pill_button(ui, "▶ さいせい", GREEN).clicked() {
            self.preview = Some((0, 0.0));
            self.matched = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_computer_needs_every_part_of_the_power_path() {
        let mut power = Power::default();
        for part in [Part::Pc, Part::Monitor, Part::Plug, Part::Pc] {
            power.press(part);
            assert!(!power.pc && !power.cleared());
        }
        for part in [Part::Tap, Part::Pc] {
            power.press(part);
            assert!(!power.cleared());
        }
        power.press(Part::Monitor);
        assert!(power.cleared());
    }

    #[test]
    fn every_photo_can_be_taken_but_not_from_the_start() {
        for step in 2..=4 {
            let mut camera = Camera::new(step);
            assert_ne!(camera.judge(), Photo::Good, "step {step}");
            let mut good = 0;
            for zoom in 0..FRAMES.len() {
                camera.zoom = zoom;
                for x in 0..=32 {
                    for y in 0..=20 {
                        camera.center = vec2(x as f32, y as f32) * 20.0;
                        good += usize::from(camera.judge() == Photo::Good);
                    }
                }
            }
            assert!((1..120).contains(&good), "step {step}: {good}");
        }
    }

    #[test]
    fn patterns_need_every_line_and_the_right_order() {
        for (index, sample) in PATTERNS.iter().enumerate() {
            let goal = paint(sample);
            for skipped in 0..sample.len() {
                let mut fewer = sample.to_vec();
                fewer.remove(skipped);
                assert_ne!(paint(&fewer), goal);
            }
            if index > 0 {
                let backwards: Vec<_> = sample.iter().rev().copied().collect();
                assert_ne!(paint(&backwards), goal, "pattern {index}");
            }
        }
    }

    #[test]
    fn every_shelf_uses_all_folders() {
        for shelf in &SHELVES {
            for folder in 0..shelf.folders.len() {
                assert!(shelf.files.iter().any(|file| file.1 == folder));
            }
            assert!(shelf.files.iter().all(|file| file.1 < shelf.folders.len()));
        }
    }

    #[test]
    fn videos_need_the_right_order_without_extra_scenes() {
        for (step, board) in (5..).zip(&STORYBOARDS) {
            assert!(board.length < board.clips.len());
            let shown: Vec<_> = board
                .shuffled(step)
                .into_iter()
                .filter(|&clip| clip < board.length)
                .collect();
            assert!(!board.accepts(&shown), "step {step} shows its answer");
            let mut timeline: Vec<_> = (0..board.length).collect();
            assert!(board.accepts(&timeline));
            timeline.swap(0, 1);
            assert!(!board.accepts(&timeline));
            timeline.swap(0, 1);
            timeline.push(board.length);
            assert!(!board.accepts(&timeline));
        }
    }
}
