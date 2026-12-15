use crate::theme::{INK, MUTED, card_frame, domain_accent, pill_button};
use curriculum::{Domain, LessonMeta};
use eframe::egui::{self, Align, Color32, Layout, RichText, TextureHandle, Ui, Vec2};
use std::collections::HashSet;

pub(crate) const LEVELS: u8 = 4;
pub(crate) const STEPS: u8 = 12;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Stage(pub Domain, pub u8, pub u8);

pub type Progress = HashSet<Stage>;

const SAVE_KEY: &str = "joho-world-cleared-stages";
const RESUME_KEY: &str = "joho-world-last-stage";

pub fn load_progress() -> Progress {
    let mut progress = crate::storage::read::<Progress>(SAVE_KEY).unwrap_or_default();
    progress.retain(|stage| stage.valid());
    progress
}

pub fn save_progress(progress: &mut Progress) {
    progress.extend(load_progress());
    crate::storage::write(SAVE_KEY, progress);
}

pub fn last_stage() -> Option<Stage> {
    crate::storage::read::<Stage>(RESUME_KEY).filter(|stage| stage.valid())
}

pub fn remember_stage(stage: Stage) {
    crate::storage::write(RESUME_KEY, &stage);
}

pub fn resume_stage(last: Option<Stage>, progress: &Progress) -> Option<Stage> {
    if last.is_none() && progress.is_empty() {
        return None;
    }
    std::iter::successors(last, |stage| stage.next())
        .chain(Domain::ALL.into_iter().flat_map(|domain| {
            std::iter::successors(Some(Stage(domain, 1, 1)), |stage| stage.next())
        }))
        .find(|stage| !progress.contains(stage))
        .or(last)
}

impl Stage {
    pub const FIRST: Self = Self(Domain::ScratchLesson, 1, 1);

    fn valid(self) -> bool {
        (1..=LEVELS).contains(&self.1) && (1..=STEPS).contains(&self.2)
    }

    pub fn beginner_scratch(self) -> bool {
        matches!(self, Self(Domain::ScratchLesson, 1, 1..=4))
    }

    pub fn draft_key(self) -> String {
        // お題が かわったので、まえの こたえ（joho-scratch-draft-）は つかわない
        format!("joho-scratch-puzzle-{}-{}", self.1, self.2)
    }

    pub fn next(self) -> Option<Self> {
        let Self(domain, level, step) = self;
        if step < STEPS {
            Some(Self(domain, level, step + 1))
        } else if level < LEVELS {
            Some(Self(domain, level + 1, 1))
        } else {
            None
        }
    }
}

pub(crate) fn level_clears(progress: &Progress, domain: Domain, level: u8) -> usize {
    progress
        .iter()
        .filter(|stage| stage.0 == domain && stage.1 == level)
        .count()
}

pub fn level_complete(progress: &Progress, Stage(domain, level, _): Stage) -> bool {
    level_clears(progress, domain, level) == usize::from(STEPS)
}

pub struct AdventureArt {
    world: TextureHandle,
    blocks: TextureHandle,
    maze: TextureHandle,
    design: TextureHandle,
    data: TextureHandle,
    safety: TextureHandle,
    stamp: TextureHandle,
}

impl AdventureArt {
    pub fn new(ctx: &egui::Context) -> Self {
        macro_rules! art {
            ($name:literal) => {
                crate::decode_texture(
                    ctx,
                    $name,
                    include_bytes!(concat!("../../../assets/images/", $name)),
                    false,
                )
            };
        }
        Self {
            world: art!("adventure_map.jpg"),
            blocks: art!("adventure_blocks.jpg"),
            maze: art!("adventure_maze.jpg"),
            design: art!("adventure_design.jpg"),
            data: art!("adventure_data.jpg"),
            safety: art!("adventure_safety.jpg"),
            stamp: art!("adventure_stamp.png"),
        }
    }

    fn island(&self, domain: Domain) -> &TextureHandle {
        match domain {
            Domain::ScratchLesson => &self.blocks,
            Domain::ComputationalThinking => &self.maze,
            Domain::InfoDesign => &self.design,
            Domain::DeviceAndData => &self.data,
            Domain::MoralAndSecurity => &self.safety,
        }
    }

    fn stamp(&self, size: f32) -> egui::Image<'_> {
        egui::Image::new(&self.stamp)
            .fit_to_exact_size(Vec2::splat(size))
            .alt_text("ぼうけんスタンプ")
    }
}

pub struct AdventureMap {
    domain: Domain,
    level: u8,
}

impl Default for AdventureMap {
    fn default() -> Self {
        Self {
            domain: Domain::ScratchLesson,
            level: 1,
        }
    }
}

pub(super) enum MapAction {
    Stage(Stage),
    Visit(MapDestination),
}

impl AdventureMap {
    pub fn visit(&mut self, Stage(domain, level, _): Stage) {
        self.domain = domain;
        self.level = level;
    }

    /// 広い画面は「左で島、右でステップ」、狭い画面は上から順に並べる
    #[allow(clippy::too_many_arguments)]
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        art: &AdventureArt,
        lessons: &[LessonMeta],
        progress: &Progress,
        hiragana: bool,
        shortcut_art: [&TextureHandle; 3],
        album_count: &str,
    ) -> Option<MapAction> {
        let full = ui.available_width();
        if full < 760.0 {
            self.islands(ui, art, progress, hiragana, true);
            ui.add_space(6.0);
            let stage = self.steps(ui, art, lessons, progress, hiragana);
            ui.add_space(10.0);
            let visit = map_shortcuts(ui, shortcut_art, album_count);
            return stage.map(MapAction::Stage).or(visit.map(MapAction::Visit));
        }

        let gap = 18.0;
        let side = (full * 0.30).clamp(250.0, 330.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let visit = ui
                .allocate_ui_with_layout(
                    egui::vec2(side, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(side);
                        self.islands(ui, art, progress, hiragana, false);
                        ui.add_space(10.0);
                        map_shortcuts(ui, shortcut_art, album_count)
                    },
                )
                .inner;
            let main = full - side - gap;
            let stage = ui
                .allocate_ui_with_layout(
                    egui::vec2(main, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(main);
                        self.steps(ui, art, lessons, progress, hiragana)
                    },
                )
                .inner;
            stage.map(MapAction::Stage).or(visit.map(MapAction::Visit))
        })
        .inner
    }

    fn islands(
        &mut self,
        ui: &mut Ui,
        art: &AdventureArt,
        progress: &Progress,
        hiragana: bool,
        compact: bool,
    ) {
        map_heading(
            ui,
            if hiragana {
                "しまを えらぶ"
            } else {
                "島を選ぶ"
            },
        );
        let mut picked = None;
        if compact {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.columns(Domain::ALL.len(), |cols| {
                for (domain, col) in Domain::ALL.into_iter().zip(cols) {
                    if island_tile(col, art, domain, self.domain == domain, hiragana) {
                        picked = Some(domain);
                    }
                }
            });
        } else {
            for domain in Domain::ALL {
                let total = progress.iter().filter(|stage| stage.0 == domain).count();
                if island_row(ui, art, domain, total, self.domain == domain, hiragana) {
                    picked = Some(domain);
                }
            }
        }
        if let Some(domain) = picked.filter(|&domain| domain != self.domain) {
            self.domain = domain;
            // 島を変えたら、まだ終わっていないレベルから見せる
            self.level = (1..=LEVELS)
                .find(|&level| !level_complete(progress, Stage(domain, level, 1)))
                .unwrap_or(1);
        }
    }

    fn steps(
        &mut self,
        ui: &mut Ui,
        art: &AdventureArt,
        lessons: &[LessonMeta],
        progress: &Progress,
        hiragana: bool,
    ) -> Option<Stage> {
        let accent = domain_accent(self.domain);
        let mut opened = None;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.domain.island_name(hiragana))
                    .size(22.0)
                    .strong()
                    .color(accent),
            );
            ui.columns(usize::from(LEVELS), |cols| {
                for (level, col) in (1..=LEVELS).zip(cols) {
                    let selected = level == self.level;
                    let earned = level_complete(progress, Stage(self.domain, level, 1));
                    let mark = if earned { "★ " } else { "" };
                    let label = RichText::new(format!("{mark}レベル {level}"))
                        .size(if col.available_width() < 90.0 {
                            13.0
                        } else {
                            15.0
                        })
                        .strong()
                        .color(if selected { Color32::WHITE } else { INK });
                    col.spacing_mut().button_padding.x = 2.0;
                    let mut button = egui::Button::new(label).corner_radius(10.0);
                    if selected {
                        button = button.fill(accent);
                    }
                    let size = egui::vec2(col.available_width(), 40.0);
                    let response = col
                        .add_sized(size, button)
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked() {
                        self.level = level;
                    }
                }
            });
            ui.label(RichText::new(level_focus(self.domain, self.level)).color(MUTED));
            let count = level_clears(progress, self.domain, self.level);
            if count == usize::from(STEPS) {
                ui.horizontal(|ui| {
                    ui.add(art.stamp(32.0));
                    ui.strong("ぼうけんスタンプ ゲット！");
                });
            } else {
                ui.add(
                    egui::ProgressBar::new(count as f32 / f32::from(STEPS))
                        .desired_height(8.0)
                        .fill(accent),
                );
                ui.label(
                    RichText::new(format!("{count} / {STEPS} クリア ・ ぜんぶで スタンプ"))
                        .size(13.0)
                        .color(MUTED),
                );
            }
            ui.add_space(2.0);

            let next = (1..=STEPS)
                .map(|step| Stage(self.domain, self.level, step))
                .find(|stage| !progress.contains(stage));
            ui.spacing_mut().item_spacing.y = 4.0;
            for lesson in lessons
                .iter()
                .filter(|lesson| lesson.domain == self.domain && lesson.level == self.level)
            {
                let stage = Stage(lesson.domain, lesson.level, lesson.step);
                if step_row(
                    ui,
                    lesson,
                    hiragana,
                    progress.contains(&stage),
                    next == Some(stage),
                ) {
                    opened = Some(stage);
                }
            }
        });
        opened
    }
}

fn map_heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(18.0).strong().color(INK));
}

fn level_focus(domain: Domain, level: u8) -> &'static str {
    let skills = match domain {
        Domain::ScratchLesson => [
            "おてほんと くらべながら、ブロックの ならべかたを かんがえる",
            "ペン、くりかえし、スコアで、おてほんを 少ない ブロックで つくる",
            "2つの おてほんから きまりを 見つけ、条件で うごきを かえる",
            "条件・くりかえし・リストを くみあわせて、2つの おてほんに あわせる",
        ],
        Domain::ComputationalThinking => [
            "いちばん みじかい 道を 見つけて、まちがった めいれいを なおす",
            "曲がる ところが 少ない 道を 見つけて、くりかえしで まとめる",
            "えだ道の カギを とって、とびらを 開ける",
            "条件分岐を つかい、同じ 命令で 2コースを 解く",
        ],
        Domain::InfoDesign => [
            "カードを 数えて 棒グラフを つくり、ふせた カードを あてる",
            "てがかりを 組みあわせて、絵グラフの 数を あてる",
            "まえとの ちがいから 折れ線グラフを つくり、変化を よむ",
            "円・帯・散布図を 使い分け、割合や 2つの 数の 関係を よむ",
        ],
        Domain::DeviceAndData => [
            "電源の げんいんさがし、しゃしんの 構図、かさねぬりの もよう",
            "ファイルの わけかたの きまりと、動画の 場面の 順番",
            "数を はんいで まとめ、最頻値・中央値・平均を 見つける",
            "条件で 集計し、人数が ちがう グループの 割合を くらべる",
        ],
        Domain::MoralAndSecurity => [
            "身近な 場面で、安全な 行動を えらぶ",
            "行動を えらび、判断の てがかりを 見つける",
            "あやしい 場面で、理由と 次の 対応を 考える",
            "SNSの 場面で、根拠を たしかめて 対応を くみたてる",
        ],
    };
    skills[usize::from(level - 1)]
}

pub(super) enum MapStart {
    Play,
    Replay,
}

pub(super) fn world_banner(
    ui: &mut Ui,
    art: &AdventureArt,
    hiragana: bool,
    prompt: &str,
    main_label: &str,
    can_replay: bool,
) -> Option<MapStart> {
    let width = ui.available_width();
    let title = if hiragana {
        "５つのしまへ、ぼうけんに いこう！"
    } else {
        "５つの島へ、冒険に出かけよう！"
    };
    let dark = Color32::from_rgb(14, 63, 83);
    let compact = width < 760.0;
    let show_copy = |ui: &mut Ui| {
        ui.label(
            RichText::new(title)
                .size(if compact { 20.0 } else { 26.0 })
                .strong()
                .color(Color32::WHITE),
        );
        ui.label(RichText::new(prompt).color(Color32::from_rgb(221, 246, 248)));
        ui.horizontal_wrapped(|ui| {
            let play = pill_button(ui, main_label, Color32::from_rgb(251, 219, 142)).clicked();
            let replay = can_replay
                && ui
                    .add(
                        egui::Button::new(
                            RichText::new("はじめの たからさがし").color(Color32::WHITE),
                        )
                        .min_size(Vec2::splat(44.0))
                        .fill(dark)
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(126, 180, 190)))
                        .corner_radius(12.0),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked();
            if play {
                Some(MapStart::Play)
            } else if replay {
                Some(MapStart::Replay)
            } else {
                None
            }
        })
        .inner
    };
    if compact {
        egui::Frame::new()
            .fill(dark)
            .corner_radius(16.0)
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                show_copy(ui)
            })
            .inner
    } else {
        let height = 148.0;
        let rect = cover(ui, &art.world, height, 16.0);
        // 絵の上でも文字が読めるように、左側に濃い面を敷く
        let panel = egui::Rect::from_min_size(rect.min, egui::vec2(470.0, height));
        ui.painter().rect_filled(
            panel,
            egui::CornerRadius {
                nw: 16,
                sw: 16,
                ne: 0,
                se: 0,
            },
            dark.gamma_multiply(0.88),
        );
        let mut copy_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(panel.shrink2(egui::vec2(22.0, 14.0)))
                .layout(Layout::top_down(Align::Min)),
        );
        show_copy(&mut copy_ui)
    }
}

pub(super) enum MapDestination {
    Workshop,
    Marble,
    Album,
}

pub(super) fn map_shortcuts(
    ui: &mut Ui,
    images: [&TextureHandle; 3],
    album_count: &str,
) -> Option<MapDestination> {
    map_heading(ui, "ほかの あそび");
    let [workshop, marble, chest] = images;
    let shortcuts = [
        (
            MapDestination::Workshop,
            "ゲームを つくる",
            "宝さがし・しわけゲーム",
            workshop,
        ),
        (
            MapDestination::Marble,
            "ピコの 玉はこびラボ",
            "ブロックで 玉を はこぶ",
            marble,
        ),
        (MapDestination::Album, "たからずかん", album_count, chest),
    ];
    let mut opened = None;
    for (destination, title, caption, texture) in shortcuts {
        let (rect, response) = row(ui, 56.0, title, None);
        let tile = thumbnail_rect(rect);
        match destination {
            MapDestination::Workshop => paint_cover(ui, texture, tile, 8.0),
            MapDestination::Marble => egui::Image::new(texture)
                .uv(egui::Rect::from_min_max(
                    egui::pos2(0.20, 0.42),
                    egui::pos2(0.48, 0.84),
                ))
                .corner_radius(8.0)
                .paint_at(ui, tile),
            MapDestination::Album => {
                ui.painter()
                    .rect_filled(tile, 8.0, Color32::from_rgb(255, 234, 175));
                let side = tile.height() - 4.0;
                let chest = egui::Rect::from_center_size(tile.center(), Vec2::splat(side));
                paint_cover(ui, texture, chest, 8.0);
            }
        }
        row_text(ui, rect, tile.right() + 10.0, title, INK, caption);
        if response.clicked() {
            opened = Some(destination);
        }
    }
    opened
}

/// 一覧の1行。行全体が押せるボタンになる
fn row(
    ui: &mut Ui,
    height: f32,
    name: &str,
    accent: Option<Color32>,
) -> (egui::Rect, egui::Response) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, accent.is_some(), name)
    });
    let card = card_frame();
    let hot = response.hovered() || response.has_focus();
    let (fill, stroke) = match accent {
        Some(color) => (
            card.fill.lerp_to_gamma(color, 0.12),
            egui::Stroke::new(2.0, color),
        ),
        None if hot => (
            Color32::from_rgb(232, 243, 236),
            egui::Stroke::new(1.5, Color32::from_rgb(32, 119, 113)),
        ),
        None => (card.fill, card.stroke),
    };
    ui.painter()
        .rect(rect, 10.0, fill, stroke, egui::StrokeKind::Inside);
    (rect, response)
}

fn thumbnail_rect(row: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_size(
        row.min + Vec2::splat(6.0),
        egui::vec2(62.0, row.height() - 12.0),
    )
}

fn row_text(ui: &Ui, rect: egui::Rect, left: f32, title: &str, color: Color32, caption: &str) {
    let painter = ui.painter().with_clip_rect(rect);
    painter.text(
        egui::pos2(left, rect.center().y - 9.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(16.0),
        color,
    );
    painter.text(
        egui::pos2(left, rect.center().y + 12.0),
        egui::Align2::LEFT_CENTER,
        caption,
        egui::FontId::proportional(12.0),
        MUTED,
    );
}

pub(crate) fn cover(ui: &mut Ui, texture: &TextureHandle, height: f32, radius: f32) -> egui::Rect {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );
    paint_cover(ui, texture, rect, radius);
    rect
}

fn paint_cover(ui: &Ui, texture: &TextureHandle, rect: egui::Rect, radius: f32) {
    let source = texture.size_vec2();
    let scale = (rect.width() / source.x).max(rect.height() / source.y);
    let uv_size = (rect.size() / scale) / source;
    egui::Image::new(texture)
        .uv(egui::Rect::from_center_size(egui::pos2(0.5, 0.5), uv_size))
        .corner_radius(radius)
        .paint_at(ui, rect);
}

fn island_row(
    ui: &mut Ui,
    art: &AdventureArt,
    domain: Domain,
    total: usize,
    selected: bool,
    hiragana: bool,
) -> bool {
    let accent = domain_accent(domain);
    let name = domain.island_name(hiragana);
    let (rect, response) = row(ui, 56.0, name, selected.then_some(accent));
    let tile = thumbnail_rect(rect);
    paint_cover(ui, art.island(domain), tile, 8.0);
    row_text(
        ui,
        rect,
        tile.right() + 10.0,
        name,
        if selected { accent } else { INK },
        &format!("{total} / {} クリア", LEVELS * STEPS),
    );
    response.clicked()
}

/// 狭い画面用。5つの島を1段に収める
fn island_tile(
    ui: &mut Ui,
    art: &AdventureArt,
    domain: Domain,
    selected: bool,
    hiragana: bool,
) -> bool {
    let accent = domain_accent(domain);
    let name = domain.island_name(hiragana);
    let (rect, response) = row(ui, 88.0, name, selected.then_some(accent));
    let tile = egui::Rect::from_min_size(
        rect.min + Vec2::splat(4.0),
        egui::vec2(rect.width() - 8.0, 44.0),
    );
    paint_cover(ui, art.island(domain), tile, 7.0);
    let mut job = egui::text::LayoutJob::simple(
        name.trim_end_matches("しま")
            .trim_end_matches('島')
            .trim_end_matches('の')
            .to_owned(),
        egui::FontId::proportional(11.0),
        if selected { accent } else { INK },
        rect.width() - 6.0,
    );
    job.halign = Align::Center;
    let galley = ui.painter().layout_job(job);
    let top = tile.bottom() + (rect.bottom() - tile.bottom() - galley.size().y) / 2.0;
    ui.painter()
        .with_clip_rect(rect)
        .galley(egui::pos2(rect.center().x, top), galley, INK);
    response.clicked()
}

fn step_row(ui: &mut Ui, lesson: &LessonMeta, hiragana: bool, cleared: bool, next: bool) -> bool {
    let accent = domain_accent(lesson.domain);
    let title = lesson.display_title(hiragana);
    let (status, status_color) = if cleared {
        ("★ クリア", Color32::from_rgb(140, 92, 10))
    } else if next {
        ("あそぶ ▶", accent)
    } else {
        ("▶", MUTED)
    };
    let status = ui.painter().layout_no_wrap(
        status.to_owned(),
        egui::FontId::proportional(14.0),
        status_color,
    );
    let left = 48.0;
    let text_width = (ui.available_width() - left - status.size().x - 22.0).max(40.0);
    let text = ui.painter().layout(
        title.to_string(),
        egui::FontId::proportional(16.0),
        INK,
        text_width,
    );
    let height = (text.size().y + 14.0).max(44.0);
    let (rect, response) = row(ui, height, &title, next.then_some(accent));
    let center = egui::pos2(rect.left() + 25.0, rect.center().y);
    let filled = cleared || next;
    ui.painter().circle(
        center,
        14.0,
        if filled {
            accent
        } else {
            accent.gamma_multiply(0.12)
        },
        egui::Stroke::NONE,
    );
    ui.painter().text(
        center,
        egui::Align2::CENTER_CENTER,
        lesson.step,
        egui::FontId::proportional(15.0),
        if filled { Color32::WHITE } else { accent },
    );
    ui.painter().galley(
        egui::pos2(rect.left() + left, rect.center().y - text.size().y / 2.0),
        text,
        INK,
    );
    ui.painter().galley(
        egui::pos2(
            rect.right() - 12.0 - status.size().x,
            rect.center().y - status.size().y / 2.0,
        ),
        status,
        status_color,
    );
    response.clicked()
}

pub fn clear_banner(
    ui: &mut Ui,
    art: &AdventureArt,
    stamp_earned: bool,
    next: Option<Stage>,
) -> Option<Stage> {
    let mut opened = None;
    card_frame()
        .fill(Color32::from_rgb(255, 249, 224))
        .stroke(egui::Stroke::new(1.5, Color32::from_rgb(225, 178, 68)))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if stamp_earned {
                    ui.add(art.stamp(48.0));
                }
                let text = if stamp_earned {
                    "レベル クリア！ スタンプ ゲット！"
                } else {
                    "ミッション クリア！"
                };
                ui.label(
                    RichText::new(text)
                        .size(18.0)
                        .strong()
                        .color(Color32::from_rgb(116, 74, 9)),
                );
                if let Some(stage) = next {
                    let label = if stage.2 == 1 {
                        "つぎの レベルへ ▶"
                    } else {
                        "つぎの ステップへ ▶"
                    };
                    if pill_button(ui, label, domain_accent(stage.0)).clicked() {
                        opened = Some(stage);
                    }
                }
            });
        });
    opened
}
