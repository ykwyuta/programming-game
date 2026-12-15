mod adventure;
mod audio;
mod block_editor;
mod data_lab;
mod device_lab;
mod graph_studio;
mod info_design;
mod minigames;
mod rewards;
mod scratch_intro;
mod scratch_puzzle;
mod storage;
mod theme;
mod thinking;
mod workshop;

use adventure::{AdventureArt, AdventureMap, MapAction, MapDestination, MapStart, Progress, Stage};
use audio::{VoiceCue, VoicePlayer};

use block_editor::BlockEditorState;
use curriculum::{Domain, LessonMeta, all_lessons, first_puzzles};
use eframe::egui;
use info_design::InfoDesignGame;
use device_lab::DeviceDataGame;
use minigames::MoralSecurityGame;
use rewards::{Reward, RewardDestination, TreasureAlbum};
use scratch_ast::{ProjectDef, Stmt};
use scratch_intro::{ScratchDraft, ScratchPlayback};
use scratch_puzzle::ScratchPuzzle;
use scratch_vm::ScratchVm;
use std::sync::Arc;
use theme::{
    ConfettiSystem, INK, MUTED, apply_storybook_theme, centered,
};
use thinking::ThinkingGame;
use workshop::{IntroAction, Workshop, WorkshopBonus, WorkshopGame, WorkshopRoute};

const JP_FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/MPLUSRounded1c-Regular.ttf");

fn setup_japanese_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "mplus_rounded".to_owned(),
        Arc::new(egui::FontData::from_static(JP_FONT_BYTES)),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "mplus_rounded".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, "mplus_rounded".to_owned());
    ctx.set_fonts(fonts);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icons/icon-192.png"))
            .expect("Failed to decode the app icon");
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 720.0])
            .with_title("じょうほうワールド大冒険！")
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "じょうほうワールド大冒険！",
        native_options,
        Box::new(|cc| {
            setup_japanese_font(&cc.egui_ctx);
            apply_storybook_theme(&cc.egui_ctx);
            Ok(Box::new(AppState::new()))
        }),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");
        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("Failed to find the_canvas_id")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("the_canvas_id was not a HtmlCanvasElement");
        eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| {
                    setup_japanese_font(&cc.egui_ctx);
                    apply_storybook_theme(&cc.egui_ctx);
                    Ok(Box::new(AppState::new()))
                }),
            )
            .await
            .expect("failed to start eframe");
    });
}

const PICO_BYTES: &[u8] = include_bytes!("../../../assets/images/pico_normal.jpg");
const BG_GRASSLAND_BYTES: &[u8] = include_bytes!("../../../assets/images/bg_grassland.jpg");
const KEY_BYTES: &[u8] = include_bytes!("../../../assets/images/workshop_treasure_key.png");
const CHEST_BYTES: &[u8] =
    include_bytes!("../../../assets/images/workshop_treasure_chest.png");
const BG_FOREST_BYTES: &[u8] = include_bytes!("../../../assets/images/bg_forest.jpg");

struct GameTextures {
    adventure: AdventureArt,
    pico: egui::TextureHandle,
    bg_grassland: egui::TextureHandle,
    bg_forest: egui::TextureHandle,
    key: egui::TextureHandle,
    chest: egui::TextureHandle,
}

fn decode_texture(
    ctx: &egui::Context,
    name: &str,
    bytes: &[u8],
    remove_white_bg: bool,
) -> egui::TextureHandle {
    let mut img = image::load_from_memory(bytes)
        .expect("Failed to decode embedded image")
        .to_rgba8();
    if remove_white_bg {
        for pixel in img.pixels_mut() {
            if pixel[0] > 238 && pixel[1] > 238 && pixel[2] > 238 {
                pixel[3] = 0;
            }
        }
    }
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
}

#[derive(Clone, Copy)]
enum Screen {
    WorldMap,
    FirstTreasure,
    Lesson(Stage),
    Workshop,
    Album,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum ScratchTab {
    Palette,
    Program,
}

impl ScratchTab {
    const OPTIONS: [(Self, &'static str); 2] = [
        (Self::Palette, "1 えらぶ"),
        (Self::Program, "2 ならべる"),
    ];
}

struct AppState {
    hiragana_mode: bool,
    screen: Screen,
    map: AdventureMap,
    map_scroll_to_top: bool,
    last_stage: Option<Stage>,
    workshop: Workshop,
    album: TreasureAlbum,
    album_return: Screen,
    lessons: Vec<LessonMeta>,
    cleared_steps: Progress,
    confetti: ConfettiSystem,
    voice: VoicePlayer,
    #[cfg(not(target_arch = "wasm32"))]
    welcome_played: bool,
    textures: Option<GameTextures>,
    // Scratchエディタ・VM状態
    blocks: Vec<Stmt>,
    draft: ScratchDraft,
    scratch_playback: ScratchPlayback,
    puzzle: ScratchPuzzle,
    editor: BlockEditorState,
    scratch_tab: ScratchTab,
    vm: ScratchVm,
    is_playing: bool,
    mission_cleared: bool,
    show_hint: bool,
    show_celebration: bool,
    awarded_stamp: Option<Stage>,
    // 他4領域ミニゲーム状態
    thinking_game: ThinkingGame,
    info_design_game: InfoDesignGame,
    device_data_game: DeviceDataGame,
    moral_game: MoralSecurityGame,
}

impl AppState {
    fn new() -> Self {
        let proj = ProjectDef::default();
        let vm = ScratchVm::from_project(&proj);
        let cleared_steps = adventure::load_progress();
        let workshop = Workshop::default();
        let album = TreasureAlbum::load(
            &cleared_steps,
            workshop.intro.opened_chest(),
            workshop.intro.completed(),
        );
        Self {
            hiragana_mode: true,
            screen: Screen::WorldMap,
            map: AdventureMap::default(),
            map_scroll_to_top: true,
            last_stage: adventure::last_stage(),
            workshop,
            album,
            album_return: Screen::WorldMap,
            lessons: all_lessons(),
            cleared_steps,
            confetti: ConfettiSystem::default(),
            voice: VoicePlayer::default(),
            #[cfg(not(target_arch = "wasm32"))]
            welcome_played: false,
            textures: None,
            blocks: Vec::new(),
            draft: ScratchDraft::default(),
            scratch_playback: ScratchPlayback::default(),
            puzzle: ScratchPuzzle::default(),
            editor: BlockEditorState::default(),
            scratch_tab: ScratchTab::Palette,
            vm,
            is_playing: false,
            mission_cleared: false,
            show_hint: false,
            show_celebration: false,
            awarded_stamp: None,
            thinking_game: ThinkingGame::default(),
            info_design_game: InfoDesignGame::default(),
            device_data_game: DeviceDataGame::default(),
            moral_game: MoralSecurityGame::default(),
        }
    }

    fn ensure_textures(&mut self, ctx: &egui::Context) {
        if self.textures.is_none() {
            self.textures = Some(GameTextures {
                adventure: AdventureArt::new(ctx),
                pico: decode_texture(ctx, "pico", PICO_BYTES, true),
                bg_grassland: decode_texture(ctx, "bg_grassland", BG_GRASSLAND_BYTES, false),
                bg_forest: decode_texture(ctx, "bg_forest", BG_FOREST_BYTES, false),
                key: decode_texture(ctx, "puzzle_key", KEY_BYTES, false),
                chest: decode_texture(ctx, "puzzle_chest", CHEST_BYTES, false),
            });
        }
    }

    fn rebuild_and_start_vm(&mut self, stage: Stage) {
        if stage.beginner_scratch() {
            self.vm = ScratchVm::from_project(&first_puzzles::project(stage.2, &self.blocks));
        } else {
            self.load_puzzle_vm(true);
        }
        self.scratch_playback = ScratchPlayback::new(stage);
        self.vm.start_green_flag();
        self.is_playing = true;
        self.mission_cleared = false;
        self.awarded_stamp = None;
    }

    fn reset_vm(&mut self, stage: Stage) {
        if stage.beginner_scratch() {
            self.vm = ScratchVm::from_project(&first_puzzles::project(stage.2, &[]));
        } else {
            self.load_puzzle_vm(false);
        }
        self.scratch_playback = ScratchPlayback::new(stage);
        self.is_playing = false;
        self.mission_cleared = false;
        self.awarded_stamp = None;
    }
}

impl eframe::App for AppState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ensure_textures(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        if !self.welcome_played {
            self.welcome_played = true;
            self.voice.guide(VoiceCue::Welcome);
        }
        if self.is_playing
            && let Screen::Lesson(stage) = self.screen
        {
            self.advance_scratch(ctx, stage);
        }

        self.render_top_bar(ctx);
        if let Screen::Lesson(stage) = self.screen {
            if !stage.beginner_scratch() && (self.show_celebration || self.mission_cleared) {
                self.render_clear_footer(ctx, stage);
            }
        }
        match self.screen {
            Screen::WorldMap => self.render_world_map(ctx),
            Screen::FirstTreasure => match self.workshop.show_intro(ctx, &mut self.voice) {
                IntroAction::Stay => {}
                action @ (IntroAction::FoundTreasure | IntroAction::CreatedCourse) => {
                    let reward = if matches!(action, IntroAction::CreatedCourse) {
                        Reward::Maker
                    } else {
                        Reward::Key
                    };
                    self.album.award([reward]);
                    self.confetti.burst(ctx.screen_rect().center());
                    ctx.request_repaint();
                }
                IntroAction::Blocks => self.open_stage(Stage::FIRST),
                IntroAction::Workshop => {
                    self.workshop.open_treasure();
                    self.voice.reset_guide();
                    self.screen = Screen::Workshop;
                }
            },
            Screen::Lesson(stage @ Stage(Domain::ScratchLesson, _, _)) => {
                let before = self.blocks.clone();
                if stage.beginner_scratch() {
                    self.render_beginner_scratch(ctx, stage);
                } else {
                    self.render_scratch_studio(ctx, stage);
                }
                if matches!(self.screen, Screen::Lesson(current) if current == stage) {
                    self.store_scratch_edits(ctx, stage, before);
                }
            }
            Screen::Lesson(stage) => self.render_minigame(ctx, stage),
            Screen::Workshop => {
                if let Some(clear) = self.workshop.show(ctx, &mut self.voice) {
                    let reward = match clear.game {
                        WorkshopGame::Treasure => Some(Reward::Shell),
                        WorkshopGame::Sorting => Some(Reward::Cargo),
                        WorkshopGame::Marble => None,
                    };
                    let bonus = clear.bonus.map(|bonus| match bonus {
                        WorkshopBonus::Shortcut => Reward::Shortcut,
                        WorkshopBonus::Forks => Reward::TwinKeys,
                        WorkshopBonus::AllSorted => Reward::SwiftShip,
                    });
                    self.album.award(
                        reward
                            .into_iter()
                            .chain(clear.tested_project.then_some(Reward::Maker))
                            .chain(clear.changed_project.then_some(Reward::MakerKit))
                            .chain(bonus),
                    );
                    self.confetti.burst(ctx.screen_rect().center());
                    self.voice.guide(VoiceCue::Clear);
                    ctx.request_repaint();
                }
            }
            Screen::Album => {
                if let Some(destination) =
                    self.album.show(ctx, &mut self.voice, &self.cleared_steps)
                {
                    self.open_reward_destination(destination);
                    ctx.request_repaint();
                }
            }
        }
        self.confetti.update_and_draw(ctx);
    }
}

impl AppState {
    fn open_reward_destination(&mut self, destination: RewardDestination) {
        self.voice.reset_guide();
        self.is_playing = false;
        match destination {
            RewardDestination::Intro => {
                if self.workshop.intro.completed() {
                    self.workshop.intro.restart();
                }
                self.screen = Screen::FirstTreasure;
            }
            RewardDestination::Lesson(stage) => self.open_stage(stage),
            RewardDestination::Workshop(route) => {
                self.workshop.open_route(route);
                self.screen = Screen::Workshop;
            }
        }
    }

    fn open_stage(&mut self, stage: Stage) {
        self.album.dismiss();
        let Stage(domain, level, step) = stage;
        self.map.visit(stage);
        self.last_stage = Some(stage);
        adventure::remember_stage(stage);
        self.mission_cleared = false;
        self.show_celebration = false;
        self.show_hint = false;
        self.awarded_stamp = None;
        self.is_playing = false;
        self.voice.reset_guide();
        match domain {
            Domain::ScratchLesson => {
                let (blocks, draft) = ScratchDraft::load(stage);
                self.blocks = blocks;
                self.draft = draft;
                self.open_puzzle(stage);
                self.reset_vm(stage);
            }
            Domain::ComputationalThinking => {
                self.thinking_game = ThinkingGame::for_stage(level, step);
            }
            Domain::InfoDesign => {
                self.info_design_game = InfoDesignGame::for_stage(level, step);
            }
            Domain::DeviceAndData => {
                self.device_data_game = DeviceDataGame::for_stage(level, step);
            }
            Domain::MoralAndSecurity => {
                self.moral_game = MoralSecurityGame::for_stage(level, step);
            }
        }
        self.screen = Screen::Lesson(stage);
    }

    fn record_clear(&mut self, ctx: &egui::Context, stage: Stage) {
        if self.cleared_steps.insert(stage) {
            if adventure::level_complete(&self.cleared_steps, stage) {
                self.awarded_stamp = Some(stage);
            }
            adventure::save_progress(&mut self.cleared_steps);
            self.album.award_from_progress(&self.cleared_steps);
            self.confetti.burst(ctx.screen_rect().center());
            self.voice
                .guide(if stage.0 == Domain::ScratchLesson && self.puzzle.many_inputs() {
                    VoiceCue::Guide("scratch.pass_two")
                } else {
                    VoiceCue::Clear
                });
        }
        ctx.request_repaint();
    }

    fn lesson_title(&self, Stage(domain, level, step): Stage) -> String {
        self.lessons
            .iter()
            .find(|lesson| lesson.domain == domain && lesson.level == level && lesson.step == step)
            .map(|lesson| lesson.display_title(self.hiragana_mode))
            .unwrap_or_else(|| domain.island_name(self.hiragana_mode).to_owned())
    }

    fn open_album(&mut self, from_award: bool) {
        self.album_return = self.screen;
        self.album.open(from_award);
        self.voice.reset_guide();
        self.screen = Screen::Album;
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let width = ctx.screen_rect().width();
        let compact = width < 620.0;
        let wide = width >= 970.0;
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(255, 253, 246))
                    .inner_margin(egui::Margin::symmetric(16, 8))
                    .stroke(egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgb(219, 224, 214),
                    )),
            )
            .show(ctx, |ui| {
                let (title, detail) = if let Screen::Lesson(stage) = self.screen {
                    let Stage(domain, level, step) = stage;
                    let island = domain.island_name(self.hiragana_mode);
                    (
                        self.lesson_title(stage),
                        if compact {
                            format!("レベル{level} ・ ステップ{step}")
                        } else {
                            format!("{island} ・ レベル{level} ・ ステップ{step}")
                        },
                    )
                } else {
                    let name = if self.hiragana_mode {
                        "じょうほうワールド だいぼうけん！"
                    } else {
                        "じょうほうワールド大冒険！"
                    };
                    (name.to_owned(), String::new())
                };
                let render_title = |ui: &mut egui::Ui| {
                    ui.label(
                        egui::RichText::new(&title)
                            .size(if compact { 17.0 } else { 20.0 })
                            .strong()
                            .color(INK),
                    );
                    if !detail.is_empty() {
                        ui.label(egui::RichText::new(&detail).size(13.0).color(MUTED));
                    }
                };
                let render_back = |ui: &mut egui::Ui, app: &mut Self| {
                    let from_album = matches!(app.screen, Screen::Album);
                    if !matches!(app.screen, Screen::WorldMap)
                        && ui
                            .add(
                                egui::Button::new(if from_album {
                                    "← あそびに もどる"
                                } else {
                                    "← マップ"
                                })
                                .min_size(egui::vec2(44.0, 44.0)),
                            )
                            .clicked()
                    {
                        app.voice.reset_guide();
                        if from_album {
                            app.screen = app.album_return;
                        } else {
                            app.album.dismiss();
                            app.screen = Screen::WorldMap;
                            app.map_scroll_to_top = true;
                            app.is_playing = false;
                            app.voice.guide(VoiceCue::Welcome);
                        }
                    }
                };
                let render_controls = |ui: &mut egui::Ui, app: &mut Self| {
                    ui.checkbox(&mut app.hiragana_mode, "ひらがな");
                    let mut enabled = app.voice.enabled;
                    if ui
                        .checkbox(&mut enabled, "おんせい")
                        .on_hover_text("VOICEVOX:ずんだもん")
                        .changed()
                    {
                        app.voice.set_enabled(enabled);
                    }
                    // ほかの画面には、その場の「きく」ボタンがある
                    if matches!(app.screen, Screen::WorldMap)
                        && ui
                            .add_enabled(
                                enabled,
                                egui::Button::new(if compact {
                                    "きく"
                                } else {
                                    "もういちど きく"
                                }),
                            )
                            .on_hover_text("ピコの おんせいを もういちど きく")
                            .clicked()
                    {
                        app.voice.replay();
                    }
                };
                if wide {
                    ui.horizontal(|ui| {
                        render_back(ui, self);
                        render_title(ui);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            render_controls(ui, self)
                        });
                    });
                } else {
                    ui.horizontal(|ui| {
                        render_back(ui, self);
                        render_controls(ui, self);
                    });
                    if !compact || matches!(self.screen, Screen::Lesson(_)) {
                        ui.horizontal_wrapped(render_title);
                    }
                }
                if !matches!(self.screen, Screen::Album) && self.album.award_banner(ui) {
                    self.open_album(true);
                }
            });
    }

    fn render_world_map(&mut self, ctx: &egui::Context) {
        let Some(textures) = &self.textures else {
            return;
        };
        let resume = adventure::resume_stage(self.last_stage, &self.cleared_steps);
        let continue_lessons = resume.is_some() || self.workshop.intro.completed();
        let continue_intro = self.workshop.intro.started() && !self.workshop.intro.completed();
        let resume_title = self.lesson_title(resume.unwrap_or(Stage::FIRST));
        let scroll_to_top = std::mem::take(&mut self.map_scroll_to_top);
        let mut play_intro = false;
        let mut replay_intro = false;
        let mut destination = None;
        let opened = egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .inner_margin(egui::Margin::symmetric(16, 14)),
            )
            .show(ctx, |ui| {
                let scroll = egui::ScrollArea::vertical()
                    .id_salt("adventure_map")
                    .auto_shrink([false, false]);
                let scroll = if scroll_to_top {
                    scroll.vertical_scroll_offset(0.0)
                } else {
                    scroll
                };
                scroll
                    .show(ui, |ui| {
                        let width = ui.available_width().min(1120.0);
                        ui.vertical_centered(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(width);
                                    let mut open_lesson = None;
                                    let begins_with_treasure = continue_intro || !continue_lessons;
                                    let main_label = if continue_intro || continue_lessons {
                                        "つづきから ▶"
                                    } else {
                                        "はじめて あそぶ ▶"
                                    };
                                    let prompt = if begins_with_treasure {
                                        "ピコと たからばこを あけよう！"
                                    } else {
                                        &resume_title
                                    };
                                    match adventure::world_banner(
                                        ui,
                                        &textures.adventure,
                                        self.hiragana_mode,
                                        prompt,
                                        main_label,
                                        !begins_with_treasure,
                                    ) {
                                        Some(MapStart::Play) if begins_with_treasure => {
                                            play_intro = true;
                                        }
                                        Some(MapStart::Play) => {
                                            open_lesson = Some(resume.unwrap_or(Stage::FIRST));
                                        }
                                        Some(MapStart::Replay) => {
                                            play_intro = true;
                                            replay_intro = self.workshop.intro.completed();
                                        }
                                        None => {}
                                    }
                                    ui.add_space(8.0);
                                    let action = self.map.show(
                                        ui,
                                        &textures.adventure,
                                        &self.lessons,
                                        &self.cleared_steps,
                                        self.hiragana_mode,
                                        self.workshop.map_art(ctx),
                                        &self.album.map_count(),
                                    );
                                    match action {
                                        Some(MapAction::Stage(stage)) => {
                                            open_lesson = open_lesson.or(Some(stage));
                                        }
                                        Some(MapAction::Visit(place)) => destination = Some(place),
                                        None => {}
                                    }
                                    open_lesson
                                },
                            )
                            .inner
                        })
                        .inner
                    })
                    .inner
            })
            .inner;
        if let Some(stage) = opened {
            self.open_stage(stage);
            ctx.request_repaint();
        } else if play_intro {
            if replay_intro {
                self.workshop.intro.restart();
            }
            self.screen = Screen::FirstTreasure;
            self.voice.reset_guide();
            ctx.request_repaint();
        } else if let Some(destination) = destination {
            match destination {
                MapDestination::Workshop => {
                    self.workshop.open();
                    self.screen = Screen::Workshop;
                    self.voice.reset_guide();
                }
                MapDestination::Marble => self
                    .open_reward_destination(RewardDestination::Workshop(WorkshopRoute::Marble)),
                MapDestination::Album => self.open_album(false),
            }
            ctx.request_repaint();
        }
    }

    fn render_minigame(&mut self, ctx: &egui::Context, stage: Stage) {
        let Stage(domain, level, step) = stage;
        let cleared = egui::CentralPanel::default()
            .show(ctx, |ui| {
                egui::ScrollArea::both()
                    .id_salt(stage)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let max_width = match domain {
                            Domain::ComputationalThinking | Domain::InfoDesign => 1080.0,
                            _ => 820.0,
                        };
                        centered(ui, max_width, |ui| match domain {
                            Domain::ComputationalThinking => {
                                self.thinking_game.ui(ui, &mut self.voice)
                            }
                            Domain::InfoDesign => {
                                self.info_design_game.ui(ui, &mut self.voice)
                            }
                            Domain::DeviceAndData => self.device_data_game.ui(ui, &mut self.voice),
                            Domain::MoralAndSecurity => {
                                self.moral_game.ui(ui, level, step, &mut self.voice)
                            }
                            Domain::ScratchLesson => false,
                        })
                    })
                    .inner
            })
            .inner;
        if cleared && !self.show_celebration {
            self.record_clear(ctx, stage);
        }
        if cleared != self.show_celebration {
            self.show_celebration = cleared;
            if !cleared {
                self.awarded_stamp = None;
            }
            ctx.request_repaint();
        }
    }

    fn render_clear_footer(&mut self, ctx: &egui::Context, stage: Stage) {
        let Some(textures) = &self.textures else {
            return;
        };
        let opened = egui::TopBottomPanel::bottom("clear_footer")
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(8)))
            .show(ctx, |ui| {
                adventure::clear_banner(
                    ui,
                    &textures.adventure,
                    self.awarded_stamp == Some(stage),
                    stage.next(),
                )
            })
            .inner;
        if let Some(next) = opened {
            self.open_stage(next);
        }
    }

    fn paint_backdrop(&self, painter: &egui::Painter, rect: egui::Rect, forest: bool) {
        let Some(textures) = &self.textures else {
            painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(230, 245, 255));
            return;
        };
        let texture = if forest {
            &textures.bg_forest
        } else {
            &textures.bg_grassland
        };
        let source = texture.size_vec2();
        let fit = (rect.width() / source.x).max(rect.height() / source.y);
        let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.5), rect.size() / (source * fit));
        painter.image(texture.id(), rect, uv, egui::Color32::WHITE);
    }
}
