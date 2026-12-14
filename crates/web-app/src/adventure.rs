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
        format!("joho-scratch-draft-{}-{}", self.1, self.2)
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

impl AdventureMap {
    pub fn visit(&mut self, Stage(domain, level, _): Stage) {
        self.domain = domain;
        self.level = level;
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        art: &AdventureArt,
        lessons: &[LessonMeta],
        progress: &Progress,
        hiragana: bool,
    ) -> Option<Stage> {
        ui.label(
            RichText::new(if hiragana {
                "しまを えらぶ"
            } else {
                "島を選ぶ"
            })
            .size(23.0)
            .strong(),
        );

        let columns = if ui.available_width() >= 960.0 {
            5
        } else if ui.available_width() >= 570.0 {
            3
        } else if ui.available_width() >= 350.0 {
            2
        } else {
            1
        };
        for islands in Domain::ALL.chunks(columns) {
            ui.columns(columns, |cols| {
                for (&domain, col) in islands.iter().zip(cols) {
                    let total = progress.iter().filter(|stage| stage.0 == domain).count();
                    if island_card(col, art, domain, total, self.domain == domain, hiragana) {
                        self.domain = domain;
                    }
                }
            });
        }

        ui.add_space(18.0);
        let accent = domain_accent(self.domain);
        let mut opened = None;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.domain.island_name(hiragana))
                    .size(24.0)
                    .strong()
                    .color(accent),
            );
            ui.label(RichText::new(island_description(self.domain)).color(MUTED));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for level in 1..=LEVELS {
                    let selected = level == self.level;
                    let earned = level_complete(progress, Stage(self.domain, level, 1));
                    let label = RichText::new(format!("レベル {level}")).strong();
                    let button = if earned {
                        egui::Button::image_and_text(art.stamp(20.0), label)
                    } else {
                        egui::Button::new(label)
                    };
                    if ui
                        .add(
                            button
                                .selected(selected)
                                .corner_radius(10.0)
                                .min_size(egui::vec2(78.0, 36.0)),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.level = level;
                    }
                }
            });
            ui.label(RichText::new(level_focus(self.domain, self.level)).color(MUTED));
            ui.add_space(4.0);

            let count = level_clears(progress, self.domain, self.level);
            let next = (1..=STEPS)
                .map(|step| Stage(self.domain, self.level, step))
                .find(|stage| !progress.contains(stage));
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::ProgressBar::new(count as f32 / f32::from(STEPS))
                        .desired_width(108.0)
                        .desired_height(9.0)
                        .fill(accent),
                );
                ui.label(
                    RichText::new(format!("{count} / {STEPS}"))
                        .strong()
                        .color(accent),
                );
                if let Some(stage) = next {
                    ui.label(RichText::new("12クリアで スタンプ").color(MUTED));
                    if pill_button(ui, &format!("ステップ {} へ ▶", stage.2), accent).clicked()
                    {
                        opened = Some(stage);
                    }
                } else {
                    ui.add(art.stamp(32.0));
                    ui.strong("ぼうけんスタンプ ゲット！");
                }
            });
        });

        let missions: Vec<_> = lessons
            .iter()
            .filter(|lesson| lesson.domain == self.domain && lesson.level == self.level)
            .collect();
        ui.add_space(10.0);
        let columns = if ui.available_width() >= 730.0 {
            3
        } else if ui.available_width() >= 470.0 {
            2
        } else {
            1
        };
        for row in missions.chunks(columns) {
            ui.columns(columns, |cols| {
                for (&lesson, col) in row.iter().zip(cols) {
                    let stage = Stage(lesson.domain, lesson.level, lesson.step);
                    if mission_card(col, lesson, hiragana, progress.contains(&stage)) {
                        opened = Some(stage);
                    }
                }
            });
        }
        opened
    }
}

fn island_description(domain: Domain) -> &'static str {
    match domain {
        Domain::ScratchLesson => "ブロックを つないで、ロボットの ピコを うごかそう。",
        Domain::ComputationalThinking => {
            "みちじゅんを かんがえて、ピコを めいろの ゴールへ みちびこう。"
        }
        Domain::InfoDesign => "しまの きろくを しらべて、グラフで わかりやすく つたえよう。",
        Domain::DeviceAndData => "カメラや パソコンを つかって、さつえいや おえかきに ちょうせん。",
        Domain::MoralAndSecurity => {
            "しゃしんや メッセージを どう あつかう？ おはなしの なかで えらんでみよう。"
        }
    }
}

fn level_focus(domain: Domain, level: u8) -> &'static str {
    let skills = match domain {
        Domain::ScratchLesson => [
            "ブロックを つないで、ピコを うごかす",
            "ペン、くりかえし、スコアを くみあわせる",
            "条件で 行き先を えらび、スコアを リストに きろくする",
            "同じ プログラムを、2つの 入力で テストする",
        ],
        Domain::ComputationalThinking => [
            "1マスずつの めいれいで 道を つなぐ",
            "くりかえしで、少ない ブロックに まとめる",
            "えだ道の カギを とって、とびらを 開ける",
            "条件分岐を つかい、同じ 命令で 2コースを 解く",
        ],
        Domain::InfoDesign => [
            "ものや できごとを 分け、棒グラフで 数を くらべる",
            "1つずつ 印に して、絵グラフで 数の 差を よむ",
            "日ごとの きろくを 折れ線グラフに して、変化を よむ",
            "円・帯・散布図を 使い分け、割合や 2つの 数の 関係を よむ",
        ],
        Domain::DeviceAndData => [
            "パソコン、カメラ、ペイントの つかい方",
            "ファイルの 整理と 動画の 編集",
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
        "５つのしまへ、\nぼうけんに いこう！"
    } else {
        "５つの島へ、\n冒険に出かけよう！"
    };
    let dark = Color32::from_rgb(14, 63, 83);
    let show_copy = |ui: &mut Ui, title: &str, title_size| {
        ui.label(
            RichText::new(title)
                .size(title_size)
                .strong()
                .color(Color32::WHITE),
        );
        ui.label(RichText::new(prompt).color(Color32::from_rgb(221, 246, 248)));
        ui.add_space(2.0);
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
    if width < 820.0 {
        egui::Frame::new()
            .fill(dark)
            .corner_radius(16.0)
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                cover(ui, &art.world, (width / 4.0).clamp(84.0, 155.0), 10.0);
                if width < 440.0 {
                    show_copy(ui, title, 25.0)
                } else {
                    show_copy(ui, &title.replace('\n', " "), 25.0)
                }
            })
            .inner
    } else {
        let height = (width / 4.05).clamp(214.0, 290.0);
        let rect = cover(ui, &art.world, height, 20.0);
        let copy = egui::Rect::from_min_size(
            rect.min + egui::vec2(28.0, 12.0),
            egui::vec2(396.0, height - 24.0),
        );
        let mut copy_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(copy)
                .layout(Layout::top_down(Align::Min)),
        );
        copy_ui.add_space((height - 207.0) / 2.0);
        show_copy(&mut copy_ui, title, (width / 29.0).clamp(30.0, 38.0))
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
    let compact = ui.available_width() < 720.0;
    let tight = ui.available_width() < 335.0;
    let workshop_title = if compact {
        "ゲームづくり"
    } else {
        "ゲームを つくる"
    };
    let marble_title = if compact {
        "玉はこびラボ"
    } else {
        "ピコの 玉はこびラボ"
    };
    let [workshop, marble, chest] = images;
    let shortcuts = [
        (
            MapDestination::Workshop,
            workshop_title,
            "宝さがし・港の しわけ",
            workshop,
        ),
        (
            MapDestination::Marble,
            marble_title,
            "ブロックで 玉を はこぶ",
            marble,
        ),
        (MapDestination::Album, "たからずかん", album_count, chest),
    ];
    let mut opened = None;
    ui.columns(3, |columns| {
        for ((destination, title, caption, texture), col) in shortcuts.into_iter().zip(columns) {
            let album = matches!(destination, MapDestination::Album);
            let tile = |ui: &mut Ui| {
                let side = if compact { 40.0 } else { 54.0 };
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
                match destination {
                    MapDestination::Workshop => paint_cover(ui, texture, rect, 8.0),
                    MapDestination::Marble => egui::Image::new(texture)
                        .uv(egui::Rect::from_min_max(
                            egui::pos2(0.20, 0.42),
                            egui::pos2(0.48, 0.84),
                        ))
                        .corner_radius(8.0)
                        .paint_at(ui, rect),
                    MapDestination::Album => {
                        ui.painter()
                            .rect_filled(rect, 8.0, Color32::from_rgb(255, 234, 175));
                        paint_cover(ui, texture, rect.shrink(3.0), 8.0);
                    }
                }
            };
            let label = |ui: &mut Ui| {
                ui.label(RichText::new(title).strong().color(INK).size(if tight {
                    12.0
                } else if compact {
                    14.0
                } else {
                    17.0
                }));
                if !compact || album {
                    ui.label(RichText::new(caption).color(MUTED).size(if compact {
                        11.0
                    } else {
                        13.0
                    }));
                } else {
                    ui.add_space(16.0);
                }
            };
            let response = card_frame()
                .inner_margin(egui::Margin::symmetric(if tight { 5 } else { 8 }, 8))
                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(209, 221, 212)))
                .show(col, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 4.0;
                    if compact {
                        ui.vertical_centered(|ui| {
                            tile(ui);
                            label(ui);
                        });
                    } else {
                        ui.horizontal(|ui| {
                            tile(ui);
                            ui.vertical(label);
                        });
                    }
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
            if response.hovered() || response.has_focus() {
                col.painter().rect_stroke(
                    response.rect,
                    14.0,
                    egui::Stroke::new(1.5, Color32::from_rgb(32, 119, 113)),
                    egui::StrokeKind::Inside,
                );
            }
            if response.clicked() {
                opened = Some(destination);
            }
        }
    });
    opened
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

fn island_card(
    ui: &mut Ui,
    art: &AdventureArt,
    domain: Domain,
    total: usize,
    selected: bool,
    hiragana: bool,
) -> bool {
    let accent = domain_accent(domain);
    let stroke = if selected {
        egui::Stroke::new(2.0, accent)
    } else {
        card_frame().stroke
    };
    let name = domain.island_name(hiragana);
    let response = card_frame()
        .inner_margin(egui::Margin::same(8))
        .stroke(stroke)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let height = (ui.available_width() * 0.55).clamp(70.0, 120.0);
            cover(ui, art.island(domain), height, 9.0);
            ui.add_sized(
                [ui.available_width(), 36.0],
                egui::Label::new(
                    RichText::new(name)
                        .color(if selected { accent } else { INK })
                        .size(15.0)
                        .strong(),
                )
                .wrap(),
            );
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{total} / {} クリア", LEVELS * STEPS))
                        .size(12.0)
                        .color(MUTED),
                );
                if selected {
                    ui.label(RichText::new("●").size(11.0).color(accent));
                }
            });
        })
        .response
        .interact(egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, name)
    });
    if response.hovered() || response.has_focus() {
        ui.painter().rect_stroke(
            response.rect,
            14.0,
            egui::Stroke::new(1.5, accent),
            egui::StrokeKind::Inside,
        );
    }
    response.clicked()
}

fn mission_card(ui: &mut Ui, lesson: &LessonMeta, hiragana: bool, cleared: bool) -> bool {
    let accent = domain_accent(lesson.domain);
    card_frame()
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{:02}", lesson.step))
                        .size(19.0)
                        .strong()
                        .color(accent),
                );
                ui.add_sized(
                    [ui.available_width(), 44.0],
                    egui::Label::new(RichText::new(lesson.display_title(hiragana)).strong()).wrap(),
                );
            });
            let label = if cleared {
                "★ クリアずみ・もういちど"
            } else {
                "あそぶ ▶"
            };
            ui.add_sized(
                [ui.available_width(), 32.0],
                egui::Button::new(RichText::new(label).strong().color(accent))
                    .fill(accent.gamma_multiply(0.09))
                    .stroke(egui::Stroke::NONE),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        })
        .inner
}

pub fn lesson_banner(
    ui: &mut Ui,
    art: &AdventureArt,
    Stage(domain, level, step): Stage,
    title: &str,
    hiragana: bool,
) {
    let accent = domain_accent(domain);
    card_frame()
        .inner_margin(egui::Margin::same(9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let image_width = (ui.available_width() * 0.26).clamp(92.0, 270.0);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(image_width, 76.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(image_width);
                        cover(ui, art.island(domain), 76.0, 10.0);
                    },
                );
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(domain.island_name(hiragana))
                            .strong()
                            .color(accent),
                    );
                    ui.label(RichText::new(title).strong().size(22.0));
                    ui.label(
                        RichText::new(format!("レベル {level}  /  ステップ {step}")).color(MUTED),
                    );
                });
            });
        });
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
