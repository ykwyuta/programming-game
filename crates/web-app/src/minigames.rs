use crate::theme::{card_frame, draw_pico_guide, pill_button, PicoMood};
use eframe::egui;

/// 1. ひらめきの島（プログラミング的思考）：1マスずつアニメーション実行するロボット迷路パズル
pub struct ThinkingGame {
    pub grid_size: usize,
    pub start: (usize, usize),
    pub goal: (usize, usize),
    pub walls: Vec<(usize, usize)>,
    pub commands: Vec<Dir>,
    pub robot_pos: (usize, usize),
    pub trail: Vec<(usize, usize)>,
    pub is_running: bool,
    pub exec_index: usize,
    pub step_timer: f32,
    pub cleared: bool,
    pub hit_wall: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub fn label(&self) -> &'static str {
        match self {
            Dir::Up => "⬆ うえへ 1マス",
            Dir::Down => "⬇ したへ 1マス",
            Dir::Left => "⬅ ひだりへ 1マス",
            Dir::Right => "➡ みぎへ 1マス",
        }
    }
}

impl Default for ThinkingGame {
    fn default() -> Self {
        Self {
            grid_size: 5,
            start: (0, 4),
            goal: (4, 0),
            walls: vec![(1, 4), (1, 3), (3, 1), (3, 2)],
            commands: Vec::new(),
            robot_pos: (0, 4),
            trail: vec![(0, 4)],
            is_running: false,
            exec_index: 0,
            step_timer: 0.0,
            cleared: false,
            hit_wall: false,
        }
    }
}

impl ThinkingGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        let variant = ((level as usize - 1) * 12 + (step as usize - 1)) % 3;
        let (start, goal, walls) = match variant {
            0 => ((0, 4), (4, 0), vec![(1, 4), (1, 3), (3, 1), (3, 2)]),
            1 => ((0, 0), (4, 4), vec![(1, 0), (1, 1), (2, 3), (3, 3), (3, 2)]),
            _ => ((0, 2), (4, 2), vec![(2, 1), (2, 2), (2, 3)]),
        };
        Self {
            grid_size: 5,
            start,
            goal,
            walls,
            commands: Vec::new(),
            robot_pos: start,
            trail: vec![start],
            is_running: false,
            exec_index: 0,
            step_timer: 0.0,
            cleared: false,
            hit_wall: false,
        }
    }

    pub fn reset_run(&mut self) {
        self.robot_pos = self.start;
        self.trail = vec![self.start];
        self.is_running = false;
        self.exec_index = 0;
        self.step_timer = 0.0;
        self.cleared = false;
        self.hit_wall = false;
    }

    pub fn start_run(&mut self) {
        self.reset_run();
        if !self.commands.is_empty() {
            self.is_running = true;
            self.step_timer = 0.0;
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        if !self.is_running {
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        self.step_timer += dt;
        ctx.request_repaint();

        if self.step_timer >= 0.24 {
            self.step_timer = 0.0;
            if self.exec_index >= self.commands.len() {
                self.is_running = false;
                return;
            }
            let cmd = self.commands[self.exec_index];
            let (mut x, mut y) = self.robot_pos;
            match cmd {
                Dir::Up => y = y.saturating_sub(1),
                Dir::Down => y = (y + 1).min(self.grid_size - 1),
                Dir::Left => x = x.saturating_sub(1),
                Dir::Right => x = (x + 1).min(self.grid_size - 1),
            }
            if self.walls.contains(&(x, y)) {
                self.hit_wall = true;
                self.is_running = false;
                return;
            }
            self.robot_pos = (x, y);
            self.trail.push((x, y));
            self.exec_index += 1;
            if self.robot_pos == self.goal {
                self.cleared = true;
                self.is_running = false;
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, level: u8, step: u8, title: &str) -> bool {
        self.tick(ui.ctx());

        let (mood, msg) = if self.cleared {
            (PicoMood::Happy, "やったね！クリア！バッチリ ゴールできたよ！")
        } else if self.hit_wall {
            (
                PicoMood::Surprised,
                "ドン！かべに ぶつかっちゃった！めいれいを なおしてみよう！",
            )
        } else if self.is_running {
            (PicoMood::Normal, "じっこうちゅう！ピコが うごいているよ…")
        } else {
            (
                PicoMood::Normal,
                "めいれいを じゅんばんに ならべて、ピコを ★ゴール へ みちびこう！",
            )
        };
        ui.heading(format!("ひらめきのしま  レベル{level} ステップ{step}：{title}"));
        draw_pico_guide(ui, mood, msg);
        ui.add_space(10.0);

        ui.horizontal_top(|ui| {
            card_frame().show(ui, |ui| {
                ui.set_min_width(250.0);
                ui.strong("1. めいれいを ついか");
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if pill_button(ui, "⬆ うえ", egui::Color32::from_rgb(56, 148, 255)).clicked() {
                        self.commands.push(Dir::Up);
                    }
                    if pill_button(ui, "⬇ した", egui::Color32::from_rgb(56, 148, 255)).clicked() {
                        self.commands.push(Dir::Down);
                    }
                });
                ui.horizontal(|ui| {
                    if pill_button(ui, "⬅ ひだり", egui::Color32::from_rgb(56, 148, 255)).clicked() {
                        self.commands.push(Dir::Left);
                    }
                    if pill_button(ui, "➡ みぎ", egui::Color32::from_rgb(56, 148, 255)).clicked() {
                        self.commands.push(Dir::Right);
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if pill_button(ui, "▶ じっこう！", egui::Color32::from_rgb(38, 184, 124)).clicked() {
                        self.start_run();
                    }
                    if pill_button(ui, "けす", egui::Color32::from_rgb(235, 95, 95)).clicked() {
                        self.commands.clear();
                        self.reset_run();
                    }
                });
                ui.add_space(10.0);
                ui.strong(format!("2. ならべた めいれい ({}こ):", self.commands.len()));
                let mut remove_idx = None;
                egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                    for (i, c) in self.commands.iter().enumerate() {
                        let active = self.is_running && self.exec_index == i;
                        let bg = if active {
                            egui::Color32::from_rgb(255, 224, 92)
                        } else {
                            egui::Color32::from_rgb(238, 246, 255)
                        };
                        egui::Frame::new()
                            .fill(bg)
                            .corner_radius(8.0)
                            .inner_margin(egui::Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(format!("{}. {}", i + 1, c.label()));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("×").clicked() {
                                            remove_idx = Some(i);
                                        }
                                    });
                                });
                            });
                    }
                });
                if let Some(i) = remove_idx {
                    self.commands.remove(i);
                }
            });

            ui.add_space(12.0);

            card_frame().show(ui, |ui| {
                let cell = 60.0;
                let total = cell * self.grid_size as f32;
                let (rect, _) = ui.allocate_exact_size(egui::vec2(total, total), egui::Sense::hover());
                let painter = ui.painter_at(rect);

                for gy in 0..self.grid_size {
                    for gx in 0..self.grid_size {
                        let r = egui::Rect::from_min_size(
                            egui::pos2(rect.left() + gx as f32 * cell, rect.top() + gy as f32 * cell),
                            egui::vec2(cell - 4.0, cell - 4.0),
                        );
                        let fill = if self.walls.contains(&(gx, gy)) {
                            egui::Color32::from_rgb(92, 108, 134)
                        } else if (gx, gy) == self.goal {
                            egui::Color32::from_rgb(255, 232, 128)
                        } else if self.trail.contains(&(gx, gy)) {
                            egui::Color32::from_rgb(200, 236, 255)
                        } else {
                            egui::Color32::from_rgb(238, 248, 255)
                        };
                        painter.rect_filled(r, 10.0, fill);
                        if self.trail.contains(&(gx, gy)) && (gx, gy) != self.robot_pos {
                            painter.circle_filled(r.center(), 5.0, egui::Color32::from_rgb(90, 180, 255));
                        }
                        if (gx, gy) == self.goal {
                            painter.text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                "★",
                                egui::FontId::proportional(28.0),
                                egui::Color32::from_rgb(230, 145, 0),
                            );
                        }
                        if (gx, gy) == self.robot_pos {
                            let col = if self.hit_wall {
                                egui::Color32::from_rgb(235, 80, 80)
                            } else {
                                egui::Color32::from_rgb(56, 148, 255)
                            };
                            painter.circle_filled(r.center(), 21.0, col);
                            painter.circle_stroke(r.center(), 21.0, egui::Stroke::new(3.0, egui::Color32::WHITE));
                            painter.text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                if self.hit_wall { "ドン!" } else { "ピコ" },
                                egui::FontId::proportional(12.0),
                                egui::Color32::WHITE,
                            );
                        }
                    }
                }
            });
        });
        self.cleared
    }
}

/// 2. つたえる島（情報デザイン）：分類＆アニメーション棒グラフづくり
pub struct InfoDesignGame {
    pub remaining: Vec<(&'static str, usize)>,
    pub counts: [usize; 3],
    pub anim_heights: [f32; 3],
    pub feedback: String,
    pub last_ok: Option<bool>,
    pub cleared: bool,
}

impl Default for InfoDesignGame {
    fn default() -> Self {
        Self {
            remaining: vec![
                ("🍎 りんご", 0),
                ("🍌 バナナ", 1),
                ("🍓 いちご", 0),
                ("🍈 メロン", 2),
                ("🍋 レモン", 1),
                ("🍅 トマト", 0),
            ],
            counts: [0, 0, 0],
            anim_heights: [0.0, 0.0, 0.0],
            feedback: "カードを いろごとに ぶんるいして ぼうグラフを つくろう！".to_string(),
            last_ok: None,
            cleared: false,
        }
    }
}

impl InfoDesignGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        let variant = ((level as usize - 1) * 12 + (step as usize - 1)) % 2;
        let remaining = if variant == 0 {
            vec![
                ("🍎 りんご", 0),
                ("🍌 バナナ", 1),
                ("🍓 いちご", 0),
                ("🍈 メロン", 2),
                ("🍋 レモン", 1),
                ("🍅 トマト", 0),
            ]
        } else {
            vec![
                ("🚒 しょうぼうしゃ", 0),
                ("🚕 タクシー", 1),
                ("🐸 カエル", 2),
                ("🐞 テントウムシ", 0),
                ("🌻 ひまわり", 1),
                ("🐢 カメ", 2),
            ]
        };
        Self {
            remaining,
            counts: [0, 0, 0],
            anim_heights: [0.0, 0.0, 0.0],
            feedback: "カードを いろごとに ぶんるいして ぼうグラフを つくろう！".to_string(),
            last_ok: None,
            cleared: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, level: u8, step: u8, title: &str) -> bool {
        // 棒グラフのスムーズな伸びアニメーション
        let mut animating = false;
        for i in 0..3 {
            let target = self.counts[i] as f32 * 44.0;
            let diff = target - self.anim_heights[i];
            if diff.abs() > 0.5 {
                self.anim_heights[i] += diff * 0.18;
                animating = true;
            } else {
                self.anim_heights[i] = target;
            }
        }
        if animating {
            ui.ctx().request_repaint();
        }

        let mood = if self.cleared {
            PicoMood::Happy
        } else if self.last_ok == Some(false) {
            PicoMood::Surprised
        } else if self.last_ok == Some(true) {
            PicoMood::Happy
        } else {
            PicoMood::Normal
        };
        ui.heading(format!("つたえるしま  レベル{level} ステップ{step}：{title}"));
        draw_pico_guide(ui, mood, &self.feedback);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            if let Some(&(item_name, correct_cat)) = self.remaining.first() {
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(255, 248, 224))
                        .stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(245, 195, 70)))
                        .corner_radius(12.0)
                        .inner_margin(egui::Margin::symmetric(16, 10))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(item_name).size(22.0).strong());
                        });
                    ui.add_space(12.0);
                    let cats = [
                        ("あか へいれる", egui::Color32::from_rgb(235, 80, 80)),
                        ("きいろ へいれる", egui::Color32::from_rgb(225, 175, 25)),
                        ("みどり へいれる", egui::Color32::from_rgb(56, 184, 104)),
                    ];
                    for (idx, (cat_name, col)) in cats.iter().enumerate() {
                        if pill_button(ui, cat_name, *col).clicked() {
                            if idx == correct_cat {
                                self.counts[idx] += 1;
                                self.remaining.remove(0);
                                self.last_ok = Some(true);
                                self.feedback = format!("〇 ピンポン！{item_name} を ぶんるいしたよ！");
                                if self.remaining.is_empty() {
                                    self.cleared = true;
                                    self.feedback = "★ クリア！わかりやすい ぼうグラフが かんせいしたよ！".to_string();
                                }
                            } else {
                                self.last_ok = Some(false);
                                self.feedback = "× おしい！もういちど いろを よくみてみよう！".to_string();
                            }
                        }
                    }
                });
            } else if pill_button(ui, "もういちど あそぶ", egui::Color32::from_rgb(56, 148, 255)).clicked() {
                *self = Self::default();
            }

            ui.add_space(12.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(440.0, 220.0), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 10.0, egui::Color32::from_rgb(246, 250, 255));
            painter.rect_stroke(
                rect,
                10.0,
                egui::Stroke::new(1.5, egui::Color32::from_rgb(200, 218, 240)),
                egui::StrokeKind::Inside,
            );

            // 目盛り線
            for step_line in 1..=3 {
                let y = rect.bottom() - 36.0 - step_line as f32 * 44.0;
                painter.line_segment(
                    [egui::pos2(rect.left() + 20.0, y), egui::pos2(rect.right() - 20.0, y)],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(220, 232, 246)),
                );
            }

            let colors = [
                egui::Color32::from_rgb(235, 80, 80),
                egui::Color32::from_rgb(240, 195, 40),
                egui::Color32::from_rgb(60, 190, 104),
            ];
            let labels = ["あか", "きいろ", "みどり"];
            for i in 0..3 {
                let h = self.anim_heights[i];
                let x = rect.left() + 64.0 + i as f32 * 124.0;
                let bar = egui::Rect::from_min_max(
                    egui::pos2(x, rect.bottom() - 36.0 - h),
                    egui::pos2(x + 70.0, rect.bottom() - 36.0),
                );
                painter.rect_filled(bar, 8.0, colors[i]);
                painter.text(
                    egui::pos2(x + 35.0, rect.bottom() - 16.0),
                    egui::Align2::CENTER_CENTER,
                    format!("{} ({})", labels[i], self.counts[i]),
                    egui::FontId::proportional(15.0),
                    egui::Color32::from_rgb(42, 54, 74),
                );
            }
        });
        self.cleared
    }
}

/// 3. どうぐとデータの島（機器操作・データサイエンス）：太さ・スタンプ・Undo対応ペイント工房
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PaintTool {
    Pen,
    StampStar,
    StampHeart,
    StampFlower,
}

pub struct DeviceDataGame {
    pub strokes: Vec<(Vec<egui::Pos2>, egui::Color32, f32)>,
    pub stamps: Vec<(egui::Pos2, &'static str, egui::Color32)>,
    pub current_color: egui::Color32,
    pub brush_size: f32,
    pub tool: PaintTool,
    pub prompt: &'static str,
    pub submitted: bool,
}

impl Default for DeviceDataGame {
    fn default() -> Self {
        Self::for_stage(1, 1)
    }
}

impl DeviceDataGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        let prompts = [
            "あかい「たいよう」を かいて、『かんせい！』をおそう！",
            "すきな「いえ」を かいて、『かんせい！』をおそう！",
            "★や♥のスタンプで「おかざり」をつくって、『かんせい！』をおそう！",
        ];
        let idx = ((level as usize - 1) * 12 + (step as usize - 1)) % prompts.len();
        Self {
            strokes: Vec::new(),
            stamps: Vec::new(),
            current_color: egui::Color32::from_rgb(40, 120, 240),
            brush_size: 6.0,
            tool: PaintTool::Pen,
            prompt: prompts[idx],
            submitted: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, level: u8, step: u8, title: &str) -> bool {
        let total_items = self.strokes.len() + self.stamps.len();
        let cleared = self.submitted && total_items >= 1;
        let (mood, msg) = if cleared {
            (PicoMood::Happy, "★ すてきな さくひんが かんせいしたね！")
        } else {
            (PicoMood::Normal, self.prompt)
        };
        ui.heading(format!("どうぐとデータのしま  レベル{level} ステップ{step}：{title}"));
        draw_pico_guide(ui, mood, msg);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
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
                    ("🌸スタンプ", PaintTool::StampFlower),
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
                ui.allocate_exact_size(egui::vec2(600.0, 320.0), egui::Sense::click_and_drag());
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
                                PaintTool::StampFlower => "🌸",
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

/// 4. まもりの島（情報モラル・セキュリティ）：シールドゲージ付き選択式防衛アドベンチャー
pub struct MoralSecurityGame {
    pub question_idx: usize,
    pub score: usize,
    pub last_result: Option<(bool, &'static str)>,
}

impl Default for MoralSecurityGame {
    fn default() -> Self {
        Self {
            question_idx: 0,
            score: 0,
            last_result: None,
        }
    }
}

struct MoralQuiz {
    scenario: &'static str,
    choices: [&'static str; 3],
    correct: usize,
    explanation: &'static str,
}

const MORAL_QUIZZES: [MoralQuiz; 3] = [
    MoralQuiz {
        scenario: "ともだちと とった しゃしんを インターネットに のせたいとき、どうする？",
        choices: [
            "ともだちに きかずに すぐ のせる",
            "かならず ともだちと おうちのひとに きいてからにする",
            "なまえと じゅうしょも いっしょに かく",
        ],
        correct: 1,
        explanation: "〇 せいかい！ひとの しゃしんを かってに つかわないことは『しょうぞうけん』を まもる だいじな ルールだよ！",
    },
    MoralQuiz {
        scenario: "しらない ひとから『プレゼントがあたったよ！このリンクをおしてね』と メッセージがきた！",
        choices: [
            "すぐ リンクを おして なまえを いれる",
            "あやしいので おさずに おうちのひとに そうだんする",
            "ともだち ぜんいんに おなじ メッセージを おくる",
        ],
        correct: 1,
        explanation: "〇 せいかい！あやしい リンクは『フィッシングさぎ』かも しれないよ。かならず おとなに そうだんしよう！",
    },
    MoralQuiz {
        scenario: "タブレットや ゲームを つかう じかんの ルール、どれが ただしい？",
        choices: [
            "おうちのひとと きめた じかんを まもって、めを やすめる",
            "よなかまで ずっと つづけ、ねむくても やめない",
            "めが いたくても がまんして つづける",
        ],
        correct: 0,
        explanation: "〇 せいかい！じかんの ルールを まもることで、めや からだの けんこうを まもれるよ！",
    },
];

impl MoralSecurityGame {
    pub fn ui(&mut self, ui: &mut egui::Ui, level: u8, step: u8, title: &str) -> bool {
        let cleared = self.question_idx >= MORAL_QUIZZES.len();
        let (mood, msg) = if cleared {
            (PicoMood::Happy, "★ クリア！じょうほうワールドの あんぜんを しっかり まもったよ！")
        } else if let Some((ok, m)) = self.last_result {
            (if ok { PicoMood::Happy } else { PicoMood::Surprised }, m)
        } else {
            (PicoMood::Normal, "ただしい こうどうを えらんで、じょうほうワールドを まもろう！")
        };

        ui.heading(format!("まもりのしま  レベル{level} ステップ{step}：{title}"));
        draw_pico_guide(ui, mood, msg);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            let progress = self.score as f32 / MORAL_QUIZZES.len() as f32;
            ui.horizontal(|ui| {
                ui.strong("🛡 まもりゲージ：");
                ui.add(
                    egui::ProgressBar::new(progress)
                        .desired_width(240.0)
                        .text(format!("{} / {}", self.score, MORAL_QUIZZES.len())),
                );
            });
            ui.add_space(10.0);

            if cleared {
                if pill_button(ui, "もういちど ちょうせん", egui::Color32::from_rgb(56, 148, 255)).clicked() {
                    *self = Self::default();
                }
                return;
            }

            let q = &MORAL_QUIZZES[self.question_idx];
            ui.label(
                egui::RichText::new(format!("Q{}. {}", self.question_idx + 1, q.scenario))
                    .size(18.0)
                    .strong(),
            );
            ui.add_space(10.0);

            for (i, choice) in q.choices.iter().enumerate() {
                if pill_button(
                    ui,
                    &format!("{}. {choice}", i + 1),
                    egui::Color32::from_rgb(76, 138, 245),
                )
                .clicked()
                {
                    if i == q.correct {
                        self.score += 1;
                        self.last_result = Some((true, q.explanation));
                        self.question_idx += 1;
                    } else {
                        self.last_result = Some((
                            false,
                            "× おしい！もういちど あんぜんな こうどうを かんがえてみよう！",
                        ));
                    }
                }
                ui.add_space(6.0);
            }
        });
        cleared
    }
}
