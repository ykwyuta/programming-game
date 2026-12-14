use crate::AppState;
use crate::adventure::Stage;
use crate::audio::VoiceCue;
use crate::block_editor::{BlockEditorState, block_color, block_label};
use crate::theme::{MUTED, card_frame, highlight_target, pill_button, voice_button};
use eframe::egui::{self, Color32, RichText, Stroke, Ui};
use scratch_ast::{Expr, Stmt, StmtKind};
use serde::{Deserialize, Serialize};

const RUN_COLOR: Color32 = Color32::from_rgb(24, 115, 77);
const INTERVAL: f64 = 0.34;
const MAX_UNDO: usize = 20;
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
}

impl ScratchPlayback {
    pub(super) fn pose(&self, ctx: &egui::Context, end: Pose) -> Pose {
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
            let now = ctx.input(|input| input.time);
            if now >= self.scratch_playback.next_at {
                self.scratch_playback.next_at = now + INTERVAL;
                self.scratch_playback.motion = self
                    .vm
                    .sprites
                    .first()
                    .map(|pico| ((pico.x, pico.y, pico.direction), now));
                self.vm.step_frame_with_budget(INTERVAL, 1);
            }
        } else {
            self.vm.step_frame(1.0 / 30.0);
        }
        self.is_playing = self.vm.is_running();
        if !stage.beginner_scratch() || !self.is_playing {
            self.check_scratch_clear(ctx, stage);
        }
        ctx.request_repaint();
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
                egui::Button::new("ひとつ もどす").min_size(egui::vec2(44.0, 44.0)),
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
                            egui::vec2(width, 0.0),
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
        let choices = match step {
            1 => vec![
                (
                    "みぎに まわす",
                    StmtKind::TurnRight(Expr::num(90.0)),
                    "scratch.first.turn",
                    "みぎに まわす、を おそう。",
                ),
                (
                    "60ぽ すすむ",
                    StmtKind::MoveSteps(Expr::num(60.0)),
                    "scratch.first.move",
                    "つぎは、60ぽ すすむ、を おそう。",
                ),
            ],
            2 => vec![
                (
                    "もりに かえる",
                    StmtKind::SwitchBackdrop(Expr::text("もり")),
                    "scratch.first.forest",
                    "もりに かえる、を おそう。",
                ),
                (
                    "きがえる",
                    StmtKind::NextCostume,
                    "scratch.first.costume",
                    "つぎは、きがえる、を おそう。",
                ),
            ],
            3 => vec![(
                "4かい くりかえす",
                StmtKind::Repeat {
                    times: Expr::num(4.0),
                    body: vec![Stmt::new("move", StmtKind::MoveSteps(Expr::num(15.0)))],
                },
                "scratch.first.repeat",
                "4かい くりかえす、を おそう。",
            )],
            _ => vec![(
                "ゴールへ いどう",
                StmtKind::GoToXY {
                    x: Expr::num(100.0),
                    y: Expr::num(50.0),
                },
                "scratch.first.goal",
                "ゴールへ いどう、を おそう。",
            )],
        };
        let next_choice = choices.iter().position(|(_, kind, _, _)| {
            !self.blocks.iter().any(|stmt| {
                std::mem::discriminant(&stmt.kind) == std::mem::discriminant(kind)
                    || (matches!(kind, StmtKind::TurnRight(_))
                        && matches!(stmt.kind, StmtKind::TurnLeft(_)))
            })
        });
        let (message, cue) = if self.mission_cleared {
            (
                "できた！ ピコの ぼうけんが すすんだよ。",
                VoiceCue::Guide("scratch.first.clear"),
            )
        } else if self.is_playing {
            (
                "ひかった ブロックと ピコを みてね。",
                VoiceCue::Guide("scratch.first.watch"),
            )
        } else if self.vm.executed_steps > 0 {
            (
                "ピコの うごきは どうだった？ ブロックを かえて ためそう。",
                VoiceCue::Guide("scratch.first.retry"),
            )
        } else if let Some(index) = next_choice {
            (choices[index].3, VoiceCue::Guide(choices[index].2))
        } else {
            (
                "スタートを おして、ピコを みてね。",
                VoiceCue::Guide("scratch.first.run"),
            )
        };
        self.voice.guide(cue);
        ui.heading(self.lesson_title(stage));
        ui.horizontal(|ui| {
            voice_button(ui, &mut self.voice, cue, "▶ きく");
            ui.add(egui::Label::new(RichText::new(message).strong()).wrap());
        });
        let scene = |ui: &mut Ui, app: &mut AppState| {
            let ctx = ui.ctx().clone();
            app.render_scratch_scene(ui, &ctx, stage);
            if !app.is_playing {
                let run = ui
                    .add_enabled_ui(!app.blocks.is_empty(), |ui| {
                        pill_button(ui, "▶ スタート", RUN_COLOR)
                    })
                    .inner;
                if next_choice.is_none() && !app.mission_cleared {
                    highlight_target(ui, &run);
                }
                if run.clicked() {
                    app.rebuild_and_start_vm(stage);
                }
            } else {
                ui.add_enabled(
                    false,
                    egui::Button::new("▶ うごいているよ").min_size(egui::vec2(44.0, 44.0)),
                );
            }
        };
        let commands = |ui: &mut Ui, app: &mut AppState| {
            ui.add_enabled_ui(!app.is_playing, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (index, (label, kind, _, _)) in choices.iter().enumerate() {
                        let response = pill_button(ui, label, block_color(kind));
                        if next_choice == Some(index) && !app.mission_cleared && !app.is_playing {
                            highlight_target(ui, &response);
                        }
                        if response.clicked() {
                            app.blocks.push(app.editor.make_stmt(kind.clone()));
                        }
                    }
                });
            });
            card_frame().inner_margin(egui::Margin::same(9)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.strong("ピコに おしえる じゅんばん");
                    app.scratch_undo_button(ui);
                });
                if app.blocks.is_empty() {
                    ui.colored_label(MUTED, "ブロックを おすと、ここに ならぶよ。");
                }
                ui.horizontal_wrapped(|ui| {
                    for (index, stmt) in app.blocks.iter().enumerate() {
                        let active = app.vm.active_block_id.as_deref() == Some(&stmt.id)
                            || matches!(&stmt.kind, StmtKind::Repeat { body, .. } if body.iter().any(|child| app.vm.active_block_id.as_deref() == Some(&child.id)));
                        let block = egui::Frame::new().fill(block_color(&stmt.kind)).corner_radius(6.0)
                            .inner_margin(egui::Margin::symmetric(8, 5));
                        let block = if active { block.stroke(Stroke::new(3.0, Color32::YELLOW)) } else { block };
                        block.show(ui, |ui| {
                            ui.label(RichText::new(format!("{}  {}", index + 1, block_label(&stmt.kind, app.hiragana_mode))).strong().color(crate::theme::INK));
                        });
                    }
                });
            });
        };
        if ui.available_width() >= 630.0 {
            ui.columns(2, |cols| {
                scene(&mut cols[0], self);
                commands(&mut cols[1], self);
            });
        } else {
            scene(ui, self);
            commands(ui, self);
        }
        if self.mission_cleared {
            if let Some(next) = stage.next()
                && pill_button(ui, "つぎの ぼうけんへ ▶", RUN_COLOR).clicked()
            {
                self.open_stage(next);
            }
        } else if !self.is_playing {
            ui.collapsing("ほかの ブロックと くみかえ", |ui| {
                self.editor
                    .show_palette(ui, &mut self.blocks, self.hiragana_mode, 1, false);
                self.editor
                    .show_workspace(ui, &mut self.blocks, None, self.hiragana_mode);
            });
        }
    }
}
