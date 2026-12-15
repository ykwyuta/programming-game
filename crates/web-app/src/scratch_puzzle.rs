//! ブロックの 5〜48問目の画面。うすく重ねたお手本を見ながら、プログラムを組む。

use crate::adventure::Stage;
use crate::audio::VoiceCue;
use crate::block_editor::BlockEditorState;
use crate::scratch_intro::{map_line, paint_arrow, paint_bubble};
use crate::theme::{
    INK, MUTED, PicoMood, draw_pico_guide, pill_button, section_title, voice_button,
};
use crate::{AppState, ScratchTab};
use curriculum::first_puzzles::{FOREST, HELLO};
use curriculum::scratch_missions::{self, INPUT, LOG, Mission, Picture, SCORE, Verdict};
use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, Ui, Vec2, pos2, vec2,
};
use scratch_ast::Value;
use scratch_vm::ScratchVm;

/// 1命令を見せる時間
const INTERVAL: f64 = 0.1;
/// ここから先は、まとめて進める命令数
const SLOW_STEPS: u64 = 150;
const GUIDE: Color32 = Color32::from_rgb(255, 176, 66);
const GUIDE_DARK: Color32 = Color32::from_rgb(190, 104, 12);
const BLUE: Color32 = Color32::from_rgb(56, 148, 255);

#[derive(Default)]
pub(super) struct ScratchPuzzle {
    mission: Option<&'static Mission>,
    samples: Vec<Picture>,
    /// いま見ている入力
    case: usize,
    passed: Vec<Option<bool>>,
    verdict: Option<Verdict>,
    /// いまの入力はできたが、ほかの入力でうまくいかない
    other_failed: bool,
    taken: Vec<(f64, f64, f64)>,
    score: f64,
    next_at: f64,
}

impl ScratchPuzzle {
    pub(super) fn new(stage: Stage) -> Self {
        let mission = scratch_missions::mission(stage.1, stage.2);
        let inputs = mission.map_or(&[][..], |mission| mission.inputs);
        Self {
            mission,
            samples: inputs
                .iter()
                .filter_map(|&input| Some(mission?.sample(input)))
                .collect(),
            passed: vec![None; inputs.len()],
            ..Self::default()
        }
    }

    pub(super) fn many_inputs(&self) -> bool {
        self.samples.len() > 1
    }
}

impl AppState {
    /// 1命令ずつ動かし、終わったらお手本とくらべる
    pub(super) fn advance_puzzle(&mut self, ctx: &egui::Context, stage: Stage) {
        let now = ctx.input(|input| input.time);
        if now < self.puzzle.next_at {
            return;
        }
        self.puzzle.next_at = now + INTERVAL;
        let count = if self.vm.executed_steps < SLOW_STEPS {
            1
        } else {
            30
        };
        for _ in 0..count {
            let before = self.vm.executed_steps;
            while self.vm.is_running() && self.vm.executed_steps == before {
                self.vm.step_frame_with_budget(INTERVAL, 1);
            }
            self.note_coin();
        }
        if !self.vm.is_running() {
            self.is_playing = false;
            self.judge_puzzle(ctx, stage);
        }
    }

    fn note_coin(&mut self) {
        let score = number(&self.vm, SCORE);
        if (score - self.puzzle.score).abs() > 0.01
            && let Some(pico) = self.vm.sprites.first()
        {
            let coin = (pico.x, pico.y, score - self.puzzle.score);
            self.puzzle.taken.push(coin);
        }
        self.puzzle.score = score;
    }

    fn judge_puzzle(&mut self, ctx: &egui::Context, stage: Stage) {
        let Some(mission) = self.puzzle.mission else {
            return;
        };
        let puzzle = &mut self.puzzle;
        let verdict = mission.check(&self.blocks, mission.inputs[puzzle.case]);
        let right = verdict == Verdict::Perfect;
        puzzle.verdict = Some(verdict);
        puzzle.passed[puzzle.case] = Some(right);
        puzzle.other_failed = false;
        if right {
            for (case, &input) in mission.inputs.iter().enumerate() {
                let passed = mission.check(&self.blocks, input) == Verdict::Perfect;
                puzzle.passed[case] = Some(passed);
                puzzle.other_failed |= !passed;
            }
        }
        if right && !self.puzzle.other_failed {
            self.mission_cleared = true;
            self.record_clear(ctx, stage);
        } else {
            self.draft.fails += 1;
        }
    }

    pub(super) fn load_puzzle_vm(&mut self, with_blocks: bool) {
        let puzzle = &mut self.puzzle;
        let Some(mission) = puzzle.mission else {
            return;
        };
        let blocks = if with_blocks { &self.blocks[..] } else { &[] };
        self.vm = ScratchVm::from_project(&mission.project(blocks, mission.inputs[puzzle.case]));
        puzzle.verdict = None;
        puzzle.other_failed = false;
        puzzle.taken.clear();
        puzzle.score = 0.0;
        puzzle.next_at = 0.0;
    }

    pub(super) fn render_scratch_studio(&mut self, ctx: &egui::Context, stage: Stage) {
        let Some(mission) = self.puzzle.mission else {
            return;
        };
        egui::TopBottomPanel::top("mission_bar")
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(8)))
            .show(ctx, |ui| self.mission_bar(ui, stage, mission));

        if ctx.screen_rect().width() < 870.0 {
            egui::CentralPanel::default().show(ctx, |ui| {
                self.puzzle_stage(ui, ctx, stage, mission, 264.0);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    for (tab, label) in ScratchTab::OPTIONS {
                        let chosen = self.scratch_tab == tab;
                        let button = egui::Button::new(label)
                            .selected(chosen)
                            .min_size(vec2(44.0, 40.0));
                        if ui.add(button).clicked() {
                            self.scratch_tab = tab;
                        }
                    }
                    self.block_counter(ui, mission);
                });
                egui::ScrollArea::vertical()
                    .id_salt((stage, self.scratch_tab))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.scratch_tab {
                        ScratchTab::Palette => self.editor.show_palette(
                            ui,
                            &mut self.blocks,
                            self.hiragana_mode,
                            stage.1,
                            false,
                        ),
                        ScratchTab::Program => self.render_scratch_workspace(ui, mission),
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
                    self.editor.show_palette(
                        ui,
                        &mut self.blocks,
                        self.hiragana_mode,
                        stage.1,
                        true,
                    );
                });
            });
        let stage_width = (ctx.screen_rect().width() * 0.37).clamp(265.0, 470.0);
        egui::SidePanel::right("stage_panel")
            .frame(side_frame)
            .default_width(stage_width)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    section_title(ui, 3, "うごかす");
                    self.puzzle_stage(ui, ctx, stage, mission, 450.0);
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.render_scratch_workspace(ui, mission));
        });
    }

    fn mission_bar(&mut self, ui: &mut Ui, stage: Stage, mission: &Mission) {
        let Stage(_, level, step) = stage;
        let task = VoiceCue::Stage("scratch.task", level, step);
        let judged = self.puzzle.verdict.filter(|_| !self.is_playing);
        let (mood, message, cue) = if self.mission_cleared && self.puzzle.many_inputs() {
            (
                PicoMood::Happy,
                "できた！ どちらの 入力でも、おてほんと おなじだよ！",
                VoiceCue::Guide("scratch.pass_two"),
            )
        } else if self.mission_cleared {
            (
                PicoMood::Happy,
                "できた！ じぶんで かんがえて、おてほんと おなじに できたね！",
                VoiceCue::Clear,
            )
        } else if self.puzzle.other_failed {
            (
                PicoMood::Surprised,
                "この 入力は せいかい！ でも、もう ひとつの 入力では ちがう けっかに なるよ。カードを かえて、ためしてみよう。",
                VoiceCue::Guide("scratch.alternate_failed"),
            )
        } else if let Some(verdict) = judged {
            let (message, key) = verdict_text(verdict);
            (PicoMood::Surprised, message, VoiceCue::Guide(key))
        } else {
            (PicoMood::Normal, mission.task, task)
        };
        draw_pico_guide(ui, mood, message, &mut self.voice, cue);
        if self.mission_cleared {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let forced = self.draft.fails >= 2;
            if forced || self.show_hint {
                let cue = VoiceCue::Stage("scratch.hint", level, step);
                voice_button(ui, &mut self.voice, cue, "▶ きく");
                ui.colored_label(MUTED, format!("ヒント：{}", mission.hint));
            }
            if !forced {
                let label = if self.show_hint {
                    "ヒントを かくす"
                } else {
                    "ヒント"
                };
                if ui
                    .add(egui::Button::new(label).min_size(vec2(44.0, 40.0)))
                    .clicked()
                {
                    self.show_hint = !self.show_hint;
                }
            }
            voice_button(
                ui,
                &mut self.voice,
                VoiceCue::ScratchControls,
                "そうさを きく",
            );
            if judged.is_some() {
                ui.colored_label(MUTED, format!("おだい：{}", mission.task));
            }
        });
    }

    fn block_counter(&self, ui: &mut Ui, mission: &Mission) {
        let used = scratch_missions::block_count(&self.blocks);
        let color = if used > mission.limit {
            Color32::from_rgb(190, 44, 56)
        } else {
            INK
        };
        ui.colored_label(color, format!("ブロック {used} / {}", mission.limit));
    }

    fn render_scratch_workspace(&mut self, ui: &mut Ui, mission: &Mission) {
        ui.horizontal_wrapped(|ui| {
            section_title(ui, 2, "たてに ならべる");
            self.block_counter(ui, mission);
        });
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

    fn puzzle_stage(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        stage: Stage,
        mission: &Mission,
        max_width: f32,
    ) {
        if self.puzzle.many_inputs() {
            ui.horizontal_wrapped(|ui| {
                for (case, input) in mission.inputs.iter().enumerate() {
                    let mark = match self.puzzle.passed[case] {
                        Some(true) => " ○",
                        Some(false) => " ×",
                        None => "",
                    };
                    let button = egui::Button::new(format!("入力 {input}{mark}"))
                        .selected(self.puzzle.case == case)
                        .min_size(vec2(72.0, 40.0));
                    if ui.add_enabled(!self.is_playing, button).clicked() {
                        self.puzzle.case = case;
                        self.reset_vm(stage);
                    }
                }
            });
        }
        self.sample_log(ui);
        self.puzzle_scene(ui, mission, max_width);
        ui.horizontal_wrapped(|ui| {
            let green = Color32::from_rgb(24, 115, 77);
            let ready = !self.blocks.is_empty() && !self.is_playing;
            let start = ui.add_enabled_ui(ready, |ui| pill_button(ui, "▶ スタート", green));
            if start.inner.clicked() {
                self.puzzle.passed.fill(None);
                self.rebuild_and_start_vm(stage);
            }
            let plain = Color32::from_rgb(232, 240, 233);
            let single = ui.add_enabled_ui(ready, |ui| pill_button(ui, "1つずつ", plain));
            if single.inner.clicked() {
                if !self.vm.is_running() {
                    self.rebuild_and_start_vm(stage);
                    self.is_playing = false;
                }
                let before = self.vm.executed_steps;
                while self.vm.is_running() && self.vm.executed_steps == before {
                    self.vm.step_single_instruction();
                }
                self.note_coin();
                if !self.vm.is_running() {
                    self.judge_puzzle(ctx, stage);
                }
            }
            if pill_button(ui, "もどす", plain).clicked() {
                self.reset_vm(stage);
            }
        });
        if stage.1 >= 2 {
            let mut facts = format!("スコア {}", number(&self.vm, SCORE));
            if self.puzzle.many_inputs() {
                facts = format!("入力 {}　{facts}", number(&self.vm, INPUT));
            }
            ui.label(facts);
        }
    }

    fn sample_log(&self, ui: &mut Ui) {
        let Some(sample) = self.puzzle.samples.get(self.puzzle.case) else {
            return;
        };
        if sample.log.is_empty() {
            return;
        }
        let mine: Vec<_> = self.vm.lists.get(LOG).map_or_else(Vec::new, |values| {
            values.iter().map(Value::to_string_val).collect()
        });
        egui::Grid::new("log_sample")
            .spacing(vec2(5.0, 4.0))
            .show(ui, |ui| {
                for (name, values) in [("おてほん", &sample.log), ("きみの", &mine)] {
                    ui.label(name);
                    for index in 0..sample.log.len().max(mine.len()).min(9) {
                        let value = values.get(index);
                        let wrong = value.is_some() && value != sample.log.get(index);
                        let (fill, text) = if wrong {
                            (
                                Color32::from_rgb(252, 214, 214),
                                Color32::from_rgb(150, 20, 34),
                            )
                        } else if value.is_some() {
                            (Color32::from_rgb(222, 238, 250), INK)
                        } else {
                            (Color32::from_rgb(240, 241, 235), MUTED)
                        };
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(28.0, 26.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 5.0, fill);
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            value.map_or("", String::as_str),
                            FontId::proportional(15.0),
                            text,
                        );
                    }
                    ui.end_row();
                }
            });
    }

    fn puzzle_scene(&self, ui: &mut Ui, mission: &Mission, max_width: f32) {
        let Some(sample) = self.puzzle.samples.get(self.puzzle.case) else {
            return;
        };
        let width = ui.available_width().min(max_width);
        // きろくだけの問題は、動きがないので舞台を低くする
        let only_log =
            sample.strokes.is_empty() && sample.coins.is_empty() && sample.spots.is_empty();
        let height = width * if only_log { 0.3 } else { 0.75 };
        let scale = width / 500.0;
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        self.paint_backdrop(&painter, rect, self.vm.backdrop == FOREST);
        let at = |x: f64, y: f64| rect.center() + vec2(x as f32, -y as f32) * scale;
        if !only_log {
            painter.rect_filled(rect, 6.0, Color32::from_white_alpha(120));
            paint_grid(&painter, rect, scale, mission.grid);
        }

        for line in &sample.strokes {
            let ends = [at(line.x1, line.y1), at(line.x2, line.y2)];
            painter.line_segment(ends, Stroke::new(8.0, GUIDE));
            for end in ends {
                painter.circle_filled(end, 4.0, GUIDE);
            }
        }
        for &(x, y, delta) in &sample.coins {
            let taken =
                self.puzzle.taken.iter().any(|coin| {
                    (coin.0 - x).hypot(coin.1 - y) < 1.5 && (coin.2 - delta).abs() < 0.01
                });
            paint_coin(&painter, at(x, y), (21.0 * scale).max(11.0), delta, taken);
        }
        let half = 34.0 * scale;
        for &(x, y, greets) in &sample.spots {
            painter.circle(
                at(x, y),
                half + 3.0,
                GUIDE.gamma_multiply(0.45),
                Stroke::new(3.0, GUIDE_DARK),
            );
            if greets {
                let above = at(x, y) - vec2(0.0, half + 11.0);
                paint_bubble(&painter, above, HELLO, 12.0, GUIDE_DARK);
            }
        }
        if sample.speech.as_deref() == Some(HELLO)
            && sample.spots.is_empty()
            && let Some(last) = sample.strokes.last()
        {
            let above = at(last.x2, last.y2) - vec2(0.0, half + 11.0);
            paint_bubble(&painter, above, HELLO, 12.0, GUIDE_DARK);
        }

        for line in &self.vm.pen_strokes {
            let [red, green, blue] = line.color;
            painter.line_segment(
                [at(line.x1, line.y1), at(line.x2, line.y2)],
                Stroke::new(3.0, Color32::from_rgb(red, green, blue)),
            );
        }
        for pico in &self.vm.sprites {
            let center = at(pico.x, pico.y);
            if let Some(textures) = &self.textures {
                painter.image(
                    textures.pico.id(),
                    Rect::from_center_size(center, Vec2::splat(half * 2.0)),
                    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            if !pico.is_clone {
                paint_arrow(&painter, center, half * 0.8, pico.direction as f32);
            }
            if let Some(speech) = &pico.speech {
                let above = center - vec2(0.0, half + 11.0);
                paint_bubble(&painter, above, speech, 13.0, BLUE);
            }
        }
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(1.5, Color32::GRAY),
            egui::StrokeKind::Inside,
        );
    }

    pub(super) fn open_puzzle(&mut self, stage: Stage) {
        self.puzzle = ScratchPuzzle::new(stage);
        self.editor = BlockEditorState::for_draft(&self.blocks);
        self.scratch_tab = ScratchTab::Palette;
    }
}

fn number(vm: &ScratchVm, name: &str) -> f64 {
    vm.global_vars.get(name).map_or(0.0, Value::to_number)
}

fn paint_grid(painter: &Painter, rect: Rect, scale: f32, grid: f64) {
    let gap = grid as f32 * scale;
    // 数字が重ならないように間をあける
    let every = (34.0 / gap).ceil().max(1.0) as i32;
    let center = rect.center();
    let label = |point: Pos2, value: i32| {
        painter.text(
            point,
            Align2::CENTER_CENTER,
            value,
            FontId::proportional(11.0),
            INK,
        );
    };
    let columns = (rect.width() / 2.0 / gap) as i32;
    for step in -columns..=columns {
        let x = center.x + step as f32 * gap;
        painter.vline(x, rect.y_range(), map_line(step));
        if step % every == 0 && (x - rect.left()).min(rect.right() - x) > 10.0 {
            label(pos2(x, rect.bottom() - 8.0), step * grid as i32);
        }
    }
    let rows = (rect.height() / 2.0 / gap) as i32;
    for step in -rows..=rows {
        let y = center.y - step as f32 * gap;
        painter.hline(rect.x_range(), y, map_line(step));
        if step % every == 0 && (y - rect.top()).min(rect.bottom() - y) > 18.0 {
            label(pos2(rect.left() + 13.0, y), step * grid as i32);
        }
    }
}

fn paint_coin(painter: &Painter, center: Pos2, radius: f32, delta: f64, taken: bool) {
    let (fill, border, text) = if taken {
        (
            Color32::from_rgb(214, 238, 214),
            Color32::from_rgb(52, 130, 78),
            Color32::from_rgb(34, 100, 56),
        )
    } else if delta < 0.0 {
        (
            Color32::from_rgb(70, 74, 88),
            Color32::from_rgb(30, 32, 42),
            Color32::WHITE,
        )
    } else {
        (
            Color32::from_rgb(255, 216, 92),
            Color32::from_rgb(190, 128, 0),
            Color32::from_rgb(92, 56, 0),
        )
    };
    painter.circle(center, radius, fill, Stroke::new(2.0, border));
    painter.text(
        center,
        Align2::CENTER_CENTER,
        delta,
        FontId::proportional(radius * 1.1),
        text,
    );
}

fn verdict_text(verdict: Verdict) -> (&'static str, &'static str) {
    match verdict {
        Verdict::Perfect => ("できた！", "scratch.first.clear"),
        Verdict::TooManyBlocks => (
            "けっかは ぴったり！ でも ブロックが おおいよ。おなじ ところを まとめられるかな？",
            "scratch.miss.blocks",
        ),
        Verdict::Endless => (
            "うごきが ながすぎて、おわらないみたい。くりかえしの かずを みてみよう。",
            "scratch.miss.endless",
        ),
        Verdict::Backdrop => (
            "ばしょが おてほんと ちがうよ。はいけいは どこかな？",
            "scratch.miss.backdrop",
        ),
        Verdict::MissingLine => (
            "まだ なぞれていない 線が あるよ。どこまで かけたかな？",
            "scratch.miss.line",
        ),
        Verdict::ExtraLine => (
            "おてほんに ない 線も かいちゃった。どこで はみだしたかな？",
            "scratch.miss.extra",
        ),
        Verdict::Spots => (
            "ピコの いる ばしょが、しるしと ちがうよ。だれが ずれているかな？",
            "scratch.miss.spots",
        ),
        Verdict::Greeting => (
            "ばしょは ぴったり！ でも、あいさつ している ピコが ちがうよ。",
            "scratch.miss.greeting",
        ),
        Verdict::MissingCoin => (
            "スコアを かえていない コインが あるよ。ピコは その ばしょに いたかな？",
            "scratch.miss.coin",
        ),
        Verdict::WrongCoin => (
            "スコアの かわりかたが、コインの かずと ちがうよ。どの コインかな？",
            "scratch.miss.value",
        ),
        Verdict::Log => (
            "きろくが おてほんと ちがうよ。なんばんめから ちがうかな？",
            "scratch.miss.log",
        ),
        Verdict::Speech => (
            "あと すこし！ さいごに、ピコは なんて いうのかな？",
            "scratch.miss.speech",
        ),
    }
}
