use crate::audio::{VoiceCue, VoicePlayer};
use crate::data_lab::DataLab;
use crate::theme::{card_frame, draw_pico_avatar, draw_pico_guide, pill_button, spoken_choice, voice_button, PicoMood};
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceMode {
    PcPower,      // Lv1 Step 1: PCの電源の入れ方
    Camera,       // Lv1 Step 2-4: デジタルカメラ・写真の撮り方
    Paint,        // Lv1 Step 5-12: 図形描画（ペイント）
    FileFolder,   // Lv2 Step 1-4: ファイルとフォルダ
    VideoEdit,    // Lv2 Step 5-12: 動画のつくり方・編集
    DataScience,  // Lv3-4: データサイエンス探偵ラボ
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PaintTool {
    Pen,
    StampStar,
    StampHeart,
    StampFlower,
}

pub struct DeviceDataGame {
    pub mode: DeviceMode,
    step: u8,
    // PC電源モード
    pub pc_on: bool,
    pub pc_boot_progress: f32,
    // カメラモード
    pub cam_x: f32,
    pub cam_zoom: f32,
    pub photo_taken: bool,
    pub photo_good: bool,
    // ペイント工房
    pub strokes: Vec<(Vec<egui::Pos2>, egui::Color32, f32)>,
    pub stamps: Vec<(egui::Pos2, &'static str, egui::Color32)>,
    pub current_color: egui::Color32,
    pub brush_size: f32,
    pub tool: PaintTool,
    pub prompt: &'static str,
    pub submitted: bool,
    // ファイルとフォルダモード
    pub files_left: Vec<(&'static str, usize)>,
    pub file_feedback: String,
    file_wrong: bool,
    // 動画編集モード
    video_clips: Vec<usize>,
    video_played: bool,
    video_preview: Option<(usize, f32)>,
    video_wrong: bool,
    // データ探偵ラボ
    data_lab: DataLab,
}

impl Default for DeviceDataGame {
    fn default() -> Self {
        Self::for_stage(1, 1)
    }
}

struct Storyboard {
    prompt: &'static str,
    clips: &'static [&'static str],
    length: usize,
}

impl Storyboard {
    fn accepts(&self, timeline: &[usize]) -> bool {
        timeline.iter().copied().eq(0..self.length)
    }
}

const STORYBOARDS: [Storyboard; 8] = [
    Storyboard {
        prompt: "ぼうけんの どうがを、タイトル → 出発 → おしまい の 順に つなげよう。",
        clips: &["タイトル", "船で 出発", "おしまい"],
        length: 3,
    },
    Storyboard {
        prompt: "たねを 植える 前と 後が わかるように、時間の 順に つなげよう。",
        clips: &["たねを 植える", "芽が 出る", "花が さく"],
        length: 3,
    },
    Storyboard {
        prompt: "港の 案内どうが。場所を みせてから、行き方と 入り口を つたえよう。",
        clips: &["港の ちず", "橋を わたる", "入り口に 着く"],
        length: 3,
    },
    Storyboard {
        prompt: "工作の せつめいどうが。材料の しょうかいから 始めて、完成までを みせよう。",
        clips: &["材料を ならべる", "紙を 切る", "紙を はる", "完成を 見せる"],
        length: 4,
    },
    Storyboard {
        prompt: "図書室の 本を かりる 手順。工作の 場面を はずし、必要な 3つを つなげよう。",
        clips: &[
            "本を えらぶ",
            "受付に 本を 出す",
            "本を 受け取る",
            "色紙を 切る",
        ],
        length: 3,
    },
    Storyboard {
        prompt: "あめの日の 観察どうが。天気の 説明 → したく → 観察 → 記録。ぼうけん船は 出さないよ。",
        clips: &[
            "あめを 見せる",
            "かさを 持つ",
            "水たまりを 見る",
            "発見を 記録",
            "船で 出発",
        ],
        length: 4,
    },
    Storyboard {
        prompt: "しまの 発表を 作ろう。見出し、2つの 観測、くらべた 結果、おしまいの 順。",
        clips: &[
            "見出し",
            "月よう日の 観測",
            "火よう日の 観測",
            "くらべた 結果",
            "おしまい",
        ],
        length: 5,
    },
    Storyboard {
        prompt: "料理どうがの 仕上げ。見出しから はじめ、したく・作り方・完成を 見せて しめくくろう。別の 料理の 場面は はずそう。",
        clips: &[
            "見出し",
            "材料を はかる",
            "おにぎりを にぎる",
            "完成を 見せる",
            "しめくくり",
            "ケーキを やく",
        ],
        length: 5,
    },
];

impl DeviceDataGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        let mode = match (level, step) {
            (1, 1) => DeviceMode::PcPower,
            (1, 2..=4) => DeviceMode::Camera,
            (1, _) => DeviceMode::Paint,
            (2, 1..=4) => DeviceMode::FileFolder,
            (2, _) => DeviceMode::VideoEdit,
            _ => DeviceMode::DataScience,
        };
        let prompts = [
            "すきな いろで せんを ひいて、『★ かんせい！』をおそう！",
            "スタンプや いろを つかって さくひんを かき、『★ かんせい！』をおそう！",
            "じゆうに おえかきをして、『★ かんせい！』をおそう！",
        ];
        let idx = ((step as usize).saturating_sub(1)) % prompts.len();
        Self {
            mode,
            step,
            pc_on: false,
            pc_boot_progress: 0.0,
            cam_x: if step == 3 { 100.0 } else { -60.0 },
            cam_zoom: 1.0,
            photo_taken: false,
            photo_good: false,
            strokes: Vec::new(),
            stamps: Vec::new(),
            current_color: egui::Color32::from_rgb(40, 120, 240),
            brush_size: 6.0,
            tool: PaintTool::Pen,
            prompt: prompts[idx],
            submitted: false,
            files_left: vec![
                ("しゃしん.jpg", 0),
                ("さくぶん.txt", 1),
                ("おんがく.mp3", 2),
                ("えんそく.jpg", 0),
            ],
            file_feedback: "ファイルを ただしい フォルダに いれて せいりしよう！".to_string(),
            file_wrong: false,
            video_clips: Vec::new(),
            video_played: false,
            video_preview: None,
            video_wrong: false,
            data_lab: DataLab::new(level, step),
        }
    }

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        voice: &mut VoicePlayer,
    ) -> bool {
        match self.mode {
            DeviceMode::PcPower => self.ui_pc_power(ui, voice),
            DeviceMode::Camera => self.ui_camera(ui, voice),
            DeviceMode::Paint => self.ui_paint(ui, voice),
            DeviceMode::FileFolder => self.ui_file_folder(ui, voice),
            DeviceMode::VideoEdit => self.ui_video_edit(ui, voice),
            DeviceMode::DataScience => self.data_lab.ui(ui, voice),
        }
    }

    fn ui_pc_power(&mut self, ui: &mut egui::Ui, voice: &mut VoicePlayer) -> bool {
        if self.pc_on && self.pc_boot_progress < 1.0 {
            self.pc_boot_progress = (self.pc_boot_progress + 0.025).min(1.0);
            ui.ctx().request_repaint();
        }
        let cleared = self.pc_on && self.pc_boot_progress >= 1.0;
        let (mood, msg) = if cleared {
            (PicoMood::Happy, "★ パソコンが きどうしたよ！でんげんの いれかた バッチリ！")
        } else if self.pc_on {
            (PicoMood::Normal, "きどうちゅうだよ… ちょっと まってね！")
        } else {
            (PicoMood::Normal, "パソコンの『でんげんボタン』を おして きどうさせてみよう！")
        };
        let cue = if cleared { VoiceCue::Clear } else { VoiceCue::Guide("device.power") };
        draw_pico_guide(ui, mood, msg, voice, cue);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_width(640.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(480.0, 260.0), egui::Sense::hover());
            let p = ui.painter_at(rect);
            let screen_bg = if cleared {
                egui::Color32::from_rgb(135, 206, 250)
            } else if self.pc_on {
                egui::Color32::from_rgb(45, 58, 82)
            } else {
                egui::Color32::from_rgb(30, 34, 42)
            };
            p.rect_filled(rect, 14.0, screen_bg);
            p.rect_stroke(rect, 14.0, egui::Stroke::new(6.0, egui::Color32::from_rgb(70, 80, 95)), egui::StrokeKind::Inside);

            if cleared {
                draw_pico_avatar(&p, rect.center(), 1.2, PicoMood::Happy);
                p.text(
                    egui::pos2(rect.center().x, rect.center().y + 52.0),
                    egui::Align2::CENTER_CENTER,
                    "ようこそ！パソコンが つかえるよ！",
                    egui::FontId::proportional(18.0),
                    egui::Color32::WHITE,
                );
            } else if self.pc_on {
                p.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("きどうちゅう… {}%", (self.pc_boot_progress * 100.0) as i32),
                    egui::FontId::proportional(20.0),
                    egui::Color32::WHITE,
                );
            } else {
                p.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "でんげん OFF",
                    egui::FontId::proportional(20.0),
                    egui::Color32::GRAY,
                );
            }

            ui.add_space(10.0);
            if !self.pc_on {
                if pill_button(ui, "でんげんを いれる (ON)", egui::Color32::from_rgb(38, 184, 124)).clicked() {
                    self.pc_on = true;
                }
            }
        });
        cleared
    }

    fn ui_camera(&mut self, ui: &mut egui::Ui, voice: &mut VoicePlayer) -> bool {
        let focus_ok = self.cam_x.abs() <= if self.step == 2 { 24.0 } else { 10.0 };
        let zoom_ok = self.step != 4 || (1.28..=1.46).contains(&self.cam_zoom);
        let (mood, msg) = if self.photo_good {
            (
                PicoMood::Happy,
                "★ パシャッ！ピコが まんなかに うつった じょうずな しゃしんだね！",
            )
        } else if self.step == 4 && !zoom_ok {
            (
                PicoMood::Normal,
                "ズームを 1.3〜1.45ばいに して、ピコを まんなかに 合わせよう。",
            )
        } else if self.photo_taken {
            (
                PicoMood::Surprised,
                "おしい！みどりの わくの まんなかに ピコを あわせて もういちど とろう！",
            )
        } else {
            (
                PicoMood::Normal,
                "カメラを うごかして、みどりの わくの まんなかに ピコを あわせて シャッターを おそう！",
            )
        };
        let cue = if self.photo_good {
            VoiceCue::Clear
        } else if self.step == 4 && !zoom_ok {
            VoiceCue::Guide("device.camera_zoom")
        } else if self.photo_taken {
            VoiceCue::Guide("device.camera_retry")
        } else {
            VoiceCue::Guide("device.camera")
        };
        draw_pico_guide(ui, mood, msg, voice, cue);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_width(680.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(520.0, 270.0), egui::Sense::hover());
            let p = ui.painter_at(rect);
            // 草原の背景
            p.rect_filled(rect, 10.0, egui::Color32::from_rgb(175, 225, 255));
            let ground =
                egui::Rect::from_min_max(egui::pos2(rect.left(), rect.center().y + 30.0), rect.max);
            p.rect_filled(ground, 0.0, egui::Color32::from_rgb(120, 205, 120));

            // ピコの位置（カメラ移動とズームで動く）
            let pico_pos = egui::pos2(rect.center().x + self.cam_x, rect.center().y + 10.0);
            draw_pico_avatar(
                &p,
                pico_pos,
                self.cam_zoom,
                if self.photo_good {
                    PicoMood::Happy
                } else {
                    PicoMood::Normal
                },
            );

            // ファインダーの中央フォーカス枠
            let focus_col = if focus_ok && zoom_ok {
                egui::Color32::from_rgb(38, 200, 100)
            } else {
                egui::Color32::from_rgb(245, 160, 30)
            };
            let focus_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(110.0, 110.0));
            p.rect_stroke(
                focus_rect,
                8.0,
                egui::Stroke::new(3.0, focus_col),
                egui::StrokeKind::Inside,
            );

            ui.add_space(10.0);
            ui.label(format!("ズーム {:.2} ばい", self.cam_zoom));
            ui.horizontal(|ui| {
                if pill_button(ui, "⬅ ひだりへ", egui::Color32::from_rgb(56, 148, 255)).clicked()
                {
                    self.cam_x = (self.cam_x + 20.0).min(140.0);
                }
                if pill_button(ui, "➡ みぎへ", egui::Color32::from_rgb(56, 148, 255)).clicked()
                {
                    self.cam_x = (self.cam_x - 20.0).max(-140.0);
                }
                if pill_button(ui, "ズーム＋", egui::Color32::from_rgb(148, 92, 242)).clicked()
                {
                    self.cam_zoom = (self.cam_zoom + 0.15).min(1.6);
                }
                if pill_button(ui, "ズーム－", egui::Color32::from_rgb(148, 92, 242)).clicked()
                {
                    self.cam_zoom = (self.cam_zoom - 0.15).max(0.6);
                }
                if pill_button(
                    ui,
                    "シャッターをおす！",
                    egui::Color32::from_rgb(38, 184, 124),
                )
                .clicked()
                {
                    self.photo_taken = true;
                    if focus_ok && zoom_ok {
                        self.photo_good = true;
                    }
                }
            });
        });
        self.photo_good
    }

    fn ui_file_folder(
        &mut self,
        ui: &mut egui::Ui,
        voice: &mut VoicePlayer,
    ) -> bool {
        let cleared = self.files_left.is_empty();
        let (mood, msg) = if cleared {
            (PicoMood::Happy, "★ ぜんぶ きれいに フォルダへ せいりできたね！")
        } else {
            (PicoMood::Normal, self.file_feedback.as_str())
        };
        let cue = if cleared { VoiceCue::Clear } else if self.file_wrong {
            VoiceCue::Guide("device.files_retry")
        } else {
            VoiceCue::Guide("device.files")
        };
        draw_pico_guide(ui, mood, msg, voice, cue);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_width(680.0);
            if let Some(&(fname, correct_folder)) = self.files_left.first() {
                ui.label(egui::RichText::new(format!("つぎの ファイル： 【 {fname} 】")).size(20.0).strong());
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let folders = [
                        ("しゃしんフォルダ (.jpg)", egui::Color32::from_rgb(56, 148, 255)),
                        ("ぶんしょうフォルダ (.txt)", egui::Color32::from_rgb(38, 184, 124)),
                        ("おんがくフォルダ (.mp3)", egui::Color32::from_rgb(148, 92, 242)),
                    ];
                    for (idx, (label, col)) in folders.iter().enumerate() {
                        if pill_button(ui, label, *col).clicked() {
                            if idx == correct_folder {
                                self.files_left.remove(0);
                                self.file_wrong = false;
                                self.file_feedback = format!("〇 せいかい！{fname} を しまえたよ！");
                            } else {
                                self.file_wrong = true;
                                self.file_feedback = "× おしい！ファイルの うしろの もじ（.jpg / .txt / .mp3）を みてみよう！".to_string();
                            }
                        }
                    }
                });
            }
        });
        cleared
    }

    fn ui_video_edit(&mut self, ui: &mut egui::Ui, voice: &mut VoicePlayer) -> bool {
        let storyboard = &STORYBOARDS[usize::from(self.step - 5)];
        if let Some((index, time)) = &mut self.video_preview {
            *time += ui.input(|input| input.stable_dt).min(0.05);
            if *time >= 0.65 {
                *index += 1;
                *time = 0.0;
                if *index == self.video_clips.len() {
                    self.video_preview = None;
                    self.video_wrong = !storyboard.accepts(&self.video_clips);
                    self.video_played = !self.video_wrong;
                }
            }
            ui.ctx().request_repaint();
        }
        let (mood, msg) = if self.video_played {
            (
                PicoMood::Happy,
                "場面が つながって、伝わる どうがに なったよ！",
            )
        } else if self.video_wrong {
            (
                PicoMood::Surprised,
                "再生した 順を たしかめてね。いらない 場面や、前後が 入れかわった 場面は あるかな？",
            )
        } else {
            (PicoMood::Normal, storyboard.prompt)
        };
        let cue = if self.video_played { VoiceCue::Clear } else if self.video_wrong {
            VoiceCue::Guide("device.video_retry")
        } else {
            VoiceCue::Indexed("device.video", self.step)
        };
        draw_pico_guide(ui, mood, msg, voice, cue);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(storyboard.prompt);
            ui.add_enabled_ui(self.video_preview.is_none(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    let choices = storyboard.clips.len();
                    for offset in 0..choices {
                        let index = choices - 1 - ((offset + usize::from(self.step)) % choices);
                        let in_use = self.video_clips.contains(&index);
                        let button = egui::Button::new(format!("＋ {}", storyboard.clips[index]));
                        if ui.add_enabled(!in_use, button).clicked() {
                            self.video_clips.push(index);
                            self.video_played = false;
                            self.video_wrong = false;
                        }
                    }
                });
                ui.strong(format!(
                    "タイムライン  {} / {} 場面",
                    self.video_clips.len(),
                    storyboard.length
                ));
                let mut edit = None;
                for (slot, &clip) in self.video_clips.iter().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("{}. {}", slot + 1, storyboard.clips[clip]));
                        if ui
                            .add_enabled(slot > 0, egui::Button::new("↑").small())
                            .clicked()
                        {
                            edit = Some((slot, true));
                        }
                        if ui.small_button("×").clicked() {
                            edit = Some((slot, false));
                        }
                    });
                }
                if let Some((slot, earlier)) = edit {
                    if earlier {
                        self.video_clips.swap(slot, slot - 1);
                    } else {
                        self.video_clips.remove(slot);
                    }
                    self.video_played = false;
                    self.video_wrong = false;
                }
                if !self.video_clips.is_empty()
                    && pill_button(
                        ui,
                        "▶ 順ばんを さいせい",
                        egui::Color32::from_rgb(28, 113, 78),
                    )
                    .clicked()
                {
                    self.video_preview = Some((0, 0.0));
                    self.video_wrong = false;
                    self.video_played = false;
                    ui.ctx().request_repaint();
                }
            });
            if let Some((scene, _)) = self.video_preview {
                ui.heading(format!(
                    "さいせい {}　{}",
                    scene + 1,
                    storyboard.clips[self.video_clips[scene]]
                ));
            }
        });
        self.video_played
    }

    fn ui_paint(&mut self, ui: &mut egui::Ui, voice: &mut VoicePlayer) -> bool {
        let total_items = self.strokes.len() + self.stamps.len();
        let cleared = self.submitted && total_items >= 1;
        let (mood, msg) = if cleared {
            (PicoMood::Happy, "★ すてきな さくひんが かんせいしたね！")
        } else {
            (PicoMood::Normal, self.prompt)
        };
        let cue = if cleared { VoiceCue::Clear } else { VoiceCue::Guide("device.paint") };
        draw_pico_guide(ui, mood, msg, voice, cue);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let palette = [
                    ("あお", egui::Color32::from_rgb(40, 120, 240)),
                    ("あか", egui::Color32::from_rgb(230, 60, 60)),
                    ("みどり", egui::Color32::from_rgb(50, 180, 90)),
                    ("オレンジ", egui::Color32::from_rgb(250, 150, 30)),
                    ("ピンク", egui::Color32::from_rgb(240, 100, 170)),
                    ("くろ", egui::Color32::from_rgb(45, 50, 60)),
                ];
                for (name, c) in palette {
                    if pill_button(ui, name, c).clicked() {
                        self.current_color = c;
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (label, sz) in [("ほそい", 3.0), ("ふつう", 6.0), ("ふとい", 12.0)] {
                    let col = if (self.brush_size - sz).abs() < 0.1 && self.tool == PaintTool::Pen {
                        egui::Color32::from_rgb(56, 148, 255)
                    } else {
                        egui::Color32::from_rgb(160, 175, 195)
                    };
                    if pill_button(ui, label, col).clicked() {
                        self.brush_size = sz;
                        self.tool = PaintTool::Pen;
                    }
                }
                for (label, t) in [
                    ("★スタンプ", PaintTool::StampStar),
                    ("♥スタンプ", PaintTool::StampHeart),
                    ("●スタンプ", PaintTool::StampFlower),
                ] {
                    let col = if self.tool == t {
                        egui::Color32::from_rgb(148, 92, 242)
                    } else {
                        egui::Color32::from_rgb(160, 175, 195)
                    };
                    if pill_button(ui, label, col).clicked() {
                        self.tool = t;
                    }
                }
                if pill_button(ui, "1つもどす", egui::Color32::from_rgb(120, 135, 155)).clicked() {
                    if !self.stamps.is_empty() {
                        self.stamps.pop();
                    } else {
                        self.strokes.pop();
                    }
                }
                if pill_button(ui, "ぜんぶけす", egui::Color32::from_rgb(230, 90, 90)).clicked() {
                    self.strokes.clear();
                    self.stamps.clear();
                    self.submitted = false;
                }
                if total_items >= 1 && !self.submitted {
                    if pill_button(ui, "★ かんせい！", egui::Color32::from_rgb(38, 184, 124)).clicked() {
                        self.submitted = true;
                    }
                }
            });

            ui.add_space(8.0);
            let (rect, resp) =
                ui.allocate_exact_size(egui::vec2(600.0, 310.0), egui::Sense::click_and_drag());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 12.0, egui::Color32::WHITE);
            painter.rect_stroke(
                rect,
                12.0,
                egui::Stroke::new(2.0, egui::Color32::from_rgb(190, 212, 238)),
                egui::StrokeKind::Inside,
            );

            match self.tool {
                PaintTool::Pen => {
                    if resp.drag_started() {
                        self.strokes.push((Vec::new(), self.current_color, self.brush_size));
                    }
                    if resp.dragged() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            if let Some(last) = self.strokes.last_mut() {
                                last.0.push(pos);
                            }
                        }
                    }
                }
                PaintTool::StampStar | PaintTool::StampHeart | PaintTool::StampFlower => {
                    if resp.clicked() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let sym = match self.tool {
                                PaintTool::StampStar => "★",
                                PaintTool::StampHeart => "♥",
                                PaintTool::StampFlower => "●",
                                PaintTool::Pen => "",
                            };
                            self.stamps.push((pos, sym, self.current_color));
                        }
                    }
                }
            }

            for (pts, color, width) in &self.strokes {
                if pts.len() >= 2 {
                    painter.add(egui::Shape::line(pts.clone(), egui::Stroke::new(*width, *color)));
                }
            }
            for (pos, sym, color) in &self.stamps {
                painter.text(
                    *pos,
                    egui::Align2::CENTER_CENTER,
                    *sym,
                    egui::FontId::proportional(32.0),
                    *color,
                );
            }
        });
        cleared
    }


}

/// 4. まもりの島（情報モラル・セキュリティ）：物語・会話・結果ストーリー付き対話型アドベンチャー（全12話）
pub struct MoralSecurityGame {
    level: u8,
    step: u8,
    episode_idx: usize,
    selected_choice: Option<usize>,
    cleared_current_ep: bool,
    review: usize,
    review_wrong: bool,
}

impl Default for MoralSecurityGame {
    fn default() -> Self {
        Self::for_stage(1, 1)
    }
}

struct MoralChoice {
    text: &'static str,
    outcome_story: &'static str,
    is_safe: bool,
}

struct MoralEpisode {
    episode_title: &'static str,
    setting_story: &'static str,
    scene_box_title: &'static str,
    scene_box_body: &'static str,
    question: &'static str,
    choices: [MoralChoice; 3],
    lesson_keyword: &'static str,
    lesson_summary: &'static str,
}

fn episodes_for_level(level: u8) -> &'static [MoralEpisode; 3] {
    match level {
        1 => &MORAL_EP_LV1,
        2 => &MORAL_EP_LV2,
        3 => &MORAL_EP_LV3,
        _ => &MORAL_EP_LV4,
    }
}

const MORAL_EP_LV1: [MoralEpisode; 3] = [
    MoralEpisode {
        episode_title: "第1話：えんそくの たのしい しゃしん",
        setting_story: "きょうは まちにまった えんそく！ ともだちの ユウタくんと こうえんで すべりだいの まえで しゃしんを とったよ。すごく いい えがおが とれたから、みんなに みせたくなったんだ。",
        scene_box_title: "📷 とった しゃしん",
        scene_box_body: "「わあ！いい しゃしんだね！ はやく インターネットに のせて みんなに みせたいな！」",
        question: "あなたなら、この しゃしんを どうする？",
        choices: [
            MoralChoice {
                text: "ユウタくんに きかずに、そのまま すぐ のせる",
                outcome_story: "つぎの日、ユウタくんが『ぼくの かお、かってに のせないでよ…』と かなしそうな かおを したよ。しらない ひとにも しゃしんが みられて しまった！",
                is_safe: false,
            },
            MoralChoice {
                text: "ユウタくんと おうちのひとに きいてからにする",
                outcome_story: "ユウタくんが『きいてくれて ありがとう！おうちのひととも そうだんしようね』と にっこり わらったよ！ みんなが あんしんできたね！",
                is_safe: true,
            },
            MoralChoice {
                text: "ユウタくんの なまえと がっこうめいも かいて のせる",
                outcome_story: "しらない ひとに ユウタくんの なまえや がっこうが ばれて しまった！ とても きけんな ことに なりそうだよ…",
                is_safe: false,
            },
        ],
        lesson_keyword: "しょうぞうけん（肖像権）",
        lesson_summary: "じぶんや ともだちの かおが うつった しゃしんを かってに つかわない・のせない たいせつな ルールだよ！",
    },
    MoralEpisode {
        episode_title: "第2話：たのしすぎる ゲームの じかん",
        setting_story: "おうちのひとと『ゲームは 1にち 30ぷん まで』と やくそくしたよ。でも、あと すこしで ボスを たおせそう！ ちょうど タイマーが ピピピッと なったよ。",
        scene_box_title: "⏰ タイマーが なったよ！",
        scene_box_body: "「もう 30ぷん たったよ！ でも、あと ちょっとで クリアできそうなのに…！」",
        question: "あなたなら、このとき どうする？",
        choices: [
            MoralChoice {
                text: "いったん セーブして やくそくどおり ゲームを おわる",
                outcome_story: "めを やすめて ぐっすり ねむれたよ！ つぎの日、げんき いっぱいで ボスも かんたんに たおせたよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "タイマーを とめて、よなかまで こっそり つづける",
                outcome_story: "つぎの あさ、ねぶそくで めが いたく なっちゃった。がっこうの じゅぎょうも ねむくて たいへんだったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "おうちのひとに『まだ 10ぷんしか やってない』と うそをつく",
                outcome_story: "うそが ばれて おうちのひとが かなしんだよ。つぎから ゲームを つかわせてもらいにくく なっちゃった…",
                is_safe: false,
            },
        ],
        lesson_keyword: "じかんの ルールと けんこう",
        lesson_summary: "きめた じかんを まもることで、めや からだの けんこうと、おうちのひととの しんらいを まもれるよ！",
    },
    MoralEpisode {
        episode_title: "第3話：てがみで つたえる ありがとう",
        setting_story: "えんぴつを かしてくれた ハナちゃんに おれいの てがみを かくよ。でも いそいでいて『えんぴつ かえす。』とだけ かいて わたそうと しているんだ。",
        scene_box_title: "✉ かいた てがみ",
        scene_box_body: "「えんぴつ かえす。」（これだけだと、おこっているように みえるかも…？）",
        question: "ハナちゃんが うれしくなるように、どう かきなおす？",
        choices: [
            MoralChoice {
                text: "『えんぴつ かえす。』のまま わたす",
                outcome_story: "ハナちゃんは『あれ？ わたし なにか おこらせちゃったかな…』と しんぱいに なって しまったよ。",
                is_safe: false,
            },
            MoralChoice {
                text: "『かしてくれて ありがとう！ たすかったよ！』と やさしく かく",
                outcome_story: "ハナちゃんが『どういたしまして！ また いつでも いってね！』と とっても うれしそうに わらったよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "なにも かかずに つくえに おいておく",
                outcome_story: "だれが いつ かえしたのか わからなくて、ハナちゃんが こまって しまったよ。",
                is_safe: false,
            },
        ],
        lesson_keyword: "もじの コミュニケーション",
        lesson_summary: "もじだけだと かおや こえが みえないから、あいてが うれしくなる やさしい ことばを えらぼう！",
    },
];

const MORAL_EP_LV2: [MoralEpisode; 3] = [
    MoralEpisode {
        episode_title: "第1話：ゲームの けいじばんで なかまぼしゅう",
        setting_story: "オンラインの ゲームけいじばんで、いっしょに あそぶ なかまを さがしているよ。すると、しらない ひとから『なまえと がっこうと じゅうしょを おしえて！』と かきこみが あったんだ。",
        scene_box_title: "💬 けいじばんの かきこみ",
        scene_box_body: "しらないひと：「なかよく しようよ！ ほんみょうと がっこうめい、おうちの ばしょ おしえて！」",
        question: "あなたなら、どう へんじする？",
        choices: [
            MoralChoice {
                text: "ほんみょう・がっこう・じゅうしょは ぜったいに かかない",
                outcome_story: "じぶんの こじんじょうほうを しっかり まもれたよ！ ニックネームだけで あんぜんに あそべたね！",
                is_safe: true,
            },
            MoralChoice {
                text: "なかよく なりたいから ぜんぶ おしえてあげる",
                outcome_story: "けいじばんは せかいじゅうの ひとが みられるよ！ わるい ひとに いえの ばしょを しられて とても きけん！",
                is_safe: false,
            },
            MoralChoice {
                text: "がっこうめい だけなら いいかなと おもって かく",
                outcome_story: "がっこうめい だけでも、すんでいる まちが わかって しまうよ。こじんじょうほうは すこしも かかないのが あんぜん！",
                is_safe: false,
            },
        ],
        lesson_keyword: "こじんじょうほうの ほご",
        lesson_summary: "なまえ・がっこう・じゅうしょ・でんわばんごう などの『こじんじょうほう』は ネットに ぜったい かかないよ！",
    },
    MoralEpisode {
        episode_title: "第2話：かっこいい イラストを みつけた！",
        setting_story: "がっこうの はっぴょうようの ポスターを つくっているよ。ネットを みていたら、だれかが かいた すごく かっこいい ドラゴンの イラストを みつけたんだ。",
        scene_box_title: "🖼 ネットで みつけた イラスト",
        scene_box_body: "「わあ！ これ そのまま コピーして『じぶんが かいた』って だしたら ほめられるかも！」",
        question: "この イラスト、どう つかうのが ただしい？",
        choices: [
            MoralChoice {
                text: "かってに コピーして じぶんの さくひんとして だす",
                outcome_story: "いっしょうけんめい かいた さくしゃの ひとが かなしむし、『ちょさくけん』の ルールいはんに なってしまうよ！",
                is_safe: false,
            },
            MoralChoice {
                text: "かってに つかわず、じぶんで かくか つかっていい そざいを さがす",
                outcome_story: "じぶんで がんばって かいた ドラゴンを みんなが『すごいね！』と ほめてくれたよ！ ルールも まもれて ばっちり！",
                is_safe: true,
            },
            MoralChoice {
                text: "いろを すこしだけ かえれば じぶんのものに なる",
                outcome_story: "すこし いろを かえた だけでも、もとの さくひんを かってに つかうのは ルールいはん だよ！",
                is_safe: false,
            },
        ],
        lesson_keyword: "ちょさくけん（著作権）",
        lesson_summary: "ひとが つくった え・おんがく・ぶんしょうには『ちょさくけん』があるよ。かってに つかわないのが ルール！",
    },
    MoralEpisode {
        episode_title: "第3話：タブレットで どうがを みるとき",
        setting_story: "よる、へやの でんきを けして ふとんの なかで タブレットの どうがを みていたら、つぎつぎと おすすめどうがが でてきて とまらなくなっちゃった。",
        scene_box_title: "📱 くらい へやの タブレット",
        scene_box_body: "「もう 1ぽんだけ みたいな… でも めが しょぼしょぼ してきたよ…」",
        question: "めと からだを まもるために、どうする？",
        choices: [
            MoralChoice {
                text: "へやを あかるくして きめた じかんで やめ、めを やすめる",
                outcome_story: "めが つかれずに すんだし、あしたも げんきに おきられるよ！ じぶんの からだを だいじに できたね！",
                is_safe: true,
            },
            MoralChoice {
                text: "くらい まま がめんに かおを ちかづけて みつづける",
                outcome_story: "めが どんどん わるく なって、あたまも いたく なって しまったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "おとを さいだいに して あさまで みる",
                outcome_story: "みみも めも つかれて、かぞくも おきて こまって しまったよ…",
                is_safe: false,
            },
        ],
        lesson_keyword: "どうがしちょうの ルールと けんこう",
        lesson_summary: "あかるい へやで、がめんから 30センチ いじょう はなして、きめた じかんだけ たのしもう！",
    },
];

const MORAL_EP_LV3: [MoralEpisode; 3] = [
    MoralEpisode {
        episode_title: "第1話：あやしい 当選（とうせん）メッセージ",
        setting_story: "スマホで ゲームを していたら、とつぜん ぴかぴか ひかる メッセージが とどいたよ！『おめでとう！ さいしんゲームきが あたったよ！ 5ふんいないに ここを おして！』",
        scene_box_title: "📩 とどいた メッセージ",
        scene_box_body: "「【緊急】最新ゲーム機が当たりました！ 今すぐリンクを押して名前と住所を入力してください → http://xxx-fake...」",
        question: "あなたなら、どう こうどうする？",
        choices: [
            MoralChoice {
                text: "5ふんいないに いそいで リンクを おして じゅうしょを いれる",
                outcome_story: "それは『フィッシングさぎ』の にせサイト だった！ こじんじょうほうを ぬすまれて たいへんな ことに！",
                is_safe: false,
            },
            MoralChoice {
                text: "リンクは ぜったいに おさず、すぐ おうちのひとに みせて そうだんする",
                outcome_story: "おうちのひとが『これは さぎメールだね！ おさないで そうだんしてくれて えらい！』と ほめてくれたよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "ともだちにも あたるように みんなに てんそうする",
                outcome_story: "ともだちまで さぎの わなに まきこんで しまうよ！ あやしい メッセージは ぜったいに ひろめないで！",
                is_safe: false,
            },
        ],
        lesson_keyword: "フィッシングさぎ（詐欺）ぼうし",
        lesson_summary: "『あたった！』『いそいで！』と あおる あやしい リンクは おさずに、かならず おとなに そうだんしよう！",
    },
    MoralEpisode {
        episode_title: "第2話：むりょうゲームの わな？",
        setting_story: "あたらしい ゲームアプリを みつけたよ。『むりょう』と かいてあるけど、よくみると『アプリない かきん あり』と かいてあって、よく しらない かいしゃの アプリみたい。",
        scene_box_title: "📲 アプリストアのがめん",
        scene_box_body: "「むりょうって かいてあるから、おうちのひとに だまって いれちゃおうかな？」",
        question: "アプリを いれるとき、どうするのが あんぜん？",
        choices: [
            MoralChoice {
                text: "おうちのひとに そうだんして、あんぜんな アプリか いっしょに たしかめる",
                outcome_story: "あんぜんな こうしきアプリか かくにんできて、かきんトラブルも ふせげたよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "だまって いれて、ほしい アイテムを どんどん かう",
                outcome_story: "あとで なんまんえんも おかねの せいきゅうが きて、かぞく みんなが たいへん こまって しまったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "おうちのひとの パスワードを こっそり みつけて いれる",
                outcome_story: "パスワードを かってに つかうのは ぜったい ダメ！ かならず そうだんしようね。",
                is_safe: false,
            },
        ],
        lesson_keyword: "アプリインストールと かきんトラブル",
        lesson_summary: "あたらしい アプリを いれるときは、かならず おうちのひとと いっしょに あんぜんを かくにんしよう！",
    },
    MoralEpisode {
        episode_title: "第3話：ネットの ともだちからの おねがい",
        setting_story: "ゲームで なかよく なった ネットの ともだちが『きみの じどりしゃしんを おくって！ ぼくも おくるから』と いってきたよ。でも ほんとうは だれなのか わからないんだ。",
        scene_box_title: "💬 チャットのがめん",
        scene_box_body: "ネットのともだち：「なかよしなんだから、かおの しゃしん おくってよ！ だれにも みせないから！」",
        question: "あなたなら、どうする？",
        choices: [
            MoralChoice {
                text: "なかよしだから じぶんの しゃしんを おくる",
                outcome_story: "ネットの むこうは わるい おとな だったかも しれない！ いちど おくった しゃしんは もう けせないよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "ぜったいに おくらず、すぐ おうちのひとに はなす",
                outcome_story: "じぶんを しっかり まもれたよ！『しゃしんを おくって』と いう ひとには かならず けいかい しようね！",
                is_safe: true,
            },
            MoralChoice {
                text: "せいふくや へやが うつった しゃしんだけ おくる",
                outcome_story: "せいふくや まどの けしきから、がっこうや いえが ばれて しまうことが あるよ！",
                is_safe: false,
            },
        ],
        lesson_keyword: "じどりひがい ぼうし（自己防衛）",
        lesson_summary: "ネットの ひとに じぶんの しゃしんは ぜったいに おくらない！ こまったら すぐ おとなに はなそう！",
    },
];

const MORAL_EP_LV4: [MoralEpisode; 3] = [
    MoralEpisode {
        episode_title: "第1話：SNSの コメントらんで",
        setting_story: "ともだちが じぶんで つくった おりがみの しゃしんを SNSに のせたよ。でも、だれかが『へたくそ！』と らんぼうな コメントを かいているのを みつけたんだ。",
        scene_box_title: "📱 SNSの コメントらん",
        scene_box_body: "だれか：「なにこれ へたくそ！」\nともだちは とても かなしんでいる みたい…",
        question: "あなたなら、どんな コメントを かく？",
        choices: [
            MoralChoice {
                text: "『いろづかいが きれいだね！ すごいよ！』と やさしい ことばを おくる",
                outcome_story: "ともだちが『やさしい コメント ありがとう！ げんきが でたよ！』と えがおに なったよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "わるぐちを かいた ひとに もっと ひどい わるぐちを かきかえす",
                outcome_story: "わるぐちの いいあい（ネットえんじょう）に なって、みんなが いやな きもちに なって しまったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "みんなに あわせて『たしかに へただね』と かく",
                outcome_story: "それは『SNSでの いじめ』に なってしまうよ。がめんの むこうには ほんとうの ひとが いることを わすれないで！",
                is_safe: false,
            },
        ],
        lesson_keyword: "やさしい ことばと ネットいじめぼうし",
        lesson_summary: "SNSでは『あいてが どう おもうか』を かんがえて、やさしい ことばを えらぶ ゆうきを もとう！",
    },
    MoralEpisode {
        episode_title: "第2話：びっくりする ウワサ（フェイクニュース）",
        setting_story: "SNSで『あしたから ぜんこくの がっこうが 1かげつ おやすみに なる！』という とうこうが 1まんかいも シェアされていたよ。ほんとうかな？",
        scene_box_title: "📰 バズっている とうこう",
        scene_box_body: "「【速報】明日から全国の学校が1か月休み決定！ みんなに教えてあげよう！」（いいね 10,000）",
        question: "この じょうほう、どう たしかめる？",
        choices: [
            MoralChoice {
                text: "いいねが おおいから ほんとうだと おもって すぐ シェアする",
                outcome_story: "それは ウソ（フェイクニュース）だった！ ウソを ひろめて ともだちを こまらせて しまったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "がっこうの おしらせや テレビの ニュースなど、こうしきじょうほうで たしかめる",
                outcome_story: "こうしきじょうほうを みて ウソだと みぬけたよ！ ただしい じょうほうを みきわめる ちからが ついたね！",
                is_safe: true,
            },
            MoralChoice {
                text: "ウソかもしれないけど おもしろいから みんなに おくる",
                outcome_story: "おもしろはんぶんで ウソを ひろめると、おおきな めいわくや トラブルに なってしまうよ！",
                is_safe: false,
            },
        ],
        lesson_keyword: "ただしい じょうほうを みきわめる",
        lesson_summary: "いいねの かずだけで しんじず、『だれが はっしんしたか』『こうしきじょうほうか』を たしかめよう！",
    },
    MoralEpisode {
        episode_title: "第3話：すきな いけん ばかり でてくる SNS",
        setting_story: "まいにち SNSで じぶんが すきな どうぶつ（いぬ）の どうがばかり みていたら、おすすめが いぬの はなし ばかりに なって、『いぬがいちばん！』という いけんしか みえなくなってきたよ。",
        scene_box_title: "🔍 おすすめの しくみ",
        scene_box_body: "SNSの AIが『あなたが すきな じょうほう』ばかりを じどうで えらんで みせているよ。",
        question: "かたよった かんがえに ならないために、どうする？",
        choices: [
            MoralChoice {
                text: "ねこや とり など、いろいろな たちばの いけんや 本も みてみる",
                outcome_story: "いろいろな どうぶつの いいところも しれて、ひろい しやで かんがえられる ように なったよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "じぶんの すきな いけんだけ みて、ほかの いけんは みない",
                outcome_story: "『フィルターバブル』の なかに とじこもって、せまい かんがえかた しか できなく なってしまうよ。",
                is_safe: false,
            },
            MoralChoice {
                text: "おすすめに でてきた じょうほうだけを ぜんぶ しんじる",
                outcome_story: "おすすめは じぶんに あわせて えらばれた いちぶの じょうほう だよ。いろんな じょうほうを くらべよう！",
                is_safe: false,
            },
        ],
        lesson_keyword: "フィルターバブルと エコーチェンバー",
        lesson_summary: "SNSは すきな じょうほうばかり みせる しくみが あるよ。いろいろな いけんや 本も みて バランスよく かんがえよう！",
    },
];

struct Review {
    clue: [&'static str; 3],
    follow_up: [&'static str; 3],
}

const REVIEWS: [[Review; 3]; 4] = [
    [
        Review {
            clue: [
                "ともだちの 顔が 写っている",
                "すべりだいが 赤い",
                "えんそくが たのしかった",
            ],
            follow_up: [
                "写真を 見せる 前に 本人と 確かめる",
                "べつの 人に ひろめてもらう",
                "へんじが なくても のせる",
            ],
        },
        Review {
            clue: [
                "ゲームを やめる 時間を きめていた",
                "ゲームの 音が なった",
                "ゲームに 点数が ある",
            ],
            follow_up: [
                "次は 終わる 時間に アラームを かける",
                "時間の 約束を かくす",
                "おそくまで あそぶ 日を ふやす",
            ],
        },
        Review {
            clue: [
                "文字だけでは 声の 調子が わからない",
                "手紙には 封筒が ある",
                "文字が 大きく 書ける",
            ],
            follow_up: [
                "読みかえして 気もちが つたわる 言葉を 足す",
                "やさしい 言葉を けす",
                "同じ 文を 何度も おくる",
            ],
        },
    ],
    [
        Review {
            clue: [
                "公開の 場所で なまえや 学校を 聞かれた",
                "ゲームに なかまが いる",
                "掲示板に 文字が 多い",
            ],
            follow_up: [
                "学校や 住所を 出さず、こまったら 大人に 相談",
                "別の けいじばんで 学校を 書く",
                "ともだちの 名前なら 書いてよい",
            ],
        },
        Review {
            clue: [
                "別の 人が つくった 絵で、使ってよいか 不明",
                "絵に いろが ついている",
                "画面で 大きく 見える",
            ],
            follow_up: [
                "使える 条件を さがすか、自分で つくる",
                "作者の 名まえを 消す",
                "友だちが 使っていたら 使う",
            ],
        },
        Review {
            clue: [
                "見る 場所や 時間の ルールが ある",
                "どうがの タイトルが 長い",
                "タブレットの 色が 明るい",
            ],
            follow_up: [
                "見る 時間を 決めて、途中で 休けいする",
                "目が つかれても つづける",
                "時間を 知られないように する",
            ],
        },
    ],
    [
        Review {
            clue: [
                "心あたりが なく、リンク先で じょうほうを 求める",
                "メッセージに 絵が ある",
                "画面で 文字を 読める",
            ],
            follow_up: [
                "リンクを 押さず、信頼できる 大人に 見せる",
                "リンクを 開いてから 聞く",
                "友だちに 転送して 試してもらう",
            ],
        },
        Review {
            clue: [
                "無料と あっても、課金や 許可を 求める",
                "アイコンに ゲームの 絵が ある",
                "アプリの 名前が 短い",
            ],
            follow_up: [
                "入れる前に、料金と 何を 許可するかを 大人と 確認",
                "分からない 許可は ぜんぶ OK",
                "無料なら 先に 入れる",
            ],
        },
        Review {
            clue: [
                "会ったことの ない 人が 自分の 写真を 求めた",
                "メッセージが 短い",
                "同じ ゲームが すき",
            ],
            follow_up: [
                "写真を 送らず、やりとりを 大人に 相談する",
                "少し かくした 顔なら 送る",
                "別の アカウントで 写真を 送る",
            ],
        },
    ],
    [
        Review {
            clue: [
                "公開の コメントで だれかを 傷つけようと している",
                "コメントに 返事が ある",
                "何人かが ニックネームを 使う",
            ],
            follow_up: [
                "書き返して 広げず、大人や サービスに 相談する",
                "同じ 言葉で 言い返す",
                "面白い コメントとして 広げる",
            ],
        },
        Review {
            clue: [
                "発信した 人や もとの 情報が 確かめられない",
                "たくさんの 人が 反応した",
                "見出しに 大きな 字が ある",
            ],
            follow_up: [
                "広める 前に、もとの 発表や 日付を 確かめる",
                "いいねが 多ければ すぐ 送る",
                "見出しだけで 本当だと 決める",
            ],
        },
        Review {
            clue: [
                "似た 意見の おすすめばかりが ならんでいる",
                "SNSが カラフルに 見える",
                "投稿が 新しい 順で 出る",
            ],
            follow_up: [
                "別の 立場の 資料を さがして、根拠を くらべる",
                "同じ おすすめを もっと 見る",
                "意見の 数だけで 正しさを 決める",
            ],
        },
    ],
];

impl MoralSecurityGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        Self {
            level,
            step,
            episode_idx: 0,
            selected_choice: None,
            cleared_current_ep: false,
            review: 0,
            review_wrong: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, level: u8, step: u8, voice: &mut VoicePlayer) -> bool {
        let count = match (self.level, self.step) {
            (1, 1..=6) => 1,
            (4, 7..=12) => 3,
            _ => 2,
        };
        let reviews = match (self.level, self.step) {
            (1, 1..=6) => 0,
            (1..=2, _) => 1,
            _ => 2,
        };
        let all_cleared = self.episode_idx >= count;
        let index = (usize::from(self.step - 1) + self.episode_idx) % 3;
        let story = VoiceCue::Stage("moral.story", self.level, index as u8 + 1);

        let (mood, guide_msg) = if all_cleared {
            (
                PicoMood::Happy,
                "ぜんぶの 場面で、安全な 行動を えらべたよ！",
            )
        } else if self.review_wrong {
            (
                PicoMood::Surprised,
                "場面の きろくを よみなおして、えらんだ 行動と つなげてみよう。",
            )
        } else if self.cleared_current_ep && self.review < reviews {
            (
                PicoMood::Normal,
                "行動を えらんだね。なぜ そうするか、次に 何を するかも かんがえよう。",
            )
        } else if self.cleared_current_ep {
            (
                PicoMood::Happy,
                "〇 よかったね！ たいせつな ルールを おぼえたよ！『つぎのおはなしへ』を おそう！",
            )
        } else if self.selected_choice.is_some() {
            (
                PicoMood::Surprised,
                "うーん、たいへんな ことに なっちゃった！ もういちど べつの こうどうを えらんでみよう！",
            )
        } else {
            (
                PicoMood::Normal,
                "おはなしを よく よんで、『あなたなら どうする？』を えらんでみよう！",
            )
        };

        let cue = if all_cleared {
            VoiceCue::Clear
        } else if self.review_wrong {
            VoiceCue::Guide("moral.retry")
        } else if self.cleared_current_ep && self.review < reviews {
            VoiceCue::Guide(if self.review == 0 { "moral.clue" } else { "moral.followup" })
        } else if self.cleared_current_ep {
            VoiceCue::Stage("moral.summary", self.level, index as u8 + 1)
        } else if self.selected_choice.is_some() {
            VoiceCue::Guide("moral.wrong")
        } else {
            story
        };
        draw_pico_guide(ui, mood, guide_msg, voice, cue);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let progress = self.episode_idx as f32 / count as f32;
            ui.horizontal_wrapped(|ui| {
                ui.strong("まもりゲージ：");
                ui.add(
                    egui::ProgressBar::new(progress)
                        .desired_width(240.0)
                        .text(format!("{} / {} わ クリア", self.episode_idx, count)),
                );
            });
            ui.add_space(10.0);

            if all_cleared {
                if pill_button(
                    ui,
                    "もういちど はじめから ちょうせん",
                    egui::Color32::from_rgb(56, 148, 255),
                )
                .clicked()
                {
                    *self = Self::for_stage(level, step);
                }
                return;
            }

            let ep = &episodes_for_level(self.level)[index];
            let review = &REVIEWS[usize::from(self.level - 1)][index];

            // エピソードタイトル＆物語導入
            let title = ep
                .episode_title
                .split_once('：')
                .map_or(ep.episode_title, |(_, name)| name);
            ui.label(
                egui::RichText::new(format!("第{}話  {title}", self.episode_idx + 1))
                    .size(19.0)
                    .strong()
                    .color(egui::Color32::from_rgb(220, 75, 110)),
            );
            ui.add_space(6.0);
            ui.label(egui::RichText::new(ep.setting_story).size(16.0));
            voice_button(ui, voice, story, "おはなしを きく");
            ui.add_space(8.0);

            // 場面再現ボックス（模擬スマホ・手紙・SNS画面）
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(255, 249, 232))
                .stroke(egui::Stroke::new(
                    2.0,
                    egui::Color32::from_rgb(245, 195, 85),
                ))
                .corner_radius(12.0)
                .inner_margin(egui::Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(ep.scene_box_title)
                            .strong()
                            .size(14.0)
                            .color(egui::Color32::from_rgb(180, 110, 0)),
                    );
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(ep.scene_box_body).size(15.5));
                });

            ui.add_space(12.0);
            ui.label(egui::RichText::new(ep.question).size(17.0).strong());
            ui.add_space(8.0);

            // 3つの選択肢
            if !self.cleared_current_ep {
                for (i, choice) in ep.choices.iter().enumerate() {
                    let is_picked_wrong = self.selected_choice == Some(i) && !choice.is_safe;
                    let col = if is_picked_wrong {
                        egui::Color32::from_rgb(210, 95, 95)
                    } else {
                        egui::Color32::from_rgb(76, 138, 245)
                    };
                    let cue = VoiceCue::Stage("moral.choice", self.level, (index * 3 + i + 1) as u8);
                    if spoken_choice(ui, voice, cue, &format!("{}. {}", i + 1, choice.text), col) {
                        self.selected_choice = Some(i);
                        if choice.is_safe {
                            self.cleared_current_ep = true;
                        }
                    }
                    ui.add_space(6.0);
                }
            }

            // 選んだ結果の「その後ストーリー」＆解説カード
            if let Some(picked) = self.selected_choice {
                let ch = &ep.choices[picked];
                ui.add_space(8.0);
                let (bg, border, title_col, head) = if ch.is_safe {
                    (
                        egui::Color32::from_rgb(232, 252, 238),
                        egui::Color32::from_rgb(56, 184, 104),
                        egui::Color32::from_rgb(20, 130, 60),
                        "〇 よかったね！（そのあとの おはなし）",
                    )
                } else {
                    (
                        egui::Color32::from_rgb(255, 236, 236),
                        egui::Color32::from_rgb(230, 85, 85),
                        egui::Color32::from_rgb(190, 40, 40),
                        "× もし そうしたら…（そのあとの おはなし）",
                    )
                };
                egui::Frame::new()
                    .fill(bg)
                    .stroke(egui::Stroke::new(2.0, border))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(head)
                                .strong()
                                .size(15.0)
                                .color(title_col),
                        );
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(ch.outcome_story).size(15.5));
                        if ch.is_safe && self.review < reviews {
                            let (question, answers) = if self.review == 0 {
                                (
                                    "どの てがかりで、どうするか きめた？",
                                    review.clue,
                                )
                            } else {
                                (
                                    "このあと どうすれば、こまったことが ひろがらない？",
                                    review.follow_up,
                                )
                            };
                            ui.strong(question);
                            let shift =
                                (usize::from(self.step) + self.review + self.episode_idx) % 3;
                            let prefix = if self.review == 0 { "moral.clue_choice" } else { "moral.next_choice" };
                            for slot in 0..3 {
                                let choice = (slot + 3 - shift) % 3;
                                let cue = VoiceCue::Stage(prefix, self.level, (index * 3 + choice + 1) as u8);
                                if spoken_choice(
                                    ui,
                                    voice,
                                    cue,
                                    answers[choice],
                                    egui::Color32::from_rgb(129, 61, 104),
                                ) {
                                    self.review_wrong = choice != 0;
                                    if !self.review_wrong {
                                        self.review += 1;
                                    }
                                }
                            }
                        } else if ch.is_safe {
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(format!(
                                    "★ きょうの たいせつな ことば：【{}】",
                                    ep.lesson_keyword
                                ))
                                .strong()
                                .size(15.0)
                                .color(egui::Color32::from_rgb(30, 110, 200)),
                            );
                            ui.label(egui::RichText::new(ep.lesson_summary).size(15.0));
                            ui.add_space(8.0);
                            let next = if self.episode_idx + 1 == count {
                                "おはなしを おえる"
                            } else {
                                "つぎの おはなしへ ▶"
                            };
                            if pill_button(ui, next, egui::Color32::from_rgb(38, 184, 124))
                                .clicked()
                            {
                                self.episode_idx += 1;
                                self.selected_choice = None;
                                self.cleared_current_ep = false;
                                self.review = 0;
                                self.review_wrong = false;
                            }
                        }
                    });
            }
        });
        all_cleared
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_missions_require_the_planned_order_and_exclude_extra_scenes() {
        for storyboard in &STORYBOARDS {
            let mut timeline: Vec<_> = (0..storyboard.length).collect();
            assert!(storyboard.accepts(&timeline));
            timeline.swap(0, 1);
            assert!(!storyboard.accepts(&timeline));
            timeline.swap(0, 1);
            timeline.push(storyboard.length);
            assert!(!storyboard.accepts(&timeline));
        }
    }

    #[test]
    fn test_device_data_modes_match_curriculum_titles() {
        assert_eq!(DeviceDataGame::for_stage(1, 1).mode, DeviceMode::PcPower);
        assert_eq!(DeviceDataGame::for_stage(1, 2).mode, DeviceMode::Camera);
        assert_eq!(DeviceDataGame::for_stage(1, 4).mode, DeviceMode::Camera);
        assert_eq!(DeviceDataGame::for_stage(1, 5).mode, DeviceMode::Paint);
        assert_eq!(DeviceDataGame::for_stage(2, 1).mode, DeviceMode::FileFolder);
        assert_eq!(DeviceDataGame::for_stage(2, 5).mode, DeviceMode::VideoEdit);
        assert_eq!(DeviceDataGame::for_stage(3, 1).mode, DeviceMode::DataScience);
        assert_eq!(DeviceDataGame::for_stage(4, 12).mode, DeviceMode::DataScience);
    }

    #[test]
    fn test_moral_episodes_have_rich_stories_and_exactly_one_safe_choice() {
        for lv in 1..=4 {
            let eps = episodes_for_level(lv);
            assert_eq!(eps.len(), 3);
            for ep in eps {
                assert!(ep.setting_story.chars().count() >= 30);
                assert!(!ep.lesson_keyword.is_empty());
                let safe_count = ep.choices.iter().filter(|c| c.is_safe).count();
                assert_eq!(safe_count, 1, "Episode {} must have exactly 1 safe choice", ep.episode_title);
                for ch in &ep.choices {
                    assert!(ch.outcome_story.chars().count() >= 20);
                }
            }
        }
    }
}
