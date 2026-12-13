mod audio;
mod block_editor;
mod minigames;
mod theme;

use audio::{VoiceCue, VoicePlayer};

use block_editor::BlockEditorState;
use curriculum::{all_lessons, check_scratch_mission, Domain, LessonMeta};
use eframe::egui;
use minigames::{DeviceDataGame, InfoDesignGame, MoralSecurityGame, ThinkingGame};
use scratch_ast::{HatBlock, ProjectDef, Script, Stmt};
use scratch_vm::ScratchVm;
use std::collections::HashSet;
use std::sync::Arc;
use theme::{
    apply_storybook_theme, card_frame, domain_accent, draw_design_island_icon, draw_pico_guide,
    pill_button, ConfettiSystem, PicoMood,
};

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
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 720.0])
            .with_title("じょうほうワールド大冒険！"),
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
const WORLD_MAP_BYTES: &[u8] = include_bytes!("../../../assets/images/world_map_bg.jpg");
const BG_GRASSLAND_BYTES: &[u8] = include_bytes!("../../../assets/images/bg_grassland.jpg");
const BG_FOREST_BYTES: &[u8] = include_bytes!("../../../assets/images/bg_forest.jpg");
const ICON_BLOCK_BYTES: &[u8] = include_bytes!("../../../assets/images/icon_island_block.jpg");
const ICON_THINK_BYTES: &[u8] = include_bytes!("../../../assets/images/icon_island_think.jpg");
const ICON_DATA_BYTES: &[u8] = include_bytes!("../../../assets/images/icon_island_data.jpg");
const ICON_MORAL_BYTES: &[u8] = include_bytes!("../../../assets/images/icon_island_moral.jpg");

struct GameTextures {
    pico: egui::TextureHandle,
    world_map: egui::TextureHandle,
    bg_grassland: egui::TextureHandle,
    bg_forest: egui::TextureHandle,
    icon_block: egui::TextureHandle,
    icon_think: egui::TextureHandle,
    icon_data: egui::TextureHandle,
    icon_moral: egui::TextureHandle,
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

enum Screen {
    WorldMap,
    ScratchStudio { level: u8, step: u8 },
    MiniGame { domain: Domain, level: u8, step: u8 },
}

struct AppState {
    hiragana_mode: bool,
    screen: Screen,
    selected_domain: Domain,
    selected_level: u8,
    lessons: Vec<LessonMeta>,
    cleared_steps: HashSet<(Domain, u8, u8)>,
    confetti: ConfettiSystem,
    voice: VoicePlayer,
    welcome_played: bool,
    textures: Option<GameTextures>,
    // Scratchエディタ・VM状態
    blocks: Vec<Stmt>,
    editor: BlockEditorState,
    vm: ScratchVm,
    is_playing: bool,
    mission_cleared: bool,
    show_celebration: bool,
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
        Self {
            hiragana_mode: true,
            screen: Screen::WorldMap,
            selected_domain: Domain::ScratchLesson,
            selected_level: 1,
            lessons: all_lessons(),
            cleared_steps: HashSet::new(),
            confetti: ConfettiSystem::default(),
            voice: VoicePlayer::default(),
            welcome_played: false,
            textures: None,
            blocks: Vec::new(),
            editor: BlockEditorState::default(),
            vm,
            is_playing: false,
            mission_cleared: false,
            show_celebration: false,
            thinking_game: ThinkingGame::default(),
            info_design_game: InfoDesignGame::default(),
            device_data_game: DeviceDataGame::default(),
            moral_game: MoralSecurityGame::default(),
        }
    }

    fn ensure_textures(&mut self, ctx: &egui::Context) {
        if self.textures.is_none() {
            self.textures = Some(GameTextures {
                pico: decode_texture(ctx, "pico", PICO_BYTES, true),
                world_map: decode_texture(ctx, "world_map", WORLD_MAP_BYTES, false),
                bg_grassland: decode_texture(ctx, "bg_grassland", BG_GRASSLAND_BYTES, false),
                bg_forest: decode_texture(ctx, "bg_forest", BG_FOREST_BYTES, false),
                icon_block: decode_texture(ctx, "icon_block", ICON_BLOCK_BYTES, true),
                icon_think: decode_texture(ctx, "icon_think", ICON_THINK_BYTES, true),
                icon_data: decode_texture(ctx, "icon_data", ICON_DATA_BYTES, true),
                icon_moral: decode_texture(ctx, "icon_moral", ICON_MORAL_BYTES, true),
            });
        }
    }

    fn rebuild_and_start_vm(&mut self) {
        let mut proj = ProjectDef::default();
        proj.sprites[0].scripts.push(Script {
            hat: HatBlock::WhenFlagClicked,
            body: self.blocks.clone(),
        });
        self.vm = ScratchVm::from_project(&proj);
        self.vm.start_green_flag();
        self.is_playing = true;
        self.mission_cleared = false;
    }

    fn reset_vm(&mut self) {
        let proj = ProjectDef::default();
        self.vm = ScratchVm::from_project(&proj);
        self.is_playing = false;
        self.mission_cleared = false;
    }
}

impl eframe::App for AppState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ensure_textures(ctx);
        if !self.welcome_played {
            self.welcome_played = true;
            self.voice.play(VoiceCue::Welcome);
        }
        if self.is_playing {
            self.vm.step_frame(1.0 / 30.0);
            if !self.vm.is_running() {
                self.is_playing = false;
            }
            if let Screen::ScratchStudio { level, step } = self.screen {
                if let Some((_, cleared)) = check_scratch_mission(level, step, &self.vm) {
                    if cleared && !self.mission_cleared {
                        self.mission_cleared = true;
                        if self.cleared_steps.insert((Domain::ScratchLesson, level, step)) {
                            self.confetti.burst(ctx.screen_rect().center());
                            self.voice.play(VoiceCue::Clear);
                        }
                    }
                }
            }
            ctx.request_repaint();
        }

        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(16, 10))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(214, 228, 245))),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let title = if self.hiragana_mode {
                        "じょうほうワールド だいぼうけん！"
                    } else {
                        "じょうほうワールド大冒険！"
                    };
                    ui.label(
                        egui::RichText::new(title)
                            .size(20.0)
                            .strong()
                            .color(egui::Color32::from_rgb(42, 118, 224)),
                    );
                    ui.add_space(12.0);
                    if !matches!(self.screen, Screen::WorldMap) {
                        if pill_button(
                            ui,
                            "⬅ マップへもどる",
                            egui::Color32::from_rgb(100, 130, 175),
                        )
                        .clicked()
                        {
                            self.screen = Screen::WorldMap;
                            self.is_playing = false;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.checkbox(&mut self.hiragana_mode, "ひらがな");
                        ui.checkbox(&mut self.voice.enabled, "🔊 おんせい");
                        if pill_button(ui, "🔊 もういちどきく", egui::Color32::from_rgb(76, 151, 255)).clicked() {
                            self.voice.replay();
                        }
                        ui.add_space(6.0);
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgb(255, 244, 204))
                            .corner_radius(14.0)
                            .inner_margin(egui::Margin::symmetric(12, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "★ クリア {} / 240",
                                        self.cleared_steps.len()
                                    ))
                                    .strong()
                                    .color(egui::Color32::from_rgb(196, 128, 0)),
                                );
                            });
                    });
                });
            });

        match self.screen {
            Screen::WorldMap => self.render_world_map(ctx),
            Screen::ScratchStudio { level, step } => self.render_scratch_studio(ctx, level, step),
            Screen::MiniGame { domain, level, step } => {
                let title = self
                    .lessons
                    .iter()
                    .find(|l| l.domain == domain && l.level == level && l.step == step)
                    .map(|l| l.title)
                    .unwrap_or("ミニゲーム");
                egui::CentralPanel::default().show(ctx, |ui| {
                    let cleared = match domain {
                        Domain::ComputationalThinking => {
                            self.thinking_game.ui(ui, level, step, title)
                        }
                        Domain::InfoDesign => self.info_design_game.ui(ui, level, step, title),
                        Domain::DeviceAndData => self.device_data_game.ui(ui, level, step, title),
                        Domain::MoralAndSecurity => self.moral_game.ui(ui, level, step, title),
                        Domain::ScratchLesson => false,
                    };
                    let is_first_clear = cleared && self.cleared_steps.insert((domain, level, step));
                    if is_first_clear {
                        self.confetti.burst(ctx.screen_rect().center());
                        self.voice.play(VoiceCue::Clear);
                        self.show_celebration = true;
                    }
                    if self.show_celebration {
                        ui.add_space(12.0);
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgb(255, 240, 170))
                            .stroke(egui::Stroke::new(3.0, egui::Color32::from_rgb(245, 175, 0)))
                            .corner_radius(16.0)
                            .inner_margin(egui::Margin::symmetric(20, 14))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("🎉 はじめての クリア！ ★★★ 🎉")
                                            .size(20.0)
                                            .strong()
                                            .color(egui::Color32::from_rgb(190, 105, 0)),
                                    );
                                    ui.add_space(12.0);
                                    if step < 12 {
                                        if pill_button(
                                            ui,
                                            "つぎの ステップへ ▶",
                                            egui::Color32::from_rgb(38, 184, 124),
                                        )
                                        .clicked()
                                        {
                                            self.show_celebration = false;
                                            self.thinking_game = ThinkingGame::for_stage(level, step + 1);
                                            self.info_design_game = InfoDesignGame::for_stage(level, step + 1);
                                            self.device_data_game = DeviceDataGame::for_stage(level, step + 1);
                                            self.moral_game = MoralSecurityGame::default();
                                            self.screen = Screen::MiniGame {
                                                domain,
                                                level,
                                                step: step + 1,
                                            };
                                        }
                                    }
                                    if pill_button(ui, "とじる", egui::Color32::from_rgb(140, 155, 175)).clicked() {
                                        self.show_celebration = false;
                                    }
                                });
                            });
                    } else if cleared {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("★ このステップは クリアずみ！")
                                .strong()
                                .color(egui::Color32::from_rgb(38, 160, 100)),
                        );
                    }
                });
            }
        }

        // 全画面コンフェッティ（紙吹雪）描画
        self.confetti.update_and_draw(ctx);
    }
}

impl AppState {
    fn render_world_map(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                // 1. ヒーローエリア：左にワールドマップ、右にピコガイド＆レベル選択
                ui.horizontal_top(|ui| {
                    if let Some(ref tex) = self.textures {
                        card_frame().show(ui, |ui| {
                            ui.add(
                                egui::Image::new(&tex.world_map)
                                    .fit_to_exact_size(egui::vec2(340.0, 192.0))
                                    .corner_radius(10.0),
                            );
                        });
                    }
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        draw_pico_guide(
                            ui,
                            PicoMood::Normal,
                            if self.hiragana_mode {
                                "5つのしまを えらんで ぼうけんに でかけよう！"
                            } else {
                                "5つの島を選んで冒険に出かけよう！（全240ステップ）"
                            },
                        );
                        ui.add_space(12.0);
                        let accent = domain_accent(self.selected_domain);
                        card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.strong("レベルを えらぶ：");
                                for lv in 1..=4 {
                                    let is_sel = self.selected_level == lv;
                                    let col = if is_sel {
                                        accent
                                    } else {
                                        egui::Color32::from_rgb(165, 180, 200)
                                    };
                                    if pill_button(ui, &format!("レベル {lv}"), col).clicked() {
                                        self.selected_level = lv;
                                    }
                                }
                            });
                        });
                    });
                });

                ui.add_space(10.0);

                // 2. 5つの島セレクター（均等5列カラムで崩れないレイアウト）
                ui.columns(5, |cols| {
                    for (i, domain) in Domain::ALL.iter().copied().enumerate() {
                        let ui = &mut cols[i];
                        let selected = self.selected_domain == domain;
                        let accent = domain_accent(domain);
                        let stroke = if selected {
                            egui::Stroke::new(3.0, accent)
                        } else {
                            egui::Stroke::new(1.5, egui::Color32::from_rgb(214, 228, 245))
                        };
                        let fill = if selected {
                            accent.linear_multiply(0.14)
                        } else {
                            egui::Color32::WHITE
                        };

                        let resp = egui::Frame::new()
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(12.0)
                            .inner_margin(egui::Margin::symmetric(8, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.vertical_centered(|ui| {
                                    let icon_tex = self.textures.as_ref().and_then(|t| match domain {
                                        Domain::ScratchLesson => Some(&t.icon_block),
                                        Domain::ComputationalThinking => Some(&t.icon_think),
                                        Domain::DeviceAndData => Some(&t.icon_data),
                                        Domain::MoralAndSecurity => Some(&t.icon_moral),
                                        Domain::InfoDesign => None,
                                    });
                                    if let Some(tex) = icon_tex {
                                        ui.add(
                                            egui::Image::new(tex)
                                                .fit_to_exact_size(egui::vec2(42.0, 42.0)),
                                        );
                                    } else {
                                        draw_design_island_icon(ui, 42.0);
                                    }
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(domain.island_name(self.hiragana_mode))
                                            .strong()
                                            .size(14.0)
                                            .color(accent),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click());
                        if resp.clicked() {
                            self.selected_domain = domain;
                        }
                    }
                });

                ui.add_space(12.0);

                // 3. ステップカード（均等3列 × 4行）
                let accent = domain_accent(self.selected_domain);
                let filtered: Vec<LessonMeta> = self
                    .lessons
                    .iter()
                    .filter(|l| l.domain == self.selected_domain && l.level == self.selected_level)
                    .cloned()
                    .collect();

                for chunk in filtered.chunks(3) {
                    ui.columns(3, |cols| {
                        for (col_idx, lesson) in chunk.iter().enumerate() {
                            let ui = &mut cols[col_idx];
                            let is_cleared = self.cleared_steps.contains(&(
                                lesson.domain,
                                lesson.level,
                                lesson.step,
                            ));
                            card_frame().show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    egui::Frame::new()
                                        .fill(accent)
                                        .corner_radius(8.0)
                                        .inner_margin(egui::Margin::symmetric(8, 2))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new(format!("STEP {:02}", lesson.step))
                                                    .color(egui::Color32::WHITE)
                                                    .size(12.0)
                                                    .strong(),
                                            );
                                        });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let stars = if is_cleared { "★★★" } else { "☆☆☆" };
                                            let star_col = if is_cleared {
                                                egui::Color32::from_rgb(245, 175, 0)
                                            } else {
                                                egui::Color32::from_rgb(190, 200, 215)
                                            };
                                            ui.label(
                                                egui::RichText::new(stars).color(star_col).strong(),
                                            );
                                        },
                                    );
                                });
                                ui.add_space(6.0);
                                ui.label(egui::RichText::new(lesson.title).size(15.0).strong());
                                ui.add_space(8.0);
                                if pill_button(ui, "あそぶ ▶", accent).clicked() {
                                    if lesson.domain == Domain::ScratchLesson {
                                        self.blocks.clear();
                                        self.reset_vm();
                                        self.voice.play(VoiceCue::ScratchIntro);
                                        self.screen = Screen::ScratchStudio {
                                            level: lesson.level,
                                            step: lesson.step,
                                        };
                                    } else {
                                        self.show_celebration = false;
                                        self.thinking_game = ThinkingGame::for_stage(lesson.level, lesson.step);
                                        self.info_design_game = InfoDesignGame::for_stage(lesson.level, lesson.step);
                                        self.device_data_game = DeviceDataGame::for_stage(lesson.level, lesson.step);
                                        self.moral_game = MoralSecurityGame::default();
                                        let cue = match lesson.domain {
                                            Domain::ComputationalThinking => VoiceCue::ThinkingIntro,
                                            Domain::InfoDesign => VoiceCue::DesignIntro,
                                            Domain::DeviceAndData => VoiceCue::DeviceIntro,
                                            Domain::MoralAndSecurity => VoiceCue::MoralIntro,
                                            Domain::ScratchLesson => VoiceCue::ScratchIntro,
                                        };
                                        self.voice.play(cue);
                                        self.screen = Screen::MiniGame {
                                            domain: lesson.domain,
                                            level: lesson.level,
                                            step: lesson.step,
                                        };
                                    }
                                }
                            });
                        }
                    });
                    ui.add_space(8.0);
                }
            });
        });
    }

    fn render_scratch_studio(&mut self, ctx: &egui::Context, level: u8, step: u8) {
        let lesson_title = self
            .lessons
            .iter()
            .find(|l| l.domain == Domain::ScratchLesson && l.level == level && l.step == step)
            .map(|l| l.title)
            .unwrap_or("Scratchレッスン");

        egui::TopBottomPanel::top("mission_bar")
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(242, 248, 255)).inner_margin(egui::Margin::same(10)))
            .show(ctx, |ui| {
                let mission_text = check_scratch_mission(level, step, &self.vm)
                    .map(|(d, _)| d)
                    .unwrap_or("ブロックを つなげて ピコを うごかしてみよう！");
                let (mood, guide_msg) = if self.mission_cleared {
                    (PicoMood::Happy, "🎉 やったね！ミッション クリア！すごいよ！ ★★★")
                } else {
                    (PicoMood::Normal, mission_text)
                };
                ui.horizontal(|ui| {
                    ui.strong(format!("ブロックのしま レベル{level} ステップ{step}：{lesson_title}"));
                    if self.mission_cleared && step < 12 {
                        ui.add_space(12.0);
                        if pill_button(ui, "つぎの ステップへ ▶", egui::Color32::from_rgb(38, 184, 124)).clicked() {
                            self.blocks.clear();
                            self.reset_vm();
                            self.screen = Screen::ScratchStudio { level, step: step + 1 };
                        }
                    }
                });
                ui.add_space(4.0);
                draw_pico_guide(ui, mood, guide_msg);
            });

        // 左: ブロックパレット（ドラッグ＆ドロップ対応）
        egui::SidePanel::left("palette_panel")
            .default_width(240.0)
            .show(ctx, |ui| {
                self.editor
                    .show_palette(ui, &mut self.blocks, self.hiragana_mode);
            });

        // 右: ステージキャンバス
        egui::SidePanel::right("stage_panel")
            .default_width(420.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if pill_button(ui, "▶ スタート！", egui::Color32::from_rgb(38, 184, 124)).clicked() {
                        self.rebuild_and_start_vm();
                    }
                    if pill_button(ui, "⏭ 1ステップ", egui::Color32::from_rgb(255, 155, 36)).clicked() {
                        if !self.vm.is_running() {
                            self.rebuild_and_start_vm();
                            self.is_playing = false;
                        }
                        self.vm.step_single_instruction();
                        if let Some((_, cleared)) = check_scratch_mission(level, step, &self.vm) {
                            if cleared && !self.mission_cleared {
                                self.mission_cleared = true;
                                self.cleared_steps.insert((Domain::ScratchLesson, level, step));
                                self.confetti.burst(ctx.screen_rect().center());
                            }
                        }
                    }
                    if pill_button(ui, "■ リセット", egui::Color32::from_rgb(235, 90, 90)).clicked() {
                        self.reset_vm();
                    }
                });
                ui.separator();

                let (rect, _resp) =
                    ui.allocate_exact_size(egui::vec2(400.0, 300.0), egui::Sense::hover());
                let painter = ui.painter_at(rect);

                // 背景描画（生成したリッチな背景画像を使用）
                if let Some(ref tex) = self.textures {
                    let bg_tex = match self.vm.backdrop.as_str() {
                        "もり" => &tex.bg_forest,
                        _ => &tex.bg_grassland,
                    };
                    painter.image(
                        bg_tex.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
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
                        rect.center().x + (sx as f32) * 0.8,
                        rect.center().y - (sy as f32) * 0.8,
                    )
                };

                // ステップ4の目標座標マーカー（脈打つ★ゴール）
                if level == 1 && step == 4 {
                    let t = ctx.input(|i| i.time) as f32;
                    let pulse = 18.0 + (t * 5.0).sin() * 4.0;
                    let goal_pos = to_screen(100.0, 50.0);
                    painter.circle_filled(goal_pos, pulse, egui::Color32::from_rgba_unmultiplied(255, 220, 40, 140));
                    painter.circle_stroke(goal_pos, pulse, egui::Stroke::new(2.5, egui::Color32::from_rgb(245, 165, 0)));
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
                            egui::Color32::from_rgb(
                                stroke.color[0],
                                stroke.color[1],
                                stroke.color[2],
                            ),
                        ),
                    );
                }

                // スプライト描画（生成したピコの立ち絵を使用）
                for sp in &self.vm.sprites {
                    if !sp.visible {
                        continue;
                    }
                    let pos = to_screen(sp.x, sp.y);
                    let half = 34.0 * (sp.size as f32 / 100.0);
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
                    let rad = (90.0 - sp.direction).to_radians() as f32;
                    let tip = egui::pos2(pos.x + rad.cos() * (half + 8.0), pos.y - rad.sin() * (half + 8.0));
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
                if let Some(sp) = self.vm.sprites.first() {
                    ui.label(format!(
                        "ピコ: x={:.0}, y={:.0}, むき={:.0}ど, はいけい={}",
                        sp.x, sp.y, sp.direction, self.vm.backdrop
                    ));
                }
            });

        // 中央: プログラム組み立てエリア（ドラッグ＆ドロップ対応）
        egui::CentralPanel::default().show(ctx, |ui| {
            self.editor.show_workspace(
                ui,
                &mut self.blocks,
                self.vm.active_block_id.as_deref(),
                self.hiragana_mode,
            );
        });
    }
}
