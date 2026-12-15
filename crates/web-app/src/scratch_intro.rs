use crate::AppState;
use crate::adventure::Stage;
use crate::audio::VoiceCue;
use crate::block_editor::{BlockEditorState, block_color, block_label};
use crate::theme::{
    INK, MUTED, PicoMood, RowAction, card_frame, draw_pico_guide, pill_button, program_row,
    section_title, voice_button,
};
use curriculum::first_puzzles::{self, Attempt, LOOKS, Outcome};
use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind,
    Ui, Vec2, pos2, vec2,
};
use scratch_ast::{Expr, Stmt, StmtKind, Value};
use serde::{Deserialize, Serialize};

const RUN_COLOR: Color32 = Color32::from_rgb(24, 115, 77);
const INTERVAL: f64 = 0.34;
const MAX_UNDO: usize = 20;
const MAX_BLOCKS: usize = 12;
const WRONG: Color32 = Color32::from_rgb(204, 48, 62);
const FULL: Rect = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
type Pose = (f64, f64, f64);

#[derive(Default, Deserialize, Serialize)]
pub(super) struct ScratchDraft {
    undo: Vec<Vec<Stmt>>,
    #[serde(skip)]
    dragging_edit: bool,
    #[serde(skip)]
    undo_clicked: bool,
    #[serde(skip)]
    save_failed: bool,
    /// このお題で うまく いかなかった かず
    #[serde(skip)]
    pub(super) fails: usize,
}

impl ScratchDraft {
    pub(super) fn load(stage: Stage) -> (Vec<Stmt>, Self) {
        crate::storage::read(&stage.draft_key()).unwrap_or_default()
    }
}

#[derive(Default)]
pub(super) struct ScratchPlayback {
    next_at: f64,
    motion: Option<(Pose, f64)>,
    attempt: Option<Attempt>,
    outcome: Option<Outcome>,
    facing: Option<f64>,
}

impl ScratchPlayback {
    pub(super) fn new(stage: Stage) -> Self {
        Self {
            attempt: stage.beginner_scratch().then(|| Attempt::new(stage.2)),
            ..Self::default()
        }
    }

    fn pose(&self, ctx: &egui::Context, end: Pose) -> Pose {
        let Some((start, at)) = self.motion else {
            return end;
        };
        let t = ((ctx.input(|input| input.time) - at) / (INTERVAL * 0.78)).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let turn = (end.2 - start.2 + 180.0).rem_euclid(360.0) - 180.0;
        (
            start.0 + (end.0 - start.0) * t,
            start.1 + (end.1 - start.1) * t,
            start.2 + turn * t,
        )
    }
}

impl AppState {
    pub(super) fn advance_scratch(&mut self, ctx: &egui::Context, stage: Stage) {
        if stage.beginner_scratch() {
            self.advance_first_puzzle(ctx, stage);
        } else {
            self.advance_puzzle(ctx, stage);
        }
        ctx.request_repaint();
    }

    /// 1命令ずつ動かす。けっかは、さいごの動きを見せてから出す
    fn advance_first_puzzle(&mut self, ctx: &egui::Context, stage: Stage) {
        let now = ctx.input(|input| input.time);
        let playback = &mut self.scratch_playback;
        let Some(attempt) = &mut playback.attempt else {
            return;
        };
        if now < playback.next_at {
            return;
        }
        playback.next_at = now + INTERVAL;
        let before = self.vm.executed_steps;
        if attempt.crash.is_none() {
            while self.vm.is_running() && self.vm.executed_steps == before {
                self.vm.step_frame_with_budget(INTERVAL, 1);
            }
        }
        if self.vm.executed_steps != before {
            let (x, y) = attempt.position();
            let direction = self.vm.sprites.first().map_or(90.0, |pico| pico.direction);
            playback.motion = Some(((x, y, playback.facing.unwrap_or(90.0)), now));
            playback.facing = Some(direction);
            attempt.observe(&self.vm);
            return;
        }
        let outcome = attempt.outcome();
        playback.outcome = Some(outcome);
        self.is_playing = false;
        if outcome == Outcome::Cleared {
            self.mission_cleared = true;
            self.record_clear(ctx, stage);
        } else {
            self.draft.fails += 1;
        }
    }

    pub(super) fn store_scratch_edits(
        &mut self,
        ctx: &egui::Context,
        stage: Stage,
        before: Vec<Stmt>,
    ) {
        let pointer_down = ctx.input(|input| input.pointer.primary_down());
        let undo_clicked = std::mem::take(&mut self.draft.undo_clicked);
        if self.blocks != before || undo_clicked {
            if !undo_clicked && !self.draft.dragging_edit {
                if self.draft.undo.len() == MAX_UNDO {
                    self.draft.undo.remove(0);
                }
                self.draft.undo.push(before);
            }
            self.draft.dragging_edit = pointer_down;
            self.draft.save_failed =
                !crate::storage::write(&stage.draft_key(), &(&self.blocks, &self.draft));
            if undo_clicked || stage.beginner_scratch() {
                self.reset_vm(stage);
            }
            ctx.request_repaint();
        }
        if !pointer_down {
            self.draft.dragging_edit = false;
        }
    }

    pub(super) fn scratch_undo_button(&mut self, ui: &mut Ui) {
        if ui
            .add_enabled(
                !self.draft.undo.is_empty() && !self.is_playing,
                egui::Button::new("ひとつ もどす").min_size(vec2(44.0, 44.0)),
            )
            .clicked()
            && let Some(previous) = self.draft.undo.pop()
        {
            self.blocks = previous;
            self.editor = BlockEditorState::for_draft(&self.blocks);
            self.draft.undo_clicked = true;
        }
        if self.draft.save_failed {
            ui.colored_label(MUTED, "この たんまつには ほぞん できなかったよ。");
        }
    }

    pub(super) fn render_beginner_scratch(&mut self, ctx: &egui::Context, stage: Stage) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt((stage, "beginner"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let width = ui.available_width().min(820.0);
                    ui.vertical_centered(|ui| {
                        ui.allocate_ui_with_layout(
                            vec2(width, 0.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_width(width);
                                self.beginner_scratch_contents(ui, stage);
                            },
                        );
                    });
                });
        });
    }

    fn beginner_scratch_contents(&mut self, ui: &mut Ui, stage: Stage) {
        let step = stage.2;
        let outcome = self.scratch_playback.outcome;
        let (task, hint) = first_puzzles::texts(step);
        let (message, cue) = if self.is_playing {
            (
                "ひかった ブロックと ピコを みてね。",
                VoiceCue::Guide("scratch.first.watch"),
            )
        } else if let Some(outcome) = outcome {
            outcome_text(outcome)
        } else {
            (task, VoiceCue::Stage("scratch.task", 1, step))
        };
        let mood = match outcome {
            Some(Outcome::Cleared) => PicoMood::Happy,
            Some(_) => PicoMood::Surprised,
            None => PicoMood::Normal,
        };
        draw_pico_guide(ui, mood, message, &mut self.voice, cue);
        if !self.mission_cleared && (self.show_hint || self.draft.fails >= 2) {
            ui.horizontal(|ui| {
                voice_button(
                    ui,
                    &mut self.voice,
                    VoiceCue::Stage("scratch.hint", 1, step),
                    "▶ きく",
                );
                ui.add(
                    egui::Label::new(RichText::new(format!("ヒント：{hint}")).color(MUTED)).wrap(),
                );
            });
        }
        // けっかを みながら なおせるように、つぎへの ボタンも ばめんの ちかくに おく
        let scene = |ui: &mut Ui, app: &mut AppState| {
            if step == 2 {
                app.sample_looks(ui);
            }
            app.first_scene(ui, step);
            ui.horizontal_wrapped(|ui| {
                if app.is_playing {
                    ui.add_enabled(
                        false,
                        egui::Button::new("▶ うごいているよ").min_size(vec2(44.0, 44.0)),
                    );
                    return;
                }
                if app.mission_cleared {
                    if let Some(next) = stage.next()
                        && pill_button(ui, "つぎの もんだいへ ▶", RUN_COLOR).clicked()
                    {
                        app.open_stage(next);
                    }
                    return;
                }
                let run = ui.add_enabled_ui(!app.blocks.is_empty(), |ui| {
                    pill_button(ui, "▶ スタート", RUN_COLOR)
                });
                if run.inner.clicked() {
                    app.rebuild_and_start_vm(stage);
                }
                if app.draft.fails < 2 {
                    let label = if app.show_hint {
                        "ヒントを かくす"
                    } else {
                        "ヒント"
                    };
                    if ui
                        .add(egui::Button::new(label).min_size(vec2(44.0, 44.0)))
                        .clicked()
                    {
                        app.show_hint = !app.show_hint;
                    }
                }
            });
            if outcome.is_some_and(|outcome| outcome != Outcome::Cleared) {
                ui.label(RichText::new(format!("おだい：{task}")).color(MUTED));
            }
        };
        if ui.available_width() >= 630.0 {
            ui.columns(2, |cols| {
                self.first_program(&mut cols[0], step);
                scene(&mut cols[1], self);
            });
        } else {
            scene(ui, self);
            self.first_program(ui, step);
        }
    }

    fn first_program(&mut self, ui: &mut Ui, step: u8) {
        let editable = !self.is_playing;
        section_title(ui, 1, "ブロックを えらぶ");
        ui.add_enabled_ui(editable && self.blocks.len() < MAX_BLOCKS, |ui| {
            ui.horizontal_wrapped(|ui| {
                for kind in first_puzzles::choices(step) {
                    if pill_button(ui, &first_label(&kind, step), block_color(&kind)).clicked() {
                        self.blocks.push(self.editor.make_stmt(kind));
                    }
                }
            });
        });
        card_frame().inner_margin(egui::Margin::same(9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_title(ui, 2, "うえから じゅんばんに うごく");
            if self.blocks.is_empty() {
                ui.colored_label(MUTED, "えらんだ ブロックが、ここに たてに ならぶよ。");
            }
            let running = self.vm.active_block_id.clone();
            let stopped = self
                .scratch_playback
                .attempt
                .as_ref()
                .is_some_and(|attempt| attempt.crash.is_some());
            let mut edit = None;
            for (index, stmt) in self.blocks.iter_mut().enumerate() {
                let is_running = |id: &String| running.as_ref() == Some(id);
                // とちゅうで とまったら、その ブロックを ひからせたままにする
                let active = (self.is_playing || stopped)
                    && (is_running(&stmt.id)
                        || matches!(&stmt.kind, StmtKind::Repeat { body, .. } if body.iter().any(|child| is_running(&child.id))));
                let color = block_color(&stmt.kind);
                ui.push_id(stmt.id.clone(), |ui| {
                    if let Some(action) =
                        program_row(ui, index, color, active, editable, |ui| {
                            block_content(ui, &mut stmt.kind, step, editable);
                        })
                    {
                        edit = Some((index, action));
                    }
                });
            }
            match edit {
                Some((index, RowAction::Earlier)) => self.blocks.swap(index, index - 1),
                Some((index, RowAction::Remove)) => {
                    self.blocks.remove(index);
                }
                None => {}
            }
            ui.horizontal_wrapped(|ui| self.scratch_undo_button(ui));
        });
    }

    /// お手本の絵と、じぶんの結果をならべる
    fn sample_looks(&self, ui: &mut Ui) {
        ui.label(
            RichText::new("おてほん（ひだりから じゅんばん）")
                .strong()
                .color(INK),
        );
        let gap = 6.0;
        let count = LOOKS.len() as f32;
        let width = ((ui.available_width() - gap * (count - 1.0)) / count).min(110.0);
        let (row, _) = ui.allocate_exact_size(
            vec2(width * count + gap * (count - 1.0), width * 0.86),
            Sense::hover(),
        );
        for (index, look) in LOOKS.iter().enumerate() {
            let rect = Rect::from_min_size(
                row.min + vec2(index as f32 * (width + gap), 0.0),
                vec2(width, row.height()),
            );
            let painter = ui.painter_at(rect);
            self.paint_backdrop(&painter, rect, look.forest);
            self.paint_pico(
                &painter,
                rect.center() + vec2(0.0, width * 0.1),
                width * 0.27,
                look.hat,
            );
            if look.hello {
                paint_speech(&painter, rect.center_top() + vec2(0.0, 11.0), 10.0);
            }
            let mark = self
                .scratch_playback
                .attempt
                .as_ref()
                .and_then(|attempt| attempt.looks.get(index))
                .map(|seen| seen == look);
            let border = match mark {
                Some(true) => RUN_COLOR,
                Some(false) => WRONG,
                None => Color32::GRAY,
            };
            painter.rect_stroke(
                rect,
                4.0,
                Stroke::new(if mark.is_some() { 4.0 } else { 1.5 }, border),
                StrokeKind::Inside,
            );
            let badge = rect.left_bottom() + vec2(12.0, -12.0);
            painter.circle_filled(badge, 10.0, border);
            painter.text(
                badge,
                Align2::CENTER_CENTER,
                match mark {
                    Some(true) => "○".to_owned(),
                    Some(false) => "×".to_owned(),
                    None => (index + 1).to_string(),
                },
                FontId::proportional(13.0),
                Color32::WHITE,
            );
        }
    }

    fn first_scene(&self, ui: &mut Ui, step: u8) {
        let width = ui.available_width().min(400.0);
        let scale = width / 400.0 * 0.8;
        let (rect, _) = ui.allocate_exact_size(vec2(width, width * 0.5), Sense::hover());
        let painter = ui.painter_at(rect);
        let at = |(x, y): (f64, f64)| rect.center() + vec2(x as f32, -y as f32) * scale;
        self.paint_backdrop(&painter, rect, self.vm.backdrop == first_puzzles::FOREST);
        let attempt = self.scratch_playback.attempt.as_ref();
        match step {
            1 => {
                let cell = first_puzzles::ROCK_GRID;
                for x in -3..=3 {
                    for y in -1..=1 {
                        let center = at((f64::from(x) * cell, f64::from(y) * cell));
                        painter.rect_filled(
                            Rect::from_center_size(center, Vec2::splat(cell as f32 * scale - 3.0)),
                            6.0,
                            Color32::from_white_alpha(120),
                        );
                    }
                }
                paint_goal(&painter, at(first_puzzles::ROCK_GOAL), scale);
                for rock in first_puzzles::ROCKS {
                    paint_rock(&painter, at(rock), 24.0 * scale);
                }
            }
            3 => {
                painter.rect_filled(rect, 6.0, Color32::from_rgb(64, 156, 196));
                for line in 0..9 {
                    let y = rect.top() + rect.height() * (line as f32 + 0.5) / 9.0;
                    let shift = if line % 2 == 0 { 0.1 } else { 0.55 };
                    for wave in 0..3 {
                        let x = rect.left() + rect.width() * (shift + wave as f32 * 0.34);
                        painter.line_segment(
                            [pos2(x, y), pos2(x + 16.0, y)],
                            Stroke::new(2.0, Color32::from_white_alpha(60)),
                        );
                    }
                }
                let stones = first_puzzles::stones();
                for stone in &stones {
                    painter.circle(
                        at(*stone),
                        17.0 * scale,
                        Color32::from_rgb(216, 205, 178),
                        Stroke::new(2.0, Color32::from_rgb(128, 116, 92)),
                    );
                }
                if let Some(&goal) = stones.last() {
                    paint_goal(&painter, at(goal), scale * 0.75);
                }
            }
            4 => self.paint_map(&painter, rect, scale, attempt),
            _ => {}
        }
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(2.0, Color32::GRAY),
            StrokeKind::Inside,
        );

        let Some(pico) = self.vm.sprites.first() else {
            return;
        };
        let end = attempt.map_or((pico.x, pico.y), |attempt| attempt.position());
        let (x, y, direction) = self
            .scratch_playback
            .pose(ui.ctx(), (end.0, end.1, pico.direction));
        let center = at((x, y));
        let half = match step {
            2 => 50.0,
            1 => 31.0,
            _ => 28.0,
        } * scale;
        let outcome = self.scratch_playback.outcome;
        if outcome == Some(Outcome::Water) {
            for ring in [1.0, 1.5] {
                painter.circle_stroke(
                    center,
                    half * ring,
                    Stroke::new(2.5, Color32::from_white_alpha(200)),
                );
            }
            paint_bubble(
                &painter,
                center - vec2(0.0, half + 14.0),
                "ボチャン！",
                14.0,
                WRONG,
            );
            // 水に しずんで、あたまだけ 見えている
            let above = painter.with_clip_rect(Rect::from_min_max(
                rect.min,
                pos2(rect.right(), center.y + half * 0.2),
            ));
            self.paint_pico(&above, center, half, false);
            return;
        }
        self.paint_pico(&painter, center, half, pico.current_costume % 2 == 1);
        if matches!(step, 1 | 3) {
            paint_arrow(&painter, center, half, direction as f32);
        }
        if outcome == Some(Outcome::Rock) {
            paint_bubble(
                &painter,
                center - vec2(0.0, half + 10.0),
                "ゴツン！",
                14.0,
                WRONG,
            );
        }
        if pico.speech.is_some() {
            paint_speech(&painter, center - vec2(0.0, half + 12.0), 14.0);
        }
    }

    fn paint_map(
        &self,
        painter: &Painter,
        rect: Rect,
        scale: f32,
        attempt: Option<&first_puzzles::Attempt>,
    ) {
        let center = rect.center();
        painter.rect_filled(rect, 6.0, Color32::from_white_alpha(110));
        let grid = first_puzzles::MAP_GRID as i32;
        let text = |point: Pos2, value: i32| {
            painter.text(
                point,
                Align2::CENTER_CENTER,
                value,
                FontId::proportional(12.0),
                INK,
            );
        };
        for step in -4..=4 {
            let x = center.x + (step * grid) as f32 * scale;
            painter.vline(x, rect.y_range(), map_line(step));
            text(pos2(x, rect.bottom() - 9.0), step * grid);
        }
        for step in -2..=2 {
            let y = center.y - (step * grid) as f32 * scale;
            painter.hline(rect.x_range(), y, map_line(step));
            if step != -2 {
                text(pos2(rect.left() + 14.0, y), step * grid);
            }
        }
        for (point, name) in [
            (pos2(rect.right() - 10.0, center.y - 10.0), "x"),
            (pos2(center.x + 10.0, rect.top() + 10.0), "y"),
        ] {
            let font = FontId::proportional(16.0);
            painter.text(point, Align2::CENTER_CENTER, name, font, RUN_COLOR);
        }
        let Some(textures) = &self.textures else {
            return;
        };
        let at = |(x, y): (f64, f64)| center + vec2(x as f32, -y as f32) * scale;
        let picture = |texture: &egui::TextureHandle, point| {
            painter.image(
                texture.id(),
                Rect::from_center_size(at(point), Vec2::splat(44.0 * scale)),
                FULL,
                Color32::WHITE,
            );
        };
        if !attempt.is_some_and(|attempt| attempt.has_key) {
            picture(&textures.key, first_puzzles::MAP_KEY);
        }
        picture(&textures.chest, first_puzzles::MAP_CHEST);
    }

    fn paint_pico(&self, painter: &Painter, center: Pos2, half: f32, hat: bool) {
        if let Some(textures) = &self.textures {
            painter.image(
                textures.pico.id(),
                Rect::from_center_size(center, Vec2::splat(half * 2.0)),
                FULL,
                Color32::WHITE,
            );
        } else {
            painter.circle_filled(center, half * 0.5, Color32::from_rgb(255, 165, 0));
        }
        if hat {
            let top = center - vec2(0.0, half * 1.28);
            painter.add(Shape::convex_polygon(
                vec![
                    top,
                    center + vec2(half * 0.42, -half * 0.55),
                    center + vec2(-half * 0.42, -half * 0.55),
                ],
                Color32::from_rgb(226, 62, 92),
                Stroke::new(1.5, Color32::from_rgb(130, 24, 48)),
            ));
            painter.circle_filled(top, half * 0.13, Color32::from_rgb(255, 209, 70));
        }
    }
}

fn outcome_text(outcome: Outcome) -> (&'static str, VoiceCue) {
    let (message, key) = match outcome {
        Outcome::Cleared => (
            "できた！ じぶんで かんがえて、クリアしたね！",
            "scratch.first.clear",
        ),
        Outcome::Rock => (
            "ゴツン！ いわに ぶつかったよ。どこで むきを かえようか？",
            "scratch.first.rock",
        ),
        Outcome::Water => (
            "ボチャン！ いしから おちちゃった。なんかい すすめば よかったかな？",
            "scratch.first.water",
        ),
        Outcome::Outside => (
            "あれれ、そとに でちゃった。どっちを むいていたかな？",
            "scratch.first.outside",
        ),
        Outcome::Short => (
            "まだ とどいていないよ。ピコは いま どこに いる？",
            "scratch.first.short",
        ),
        Outcome::Different => (
            "おてほんと ちがう えが あるよ。どこから ちがうかな？",
            "scratch.first.different",
        ),
        Outcome::NoKey => (
            "たからばこが あかない！ カギは もう とったかな？",
            "scratch.first.no_key",
        ),
    };
    (message, VoiceCue::Guide(key))
}

fn first_label(kind: &StmtKind, step: u8) -> String {
    match kind {
        StmtKind::MoveSteps(_) if step == 1 => "1マス すすむ".to_owned(),
        StmtKind::TurnLeft(_) => "ひだりを むく".to_owned(),
        StmtKind::TurnRight(_) => "みぎを むく".to_owned(),
        StmtKind::NextCostume => "ぼうしを かえる".to_owned(),
        StmtKind::SwitchBackdrop(place) if *place == Expr::text(first_puzzles::FOREST) => {
            "もりに いく".to_owned()
        }
        StmtKind::SwitchBackdrop(_) => "くさはらに いく".to_owned(),
        StmtKind::Repeat { .. } => "くりかえし すすむ".to_owned(),
        StmtKind::GoToXY { .. } => "x と y の ばしょへ いく".to_owned(),
        _ => block_label(kind, true),
    }
}

/// 行の中身。数を決めるブロックは、その場で数を変えられる
fn block_content(ui: &mut Ui, kind: &mut StmtKind, step: u8, editable: bool) {
    ui.spacing_mut().item_spacing.x = 4.0;
    let text = |text: &str| RichText::new(text.to_owned()).strong().color(INK);
    match kind {
        StmtKind::Repeat { times, .. } => {
            stepper(ui, times, 1.0, (1.0, 9.0), editable);
            ui.label(text("かい すすむ"));
        }
        StmtKind::GoToXY { x, y } => {
            ui.vertical(|ui| {
                for (name, value, limit) in [("x", x, 200.0), ("y", y, 100.0)] {
                    ui.horizontal(|ui| {
                        ui.label(text(name));
                        stepper(
                            ui,
                            value,
                            first_puzzles::MAP_GRID,
                            (-limit, limit),
                            editable,
                        );
                    });
                }
            });
        }
        _ => {
            ui.add(egui::Label::new(text(&first_label(kind, step))).wrap());
        }
    }
}

fn stepper(ui: &mut Ui, value: &mut Expr, by: f64, (low, high): (f64, f64), editable: bool) {
    let Expr::Literal(Value::Number(number)) = value else {
        return;
    };
    let button = |ui: &mut Ui, label: &str, enabled: bool| {
        ui.add_enabled(
            editable && enabled,
            egui::Button::new(RichText::new(label).strong()).min_size(vec2(38.0, 38.0)),
        )
        .clicked()
    };
    if button(ui, "−", *number > low) {
        *number -= by;
    }
    ui.add_sized(
        [42.0, 38.0],
        egui::Label::new(
            RichText::new(format!("{number:.0}"))
                .size(19.0)
                .strong()
                .color(INK),
        ),
    );
    if button(ui, "＋", *number < high) {
        *number += by;
    }
}

pub(super) fn map_line(step: i32) -> Stroke {
    if step == 0 {
        Stroke::new(2.5, Color32::from_rgb(32, 92, 112))
    } else {
        Stroke::new(1.0, Color32::from_rgb(120, 156, 160))
    }
}

fn paint_goal(painter: &Painter, center: Pos2, scale: f32) {
    painter.circle(
        center,
        22.0 * scale,
        Color32::from_rgb(255, 232, 140),
        Stroke::new(2.5, Color32::from_rgb(230, 150, 0)),
    );
    painter.text(
        center,
        Align2::CENTER_CENTER,
        "★",
        FontId::proportional(28.0 * scale),
        Color32::from_rgb(214, 120, 0),
    );
}

fn paint_rock(painter: &Painter, center: Pos2, size: f32) {
    painter.add(Shape::convex_polygon(
        [
            (-0.9, 0.75),
            (-1.0, 0.1),
            (-0.5, -0.7),
            (0.2, -0.9),
            (0.85, -0.3),
            (1.0, 0.75),
        ]
        .map(|(x, y)| center + vec2(x, y) * size)
        .to_vec(),
        Color32::from_rgb(128, 132, 138),
        Stroke::new(2.0, Color32::from_rgb(72, 76, 84)),
    ));
    painter.line_segment(
        [
            center + vec2(-0.45, -0.35) * size,
            center + vec2(0.15, -0.55) * size,
        ],
        Stroke::new(2.5, Color32::from_rgb(184, 188, 192)),
    );
}

/// ピコの向いているほうを、大きな矢じりで見せる
pub(super) fn paint_arrow(painter: &Painter, center: Pos2, half: f32, direction: f32) {
    let turn = direction.to_radians();
    let ahead = vec2(turn.sin(), -turn.cos());
    let side = vec2(-ahead.y, ahead.x);
    let base = center + ahead * (half + 1.0);
    painter.add(Shape::convex_polygon(
        vec![base + ahead * 12.0, base + side * 8.0, base - side * 8.0],
        Color32::from_rgb(255, 90, 40),
        Stroke::new(1.5, Color32::WHITE),
    ));
}

fn paint_speech(painter: &Painter, center: Pos2, size: f32) {
    let border = Color32::from_rgb(56, 148, 255);
    paint_bubble(painter, center, first_puzzles::HELLO, size, border);
}

pub(super) fn paint_bubble(painter: &Painter, center: Pos2, text: &str, size: f32, border: Color32) {
    let text = painter.layout_no_wrap(text.to_owned(), FontId::proportional(size), INK);
    let rect = Rect::from_center_size(center, text.size() + vec2(10.0, 4.0));
    painter.rect(
        rect,
        7.0,
        Color32::WHITE,
        Stroke::new(1.5, border),
        StrokeKind::Inside,
    );
    painter.galley(rect.center() - text.size() / 2.0, text, INK);
}
