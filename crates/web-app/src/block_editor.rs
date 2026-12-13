use eframe::egui;
use scratch_ast::{Expr, Stmt, StmtKind, Value};

/// Scratch 3.0準拠のカテゴリカラー
pub fn block_color(kind: &StmtKind) -> egui::Color32 {
    match kind {
        StmtKind::MoveSteps(_)
        | StmtKind::TurnRight(_)
        | StmtKind::TurnLeft(_)
        | StmtKind::PointInDirection(_)
        | StmtKind::GoToXY { .. }
        | StmtKind::ChangeXBy(_)
        | StmtKind::ChangeYBy(_)
        | StmtKind::SetX(_)
        | StmtKind::SetY(_) => egui::Color32::from_rgb(76, 151, 255), // 動き (青)

        StmtKind::Say { .. }
        | StmtKind::NextCostume
        | StmtKind::SwitchCostume(_)
        | StmtKind::SwitchBackdrop(_)
        | StmtKind::ChangeSizeBy(_)
        | StmtKind::SetSizeTo(_)
        | StmtKind::ChangeEffectBy { .. }
        | StmtKind::ClearGraphicEffects
        | StmtKind::GoToLayer { .. }
        | StmtKind::Show
        | StmtKind::Hide => egui::Color32::from_rgb(153, 102, 255), // 見た目 (紫)

        StmtKind::Wait(_)
        | StmtKind::Repeat { .. }
        | StmtKind::Forever { .. }
        | StmtKind::If { .. }
        | StmtKind::IfElse { .. }
        | StmtKind::RepeatUntil { .. }
        | StmtKind::CreateCloneOfSelf
        | StmtKind::DeleteThisClone => egui::Color32::from_rgb(255, 171, 25), // 制御 (オレンジ)

        StmtKind::PenDown
        | StmtKind::PenUp
        | StmtKind::PenEraseAll
        | StmtKind::SetPenColor { .. } => egui::Color32::from_rgb(15, 189, 140), // ペン (緑)

        _ => egui::Color32::from_rgb(255, 191, 0), // イベント/その他 (黄)
    }
}

pub fn block_label(kind: &StmtKind, hiragana: bool) -> String {
    match kind {
        StmtKind::MoveSteps(Expr::Literal(Value::Number(n))) => {
            if hiragana {
                format!("{n:.0} ぽ うごかす")
            } else {
                format!("{n:.0} 歩 動かす")
            }
        }
        StmtKind::TurnRight(Expr::Literal(Value::Number(n))) => {
            if hiragana {
                format!("みぎに {n:.0} ど まわす")
            } else {
                format!("右に {n:.0} 度 回す")
            }
        }
        StmtKind::TurnLeft(Expr::Literal(Value::Number(n))) => {
            if hiragana {
                format!("ひだりに {n:.0} ど まわす")
            } else {
                format!("左に {n:.0} 度 回す")
            }
        }
        StmtKind::GoToXY {
            x: Expr::Literal(Value::Number(x)),
            y: Expr::Literal(Value::Number(y)),
        } => format!("x:{x:.0}, y:{y:.0} へいく"),
        StmtKind::NextCostume => "つぎの コスチューム".to_string(),
        StmtKind::SwitchBackdrop(Expr::Literal(Value::String(s))) => {
            format!("はいけいを「{s}」にする")
        }
        StmtKind::Say {
            message: Expr::Literal(Value::String(s)),
        } => format!("「{s}」という"),
        StmtKind::Repeat {
            times: Expr::Literal(Value::Number(n)),
            ..
        } => format!("{n:.0} かい くりかえす (10ぽうごかす)"),
        StmtKind::PenDown => "ペンをおろす".to_string(),
        StmtKind::PenUp => "ペンをあげる".to_string(),
        StmtKind::CreateCloneOfSelf => "じぶんの クローンをつくる".to_string(),
        _ => format!("{kind:?}"),
    }
}

#[derive(Clone)]
pub enum DragPayload {
    FromPalette(StmtKind),
    FromWorkspace(usize),
}

pub struct BlockEditorState {
    pub dragging: Option<DragPayload>,
    pub next_block_id: usize,
}

impl Default for BlockEditorState {
    fn default() -> Self {
        Self {
            dragging: None,
            next_block_id: 1,
        }
    }
}

impl BlockEditorState {
    pub fn make_stmt(&mut self, kind: StmtKind) -> Stmt {
        let id = format!("blk_{}", self.next_block_id);
        self.next_block_id += 1;
        Stmt::new(id, kind)
    }

    pub fn palette_templates(&mut self) -> Vec<(&'static str, StmtKind)> {
        vec![
            ("10 ぽ うごかす", StmtKind::MoveSteps(Expr::num(10.0))),
            ("みぎに 90 ど まわす", StmtKind::TurnRight(Expr::num(90.0))),
            ("ひだりに 90 ど まわす", StmtKind::TurnLeft(Expr::num(90.0))),
            (
                "x:100, y:50 へいく",
                StmtKind::GoToXY {
                    x: Expr::num(100.0),
                    y: Expr::num(50.0),
                },
            ),
            ("つぎの コスチューム", StmtKind::NextCostume),
            (
                "はいけいを「もり」にする",
                StmtKind::SwitchBackdrop(Expr::text("もり")),
            ),
            (
                "「こんにちは！」という",
                StmtKind::Say {
                    message: Expr::text("こんにちは！"),
                },
            ),
            (
                "4 かい くりかえす",
                StmtKind::Repeat {
                    times: Expr::num(4.0),
                    body: vec![Stmt::new("inner_move", StmtKind::MoveSteps(Expr::num(10.0)))],
                },
            ),
            ("ペンをおろす", StmtKind::PenDown),
            ("じぶんの クローンをつくる", StmtKind::CreateCloneOfSelf),
        ]
    }

    /// 左パネル：パレット描画（クリックでもドラッグでも追加可能）
    pub fn show_palette(
        &mut self,
        ui: &mut egui::Ui,
        blocks: &mut Vec<Stmt>,
        hiragana: bool,
    ) {
        ui.heading(if hiragana { "ブロック" } else { "ブロックパレット" });
        ui.label("ドラッグ または クリックで つなげよう！");
        ui.separator();

        let templates = self.palette_templates();
        for (_label, kind) in templates {
            let color = block_color(&kind);
            let text = block_label(&kind, hiragana);
            let btn = egui::Button::new(
                egui::RichText::new(text)
                    .color(egui::Color32::WHITE)
                    .strong(),
            )
            .fill(color)
            .corner_radius(6.0)
            .min_size(egui::vec2(ui.available_width(), 32.0));

            let resp = ui.add(btn);
            let drag_resp = resp.interact(egui::Sense::click_and_drag());
            if drag_resp.drag_started() {
                self.dragging = Some(DragPayload::FromPalette(kind.clone()));
            } else if drag_resp.clicked() {
                let stmt = self.make_stmt(kind);
                blocks.push(stmt);
            }
            ui.add_space(4.0);
        }
    }

    /// 中央パネル：ワークスペース描画（ドロップ挿入・ドラッグ並び替え・インライン数値編集・ゴミ箱削除）
    pub fn show_workspace(
        &mut self,
        ui: &mut egui::Ui,
        blocks: &mut Vec<Stmt>,
        active_block_id: Option<&str>,
        hiragana: bool,
    ) {
        ui.horizontal(|ui| {
            ui.heading(if hiragana {
                "プログラム"
            } else {
                "プログラム組み立て"
            });
            if ui.button("ぜんぶけす").clicked() {
                blocks.clear();
            }
        });
        ui.separator();

        // ハットブロック
        egui::Frame::new()
            .fill(egui::Color32::from_rgb(255, 191, 0))
            .corner_radius(egui::CornerRadius {
                nw: 14,
                ne: 14,
                sw: 4,
                se: 4,
            })
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("🚩 みどりのはた が おされたとき")
                        .color(egui::Color32::WHITE)
                        .strong(),
                );
            });
        ui.add_space(4.0);

        let pointer_pos = ui.ctx().pointer_interact_pos();
        let pointer_released = ui.ctx().input(|i| i.pointer.any_released());
        let workspace_rect = ui.available_rect_before_wrap();

        let mut drop_index: Option<usize> = None;
        let mut remove_idx: Option<usize> = None;
        let mut slot_rects: Vec<egui::Rect> = Vec::with_capacity(blocks.len());

        for (idx, stmt) in blocks.iter_mut().enumerate() {
            let is_active = active_block_id == Some(stmt.id.as_str());
            let color = block_color(&stmt.kind);
            let border_col = if is_active {
                egui::Color32::from_rgb(255, 225, 40)
            } else {
                color.linear_multiply(0.75)
            };
            let stroke = if is_active {
                egui::Stroke::new(3.5, border_col)
            } else {
                egui::Stroke::new(1.5, border_col)
            };

            let frame_resp = egui::Frame::new()
                .fill(color)
                .stroke(stroke)
                .corner_radius(8.0)
                .inner_margin(egui::Margin::symmetric(12, 8))
                .shadow(egui::Shadow {
                    offset: [0, 2],
                    blur: 4,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(30),
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // ドラッグハンドル
                        let handle = ui.add(
                            egui::Label::new(
                                egui::RichText::new("☰")
                                    .color(egui::Color32::WHITE)
                                    .strong(),
                            )
                            .sense(egui::Sense::drag()),
                        );
                        if handle.drag_started() {
                            self.dragging = Some(DragPayload::FromWorkspace(idx));
                        }

                        // ブロック内容とインライン数値編集
                        render_inline_stmt(ui, &mut stmt.kind, hiragana);

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                remove_idx = Some(idx);
                            }
                        });
                    });
                });

            // Scratch風パズル突起（下部の接続ノッチ）を描画
            let r = frame_resp.response.rect;
            let notch = egui::Rect::from_min_size(
                egui::pos2(r.left() + 22.0, r.bottom() - 1.0),
                egui::vec2(26.0, 5.0),
            );
            ui.painter().rect_filled(notch, 2.0, color);

            slot_rects.push(r);
            ui.add_space(4.0);
        }

        // ゴミ箱エリア（ドラッグ中のみ強調）
        ui.add_space(12.0);
        let trash_color = if self.dragging.is_some() {
            egui::Color32::from_rgb(230, 80, 80)
        } else {
            egui::Color32::from_rgb(220, 220, 225)
        };
        let trash_resp = egui::Frame::new()
            .fill(trash_color)
            .corner_radius(8.0)
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("🗑 ここへドロップして けす")
                        .color(if self.dragging.is_some() {
                            egui::Color32::WHITE
                        } else {
                            egui::Color32::DARK_GRAY
                        })
                        .strong(),
                );
            })
            .response;

        // ドラッグ中のゴースト表示とドロップ位置計算
        if let Some(ref payload) = self.dragging {
            if let Some(pos) = pointer_pos {
                // ドロップ位置のハイライトライン
                if workspace_rect.contains(pos) && !trash_resp.rect.contains(pos) {
                    let mut target = blocks.len();
                    for (i, r) in slot_rects.iter().enumerate() {
                        if pos.y < r.center().y {
                            target = i;
                            break;
                        }
                    }
                    drop_index = Some(target);
                    let line_y = if let Some(r) = slot_rects.get(target) {
                        r.top() - 2.0
                    } else if let Some(last) = slot_rects.last() {
                        last.bottom() + 2.0
                    } else {
                        workspace_rect.top() + 4.0
                    };
                    ui.painter().line_segment(
                        [
                            egui::pos2(workspace_rect.left() + 8.0, line_y),
                            egui::pos2(workspace_rect.right() - 8.0, line_y),
                        ],
                        egui::Stroke::new(3.0, egui::Color32::from_rgb(255, 120, 0)),
                    );
                }

                // カーソル追従ゴーストブロック
                let ghost_text = match payload {
                    DragPayload::FromPalette(k) => block_label(k, hiragana),
                    DragPayload::FromWorkspace(i) => blocks
                        .get(*i)
                        .map(|s| block_label(&s.kind, hiragana))
                        .unwrap_or_default(),
                };
                let ghost_color = match payload {
                    DragPayload::FromPalette(k) => block_color(k),
                    DragPayload::FromWorkspace(i) => blocks
                        .get(*i)
                        .map(|s| block_color(&s.kind))
                        .unwrap_or(egui::Color32::GRAY),
                };
                let layer_painter = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::new("block_drag_ghost"),
                ));
                let ghost_rect = egui::Rect::from_center_size(pos, egui::vec2(200.0, 30.0));
                layer_painter.rect_filled(ghost_rect, 6.0, ghost_color.linear_multiply(0.9));
                layer_painter.text(
                    ghost_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    ghost_text,
                    egui::FontId::proportional(14.0),
                    egui::Color32::WHITE,
                );
            }
        }

        // ドロップ確定処理
        if pointer_released {
            if let Some(payload) = self.dragging.take() {
                if let Some(pos) = pointer_pos {
                    if trash_resp.rect.contains(pos) {
                        if let DragPayload::FromWorkspace(i) = payload {
                            if i < blocks.len() {
                                blocks.remove(i);
                            }
                        }
                    } else if let Some(target_idx) = drop_index {
                        match payload {
                            DragPayload::FromPalette(kind) => {
                                let stmt = self.make_stmt(kind);
                                let idx = target_idx.min(blocks.len());
                                blocks.insert(idx, stmt);
                            }
                            DragPayload::FromWorkspace(from_idx) => {
                                if from_idx < blocks.len() {
                                    let item = blocks.remove(from_idx);
                                    let to_idx = if target_idx > from_idx {
                                        (target_idx - 1).min(blocks.len())
                                    } else {
                                        target_idx.min(blocks.len())
                                    };
                                    blocks.insert(to_idx, item);
                                }
                            }
                        }
                    }
                }
            }
        }

        if let Some(idx) = remove_idx {
            if idx < blocks.len() {
                blocks.remove(idx);
            }
        }
    }
}

fn render_inline_stmt(ui: &mut egui::Ui, kind: &mut StmtKind, hiragana: bool) {
    let white = egui::Color32::WHITE;
    match kind {
        StmtKind::MoveSteps(Expr::Literal(Value::Number(n))) => {
            ui.add(egui::DragValue::new(n).speed(1.0).range(-200.0..=200.0));
            ui.label(
                egui::RichText::new(if hiragana { "ぽ うごかす" } else { "歩 動かす" })
                    .color(white)
                    .strong(),
            );
        }
        StmtKind::TurnRight(Expr::Literal(Value::Number(n))) => {
            ui.label(
                egui::RichText::new(if hiragana { "みぎに" } else { "右に" })
                    .color(white)
                    .strong(),
            );
            ui.add(egui::DragValue::new(n).speed(5.0).range(-360.0..=360.0));
            ui.label(
                egui::RichText::new(if hiragana { "ど まわす" } else { "度 回す" })
                    .color(white)
                    .strong(),
            );
        }
        StmtKind::TurnLeft(Expr::Literal(Value::Number(n))) => {
            ui.label(
                egui::RichText::new(if hiragana { "ひだりに" } else { "左に" })
                    .color(white)
                    .strong(),
            );
            ui.add(egui::DragValue::new(n).speed(5.0).range(-360.0..=360.0));
            ui.label(
                egui::RichText::new(if hiragana { "ど まわす" } else { "度 回す" })
                    .color(white)
                    .strong(),
            );
        }
        StmtKind::GoToXY {
            x: Expr::Literal(Value::Number(x)),
            y: Expr::Literal(Value::Number(y)),
        } => {
            ui.label(egui::RichText::new("x:").color(white).strong());
            ui.add(egui::DragValue::new(x).speed(5.0).range(-240.0..=240.0));
            ui.label(egui::RichText::new("y:").color(white).strong());
            ui.add(egui::DragValue::new(y).speed(5.0).range(-180.0..=180.0));
            ui.label(egui::RichText::new("へいく").color(white).strong());
        }
        StmtKind::Repeat {
            times: Expr::Literal(Value::Number(n)),
            ..
        } => {
            ui.add(egui::DragValue::new(n).speed(1.0).range(1.0..=50.0));
            ui.label(
                egui::RichText::new("かい くりかえす (10ぽうごかす)")
                    .color(white)
                    .strong(),
            );
        }
        other => {
            ui.label(
                egui::RichText::new(block_label(other, hiragana))
                    .color(white)
                    .strong(),
            );
        }
    }
}
