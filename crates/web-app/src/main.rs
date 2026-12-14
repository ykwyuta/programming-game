mod adventure;
mod audio;
mod block_editor;
mod data_lab;
mod graph_studio;
mod info_design;
mod minigames;
mod rewards;
mod scratch_intro;
mod storage;
mod theme;
mod thinking;
mod workshop;

use adventure::{AdventureArt, AdventureMap, MapAction, MapDestination, MapStart, Progress, Stage};
use audio::{VoiceCue, VoicePlayer};

use block_editor::BlockEditorState;
use curriculum::{Domain, LessonMeta, all_lessons, check_scratch_mission, scratch_missions};
use eframe::egui;
use info_design::InfoDesignGame;
use minigames::{DeviceDataGame, MoralSecurityGame};
use rewards::{Reward, RewardDestination, TreasureAlbum};
use scratch_ast::{HatBlock, ProjectDef, Script, Stmt};
use scratch_intro::{ScratchDraft, ScratchPlayback};
use scratch_vm::ScratchVm;
use std::sync::Arc;
use theme::{
    ConfettiSystem, INK, MUTED, PicoMood, apply_storybook_theme, centered, draw_pico_guide, pill_button,
    section_title, voice_button,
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
const BG_FOREST_BYTES: &[u8] = include_bytes!("../../../assets/images/bg_forest.jpg");

struct GameTextures {
    adventure: AdventureArt,
    pico: egui::TextureHandle,
    bg_grassland: egui::TextureHandle,
    bg_forest: egui::TextureHandle,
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
    Stage,
}

impl ScratchTab {
    const OPTIONS: [(Self, &'static str); 3] = [
        (Self::Palette, "1 えらぶ"),
        (Self::Program, "2 ならべる"),
        (Self::Stage, "3 うごかす"),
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
    editor: BlockEditorState,
    scratch_tab: ScratchTab,
    vm: ScratchVm,
    is_playing: bool,
    mission_cleared: bool,
    alternate_failed: bool,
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
            editor: BlockEditorState::default(),
            scratch_tab: ScratchTab::Palette,
            vm,
            is_playing: false,
            mission_cleared: false,
            alternate_failed: false,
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
            });
        }
    }

    fn rebuild_and_start_vm(&mut self, Stage(_, level, step): Stage) {
        let proj = if level >= 2 {
            scratch_missions::project(level, step, &self.blocks)
        } else {
            let mut proj = ProjectDef::default();
            proj.sprites[0].scripts.push(Script {
                hat: HatBlock::WhenFlagClicked,
                body: self.blocks.clone(),
            });
            proj
        };
        self.vm = ScratchVm::from_project(&proj);
        self.scratch_playback = ScratchPlayback::default();
        self.vm.start_green_flag();
        self.is_playing = true;
        self.mission_cleared = false;
        self.alternate_failed = false;
        self.awarded_stamp = None;
    }

    fn reset_vm(&mut self, Stage(_, level, step): Stage) {
        let proj = if level >= 2 {
            scratch_missions::project(level, step, &[])
        } else {
            ProjectDef::default()
        };
        self.vm = ScratchVm::from_project(&proj);
        self.scratch_playback = ScratchPlayback::default();
        self.is_playing = false;
        self.mission_cleared = false;
        self.alternate_failed = false;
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
                self.editor = BlockEditorState::for_draft(&blocks);
                self.blocks = blocks;
                self.draft = draft;
                self.scratch_tab = ScratchTab::Palette;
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

    fn check_scratch_clear(&mut self, ctx: &egui::Context, stage: Stage) {
        if !self.mission_cleared
            && check_scratch_mission(stage.1, stage.2, &self.vm)
                .is_some_and(|mission| mission.cleared)
        {
            if stage.1 == 4 {
                let passed = scratch_missions::alternate_vm(stage.2, &self.vm).is_some_and(
                    |mut alternate| {
                        for _ in 0..120 {
                            if !alternate.is_running() {
                                break;
                            }
                            alternate.step_frame(1.0 / 30.0);
                        }
                        check_scratch_mission(stage.1, stage.2, &alternate)
                            .is_some_and(|mission| mission.cleared)
                    },
                );
                if !passed {
                    self.alternate_failed = true;
                    ctx.request_repaint();
                    return;
                }
            }
            self.mission_cleared = true;
            self.record_clear(ctx, stage);
        }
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
                .guide(if matches!(stage, Stage(Domain::ScratchLesson, 4, _)) {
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
                                self.info_design_game.ui(ui, level, step, &mut self.voice)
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

    fn render_scratch_studio(&mut self, ctx: &egui::Context, stage: Stage) {
        let Stage(_, level, step) = stage;
        egui::TopBottomPanel::top("mission_bar")
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(8)))
            .show(ctx, |ui| {
                let status = check_scratch_mission(level, step, &self.vm);
                let mission_text = status
                    .as_ref()
                    .map(|s| s.description)
                    .unwrap_or("ブロックを つなげて ピコを うごかしてみよう！");
                let hint_text = status
                    .as_ref()
                    .map(|s| s.hint)
                    .unwrap_or("ヒント：すきな ブロックを つなげて スタートをおそう！");
                let (mood, guide_msg, cue) = if self.mission_cleared && level == 4 {
                    (PicoMood::Happy, "2つの 入力で テストに 合格したよ！", VoiceCue::Guide("scratch.pass_two"))
                } else if self.mission_cleared {
                    (PicoMood::Happy, "やったね！ ピコの ミッション クリア！", VoiceCue::Clear)
                } else if self.show_hint {
                    (PicoMood::Normal, hint_text, VoiceCue::Stage("scratch.hint", level, step))
                } else if self.alternate_failed {
                    (PicoMood::Surprised, "画面の 入力では せいかい！ ちがう 入力では うまく いかなかったよ。もう 一方の 中身も たしかめよう。", VoiceCue::Guide("scratch.alternate_failed"))
                } else if self.vm.executed_steps > 0 && !self.vm.is_running() {
                    (PicoMood::Normal, "おだいと ピコの うごきを くらべよう。「ヒントを みる」も おせるよ。", VoiceCue::Guide("scratch.retry"))
                } else {
                    (PicoMood::Normal, mission_text, VoiceCue::Stage("scratch.task", level, step))
                };
                draw_pico_guide(ui, mood, guide_msg, &mut self.voice, cue);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(if self.show_hint {
                            "おだいに もどす"
                        } else {
                            "ヒントを みる"
                        })
                        .clicked()
                    {
                        self.show_hint = !self.show_hint;
                    }
                    voice_button(ui, &mut self.voice, VoiceCue::ScratchControls, "そうさを きく");
                });
            });

        if ctx.screen_rect().width() < 870.0 {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (tab, label) in ScratchTab::OPTIONS {
                        ui.selectable_value(&mut self.scratch_tab, tab, label);
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt((stage, self.scratch_tab))
                    .show(ui, |ui| match self.scratch_tab {
                        ScratchTab::Palette => self.editor.show_palette(
                            ui,
                            &mut self.blocks,
                            self.hiragana_mode,
                            level,
                            false,
                        ),
                        ScratchTab::Program => self.render_scratch_workspace(ui),
                        ScratchTab::Stage => self.render_scratch_stage(ui, ctx, stage),
                    });
            });
            return;
        }

        let side_frame =
            egui::Frame::side_top_panel(&ctx.style()).inner_margin(egui::Margin::same(8));
        egui::SidePanel::left("palette_panel")
            .frame(side_frame)
            .default_width(250.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.editor
                        .show_palette(ui, &mut self.blocks, self.hiragana_mode, level, true);
                });
            });
        let stage_width = (ctx.screen_rect().width() * 0.35).clamp(265.0, 420.0);
        egui::SidePanel::right("stage_panel")
            .frame(side_frame)
            .default_width(stage_width)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .show(ui, |ui| self.render_scratch_stage(ui, ctx, stage));
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.render_scratch_workspace(ui));
        });
    }

    fn render_scratch_workspace(&mut self, ui: &mut egui::Ui) {
        section_title(ui, 2, "たてに ならべる");
        ui.horizontal_wrapped(|ui| {
            self.scratch_undo_button(ui);
            self.editor.workspace_actions(ui, &mut self.blocks);
        });
        self.editor.show_workspace(
            ui,
            &mut self.blocks,
            self.vm.active_block_id.as_deref(),
            self.hiragana_mode,
        );
    }

    fn render_scratch_stage(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, stage: Stage) {
        section_title(ui, 3, "うごかす");
        ui.horizontal_wrapped(|ui| {
            if pill_button(ui, "▶ スタート", egui::Color32::from_rgb(38, 184, 124)).clicked()
            {
                self.rebuild_and_start_vm(stage);
            }
            if pill_button(ui, "⏭ 1つずつ", egui::Color32::from_rgb(232, 240, 233)).clicked()
            {
                if !self.vm.is_running() {
                    self.rebuild_and_start_vm(stage);
                    self.is_playing = false;
                }
                self.vm.step_single_instruction();
                self.check_scratch_clear(ctx, stage);
            }
            if pill_button(ui, "■ リセット", egui::Color32::from_rgb(232, 240, 233)).clicked() {
                self.reset_vm(stage);
            }
        });
        self.render_scratch_scene(ui, ctx, stage);
    }

    fn render_scratch_scene(&self, ui: &mut egui::Ui, ctx: &egui::Context, stage: Stage) {
        let Stage(_, level, step) = stage;
        let width = ui.available_width().min(400.0);
        let scale = width / 400.0;
        let height = if stage.beginner_scratch() {
            (width * 0.47).max(128.0)
        } else {
            width * 0.75
        };
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        let painter = ui.painter_at(rect);

        // 背景描画（生成したリッチな背景画像を使用）
        if let Some(ref tex) = self.textures {
            let bg_tex = match self.vm.backdrop.as_str() {
                "もり" => &tex.bg_forest,
                _ => &tex.bg_grassland,
            };
            let source = bg_tex.size_vec2();
            let fit = (rect.width() / source.x).max(rect.height() / source.y);
            let uv =
                egui::Rect::from_center_size(egui::pos2(0.5, 0.5), rect.size() / (source * fit));
            painter.image(bg_tex.id(), rect, uv, egui::Color32::WHITE);
        } else {
            painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(230, 245, 255));
        }
        painter.rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(2.0, egui::Color32::GRAY),
            egui::StrokeKind::Inside,
        );

        // 原点 (0, 0) をステージ中央にマッピング
        let to_screen = |sx: f64, sy: f64| -> egui::Pos2 {
            egui::pos2(
                rect.center().x + (sx as f32) * 0.8 * scale,
                rect.center().y - (sy as f32) * 0.8 * scale,
            )
        };

        // ステップ4の目標座標マーカー（脈打つ★ゴール）
        if level == 1 && step == 4 {
            let t = ctx.input(|i| i.time) as f32;
            let pulse = (18.0 + (t * 5.0).sin() * 4.0) * scale;
            let goal_pos = to_screen(100.0, 50.0);
            painter.circle_filled(
                goal_pos,
                pulse,
                egui::Color32::from_rgba_unmultiplied(255, 220, 40, 140),
            );
            painter.circle_stroke(
                goal_pos,
                pulse,
                egui::Stroke::new(2.5, egui::Color32::from_rgb(245, 165, 0)),
            );
            painter.text(
                goal_pos,
                egui::Align2::CENTER_CENTER,
                "★ゴール",
                egui::FontId::proportional(13.0),
                egui::Color32::from_rgb(160, 80, 0),
            );
            ctx.request_repaint();
        }

        // ペン描画
        for stroke in &self.vm.pen_strokes {
            painter.line_segment(
                [
                    to_screen(stroke.x1, stroke.y1),
                    to_screen(stroke.x2, stroke.y2),
                ],
                egui::Stroke::new(
                    3.0,
                    egui::Color32::from_rgb(stroke.color[0], stroke.color[1], stroke.color[2]),
                ),
            );
        }

        // スプライト描画（生成したピコの立ち絵を使用）
        for (index, sp) in self.vm.sprites.iter().enumerate() {
            if !sp.visible {
                continue;
            }
            let (x, y, direction) = if index == 0 && stage.beginner_scratch() {
                self.scratch_playback.pose(ctx, (sp.x, sp.y, sp.direction))
            } else {
                (sp.x, sp.y, sp.direction)
            };
            let pos = to_screen(x, y);
            let half = if stage.beginner_scratch() { 36.0 } else { 34.0 }
                * scale
                * (sp.size as f32 / 100.0);
            let sp_rect = egui::Rect::from_center_size(pos, egui::vec2(half * 2.0, half * 2.0));
            if let Some(ref tex) = self.textures {
                let tint = if sp.current_costume % 2 == 0 {
                    egui::Color32::WHITE
                } else {
                    egui::Color32::from_rgb(200, 240, 255)
                };
                painter.image(
                    tex.pico.id(),
                    sp_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    tint,
                );
            } else {
                painter.circle_filled(pos, half * 0.5, egui::Color32::from_rgb(255, 165, 0));
            }

            // 向きインジケータ
            let rad = (90.0 - direction).to_radians() as f32;
            let tip = egui::pos2(
                pos.x + rad.cos() * (half + 8.0),
                pos.y - rad.sin() * (half + 8.0),
            );
            painter.circle_filled(tip, 4.0, egui::Color32::from_rgb(255, 90, 40));

            if let Some(ref msg) = sp.speech {
                let bubble_pos = egui::pos2(pos.x, pos.y - half - 22.0);
                let bubble_rect = egui::Rect::from_center_size(bubble_pos, egui::vec2(120.0, 30.0));
                painter.rect_filled(bubble_rect, 10.0, egui::Color32::WHITE);
                painter.rect_stroke(
                    bubble_rect,
                    10.0,
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(56, 148, 255)),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    bubble_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    msg,
                    egui::FontId::proportional(14.0),
                    egui::Color32::from_rgb(30, 40, 60),
                );
            }
        }

        ui.add_space(6.0);
        if (!stage.beginner_scratch() || step == 4)
            && let Some(sp) = self.vm.sprites.first()
        {
            ui.label(format!(
                "ピコ: x={:.0}, y={:.0}, むき={:.0}ど, はいけい={}",
                sp.x, sp.y, sp.direction, self.vm.backdrop
            ));
        }
        if level >= 2 {
            let input = self
                .vm
                .global_vars
                .get(scratch_missions::INPUT)
                .map(|value| value.to_string_val())
                .unwrap_or_default();
            let score = self
                .vm
                .global_vars
                .get(scratch_missions::SCORE)
                .map(|value| value.to_string_val())
                .unwrap_or_default();
            ui.strong(format!("入力 {input}　スコア {score}"));
            if let Some(values) = self.vm.lists.get(scratch_missions::LOG) {
                if !values.is_empty() {
                    let shown = values
                        .iter()
                        .take(12)
                        .map(|value| value.to_string_val())
                        .collect::<Vec<_>>();
                    let extra = if values.len() > shown.len() {
                        " …"
                    } else {
                        ""
                    };
                    ui.label(format!(
                        "きろく（{}件） {}{extra}",
                        values.len(),
                        shown.join("・")
                    ));
                }
            }
        }
    }
}
