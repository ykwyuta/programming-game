mod harbor;
mod intro;
mod marble;
mod treasure;

use crate::adventure::cover;
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{INK, MUTED, card_frame, pill_button, voice_button};
use eframe::egui::{self, Color32, RichText, TextureHandle, Ui};
use serde::{Serialize, de::DeserializeOwned};

const TREASURE: Color32 = Color32::from_rgb(130, 75, 25);
const HARBOR: Color32 = Color32::from_rgb(25, 103, 117);

pub(super) struct Workshop {
    page: Page,
    pub intro: intro::TreasureIntro,
    treasure: treasure::TreasureDesk,
    harbor: harbor::HarborDesk,
    marble: marble::MarbleDesk,
    art: Option<WorkshopArt>,
    reset_scroll: bool,
}

pub(super) use intro::IntroAction;

pub(super) enum WorkshopGame {
    Treasure,
    Harbor,
    Marble,
}

#[derive(Clone, Copy)]
pub(crate) enum WorkshopRoute {
    Treasure,
    ShortTreasure,
    Forks,
    TreasureEditor,
    Harbor,
    HarborChallenge,
    Marble,
}

pub(super) enum WorkshopBonus {
    Shortcut,
    Forks,
    Flawless,
}

pub(super) struct WorkshopClear {
    pub game: WorkshopGame,
    pub tested_project: bool,
    pub changed_project: bool,
    pub bonus: Option<WorkshopBonus>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Page {
    Lobby,
    Treasure,
    Harbor,
    Marble,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Mode {
    Sample,
    Edit,
    Test,
}

struct WorkshopArt {
    cove: TextureHandle,
    wharf: TextureHandle,
    key: TextureHandle,
    chest: TextureHandle,
    crate_box: TextureHandle,
    boat: TextureHandle,
    marble: marble::MarbleArt,
}

impl WorkshopArt {
    fn new(ctx: &egui::Context) -> Self {
        macro_rules! load {
            ($filename:literal) => {
                crate::decode_texture(
                    ctx,
                    $filename,
                    include_bytes!(concat!("../../../../assets/images/", $filename)),
                    false,
                )
            };
        }
        Self {
            cove: load!("workshop_treasure_cove.jpg"),
            wharf: load!("workshop_harbor_wharf.jpg"),
            key: load!("workshop_treasure_key.png"),
            chest: load!("workshop_treasure_chest.png"),
            crate_box: load!("workshop_harbor_crate.png"),
            boat: load!("workshop_harbor_boat.png"),
            marble: marble::MarbleArt::new(ctx),
        }
    }
}

impl Default for Workshop {
    fn default() -> Self {
        Self {
            page: Page::Lobby,
            intro: intro::TreasureIntro::default(),
            treasure: treasure::TreasureDesk::default(),
            harbor: harbor::HarborDesk::default(),
            marble: marble::MarbleDesk::default(),
            art: None,
            reset_scroll: false,
        }
    }
}

impl Workshop {
    pub(super) fn map_art(&mut self, ctx: &egui::Context) -> [&TextureHandle; 3] {
        let art = self.art.get_or_insert_with(|| WorkshopArt::new(ctx));
        [&art.cove, &art.marble.header, &art.chest]
    }

    pub(super) fn open(&mut self) {
        self.page = Page::Lobby;
        self.reset_scroll = true;
    }

    pub(super) fn open_treasure(&mut self) {
        self.open_route(WorkshopRoute::TreasureEditor);
    }

    pub(super) fn open_route(&mut self, route: WorkshopRoute) {
        use WorkshopRoute::*;
        self.reset_scroll = true;
        self.page = match route {
            Treasure | ShortTreasure | Forks | TreasureEditor => {
                match route {
                    Treasure => self.treasure.open_sample(treasure::TreasureCourse::KeyPath),
                    ShortTreasure => self.treasure.open_sample(treasure::TreasureCourse::Short),
                    Forks => self.treasure.open_sample(treasure::TreasureCourse::Forks),
                    _ => self.treasure.open_editor(),
                }
                Page::Treasure
            }
            Harbor | HarborChallenge => {
                self.harbor.open_sample(if matches!(route, Harbor) {
                    harbor::HarborCourse::Colors
                } else {
                    harbor::HarborCourse::Challenge
                });
                Page::Harbor
            }
            Marble => {
                self.marble.return_to_course();
                Page::Marble
            }
        };
    }

    pub(super) fn show_intro(
        &mut self,
        ctx: &egui::Context,
        voice: &mut VoicePlayer,
    ) -> IntroAction {
        let art = self.art.get_or_insert_with(|| WorkshopArt::new(ctx));
        egui::CentralPanel::default()
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("first_treasure")
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width().min(570.0), 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| self.intro.show(ui, art, voice),
                            )
                            .inner
                        })
                        .inner
                    })
                    .inner
            })
            .inner
    }

    pub(super) fn show(
        &mut self,
        ctx: &egui::Context,
        voice: &mut VoicePlayer,
    ) -> Option<WorkshopClear> {
        let reset_scroll = std::mem::take(&mut self.reset_scroll);
        let art = self.art.get_or_insert_with(|| WorkshopArt::new(ctx));
        let view = match self.page {
            Page::Lobby => None,
            Page::Treasure => Some((self.treasure.mode(), self.treasure.course_id())),
            Page::Harbor => Some((self.harbor.mode(), self.harbor.course_id())),
            Page::Marble => Some((Mode::Sample, self.marble.course_id())),
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(14)))
            .show(ctx, |ui| {
                let scroll = egui::ScrollArea::vertical()
                    .id_salt(("workshop", self.page, view))
                    .auto_shrink([false, false]);
                let scroll = if reset_scroll {
                    scroll.vertical_scroll_offset(0.0)
                } else {
                    scroll
                };
                scroll
                    .show(ui, |ui| {
                        let width = ui.available_width().min(1130.0);
                        ui.vertical_centered(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(width);
                                    if self.page != Page::Lobby
                                        && ui.button("← ゲームを えらぶ").clicked()
                                    {
                                        self.page = Page::Lobby;
                                    }
                                    match self.page {
                                        Page::Lobby => {
                                            if let Some(page) = lobby(ui, art, voice) {
                                                self.page = page;
                                                ui.ctx().request_repaint();
                                            }
                                            None
                                        }
                                        Page::Treasure => self.treasure.show(ui, art, voice),
                                        Page::Harbor => self.harbor.show(ui, art, voice),
                                        Page::Marble => self.marble.show(ui, &art.marble, voice),
                                    }
                                },
                            )
                            .inner
                        })
                        .inner
                    })
                    .inner
            })
            .inner
    }
}

fn lobby(ui: &mut Ui, art: &WorkshopArt, voice: &mut VoicePlayer) -> Option<Page> {
    let cue = VoiceCue::Guide("workshop.lobby");
    voice.guide(cue);
    ui.label(
        RichText::new("ゲームを つくる")
            .size(34.0)
            .strong()
            .color(INK),
    );
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(
            MUTED,
            "みほんで あそぶ → ルールを かえる → じぶんの ゲームで あそぶ",
        );
        voice_button(ui, voice, cue, "▶ きく");
    });
    ui.add_space(8.0);
    let mut opened = None;
    let mut cards = |ui: &mut Ui, page| {
        let (name, text, texture, accent) = match page {
            Page::Treasure => (
                "ピコの たからさがし",
                "カギや かべを おいて、めいれいで すすめる コースを つくろう。",
                &art.cove,
                TREASURE,
            ),
            Page::Harbor => (
                "みなとの にもつの しわけ",
                "いろや おもさで にもつを わける、ふねの ルールを つくろう。",
                &art.wharf,
                HARBOR,
            ),
            Page::Marble => (
                "ピコの 玉はこびラボ",
                "関数と スプライトで 玉を はこぼう。じぶんの ステージも つくれるよ。",
                &art.marble.header,
                HARBOR,
            ),
            Page::Lobby => unreachable!(),
        };
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            cover(
                ui,
                texture,
                (ui.available_width() * 0.42).clamp(115.0, 215.0),
                10.0,
            );
            ui.label(RichText::new(name).size(24.0).strong().color(accent));
            ui.label(text);
            if pill_button(ui, "この ゲームへ ▶", accent).clicked() {
                opened = Some(page);
            }
        });
    };
    if ui.available_width() >= 650.0 {
        ui.columns(2, |columns| {
            cards(&mut columns[0], Page::Treasure);
            cards(&mut columns[1], Page::Harbor);
        });
    } else {
        cards(ui, Page::Treasure);
        cards(ui, Page::Harbor);
    }
    cards(ui, Page::Marble);
    ui.colored_label(MUTED, RichText::new("VOICEVOX:ずんだもん").size(12.0));
    opened
}

fn project_header(ui: &mut Ui, title: &str, art: &TextureHandle, accent: Color32) {
    card_frame()
        .inner_margin(egui::Margin::same(9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            cover(
                ui,
                art,
                (ui.available_width() / 7.0).clamp(100.0, 155.0),
                10.0,
            );
            ui.label(RichText::new(title).size(26.0).strong().color(accent));
        });
}

fn play_tabs(ui: &mut Ui, mode: Mode) -> Option<Mode> {
    ui.horizontal_wrapped(|ui| {
        let mut requested = None;
        for (tab, title) in [
            (Mode::Sample, "みほんで あそぶ"),
            (Mode::Edit, "じぶんで つくる"),
        ] {
            if ui.selectable_label(mode == tab, title).clicked() && mode != tab {
                requested = Some(tab);
            }
        }
        if mode == Mode::Test {
            ui.strong("ためしあそび");
        }
        requested
    })
    .inner
}

trait Blueprint: Default + Serialize + DeserializeOwned {
    const KEY: &'static str;

    fn well_formed(&self) -> bool;

    fn code(&self) -> String {
        format!(
            "{}:{}",
            Self::KEY,
            serde_json::to_string(self).expect("serializable project")
        )
    }

    fn from_code(code: &str) -> Option<Self> {
        if code.len() > 12_000 {
            return None;
        }
        let (key, json) = code.trim().split_once(':')?;
        if key != Self::KEY {
            return None;
        }
        let plan: Self = serde_json::from_str(json).ok()?;
        plan.well_formed().then_some(plan)
    }
}

fn load_project<P: Blueprint>() -> P {
    crate::storage::read_text(P::KEY)
        .as_deref()
        .and_then(P::from_code)
        .unwrap_or_default()
}

fn save_project<P: Blueprint>(plan: &P) -> bool {
    crate::storage::write_text(P::KEY, &plan.code())
}

#[derive(Default)]
struct Transfer {
    input: String,
    notice: &'static str,
    copied: bool,
}

impl Transfer {
    fn show<P: Blueprint>(&mut self, ui: &mut Ui, plan: &mut P) -> bool {
        ui.collapsing("コードで ゲームを わたす", |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("いまの 作品コードを コピー").clicked() {
                    let code = plan.code();
                    ui.ctx().copy_text(code.clone());
                    self.input = code;
                    self.copied = true;
                    self.notice = "コードを コピーしました。下の 欄からも 選べます。";
                }
            });
            ui.label("コードを はりつけて、いまの 作品と 入れかえられます。");
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.input)
                    .char_limit(12_000)
                    .hint_text("作品コード")
                    .desired_width(ui.available_width().min(480.0)),
            );
            if response.changed() {
                self.copied = false;
                self.notice = "";
            }
            let mut imported = false;
            if ui
                .add_enabled(
                    !self.copied && !self.input.trim().is_empty(),
                    egui::Button::new("コードの 作品と 入れかえる"),
                )
                .clicked()
            {
                if let Some(other) = P::from_code(&self.input) {
                    *plan = other;
                    imported = true;
                    self.input.clear();
                    self.notice = "作品を 読みこみました。";
                } else {
                    self.notice = "この ゲームの 作品コードを たしかめてください。";
                }
            }
            if !self.notice.is_empty() {
                ui.colored_label(MUTED, self.notice);
            }
            imported
        })
        .body_returned
        .unwrap_or_default()
    }
}
