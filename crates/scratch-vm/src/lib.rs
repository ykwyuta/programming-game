use rand::Rng;
use scratch_ast::{BlockId, Expr, HatBlock, ProjectDef, Script, SpriteDef, Stmt, StmtKind, Value};
use std::collections::HashMap;

/// ペンで描かれた線分
#[derive(Debug, Clone, PartialEq)]
pub struct PenStroke {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub color: [u8; 3],
}

/// 実行中のスプライト（またはクローン）の状態
#[derive(Debug, Clone)]
pub struct SpriteState {
    pub id: usize,
    pub name: String,
    pub is_clone: bool,
    pub x: f64,
    pub y: f64,
    pub direction: f64,
    pub size: f64,
    pub visible: bool,
    pub costumes: Vec<String>,
    pub current_costume: usize,
    pub speech: Option<String>,
    pub color_effect: f64,
    pub layer_order: i32,
    pub pen_down: bool,
    pub pen_color: [u8; 3],
    pub local_vars: HashMap<String, Value>,
    pub scripts: Vec<Script>,
}

impl SpriteState {
    fn from_def(id: usize, def: &SpriteDef, layer_order: i32) -> Self {
        Self {
            id,
            name: def.name.clone(),
            is_clone: false,
            x: def.x,
            y: def.y,
            direction: def.direction,
            size: def.size,
            visible: def.visible,
            costumes: def.costumes.clone(),
            current_costume: def.current_costume,
            speech: None,
            color_effect: 0.0,
            layer_order,
            pen_down: false,
            pen_color: [30, 120, 220],
            local_vars: def.local_vars.clone(),
            scripts: def.scripts.clone(),
        }
    }
}

/// コルーチン実行フレーム
#[derive(Debug, Clone)]
enum Frame {
    BlockList {
        stmts: Vec<Stmt>,
        index: usize,
    },
    Repeat {
        remaining: usize,
        body: Vec<Stmt>,
    },
    Forever {
        body: Vec<Stmt>,
    },
    RepeatUntil {
        condition: Expr,
        body: Vec<Stmt>,
    },
}

/// 軽量スレッド（1つの起動されたスクリプト）
#[derive(Debug, Clone)]
struct Thread {
    sprite_id: usize,
    frames: Vec<Frame>,
    wait_remaining: f64,
    waiting_for_broadcast: Option<String>,
    waiting_for_answer: bool,
    broadcast_tag: Option<String>,
}

/// Pure Rust製 Scratch 3.0互換 コルーチンVM
#[derive(Debug, Clone)]
pub struct ScratchVm {
    pub backdrop: String,
    pub sprites: Vec<SpriteState>,
    pub global_vars: HashMap<String, Value>,
    pub lists: HashMap<String, Vec<Value>>,
    pub pen_strokes: Vec<PenStroke>,
    pub timer: f64,
    pub answer: String,
    pub pending_question: Option<String>,
    pub active_block_id: Option<BlockId>,
    pub executed_steps: u64,
    pub clone_count: usize,
    next_sprite_id: usize,
    threads: Vec<Thread>,
}

impl ScratchVm {
    pub fn from_project(project: &ProjectDef) -> Self {
        let mut sprites = Vec::new();
        for (i, s) in project.sprites.iter().enumerate() {
            sprites.push(SpriteState::from_def(i, s, i as i32));
        }
        Self {
            backdrop: project.backdrop.clone(),
            next_sprite_id: sprites.len(),
            sprites,
            global_vars: project.global_vars.clone(),
            lists: project.lists.clone(),
            pen_strokes: Vec::new(),
            timer: 0.0,
            answer: String::new(),
            pending_question: None,
            active_block_id: None,
            executed_steps: 0,
            clone_count: 0,
            threads: Vec::new(),
        }
    }

    pub fn is_running(&self) -> bool {
        !self.threads.is_empty()
    }

    /// 緑の旗が押されたとき
    pub fn start_green_flag(&mut self) {
        self.threads.clear();
        self.active_block_id = None;
        let to_spawn: Vec<(usize, Vec<Stmt>)> = self
            .sprites
            .iter()
            .flat_map(|sp| {
                sp.scripts
                    .iter()
                    .filter(|sc| matches!(sc.hat, HatBlock::WhenFlagClicked))
                    .map(move |sc| (sp.id, sc.body.clone()))
            })
            .collect();

        for (sprite_id, body) in to_spawn {
            self.threads.push(Thread {
                sprite_id,
                frames: vec![Frame::BlockList {
                    stmts: body,
                    index: 0,
                }],
                wait_remaining: 0.0,
                waiting_for_broadcast: None,
                waiting_for_answer: false,
                broadcast_tag: None,
            });
        }
    }

    /// メッセージ送信
    pub fn broadcast(&mut self, message: &str) {
        let to_spawn: Vec<(usize, Vec<Stmt>)> = self
            .sprites
            .iter()
            .flat_map(|sp| {
                sp.scripts
                    .iter()
                    .filter(|sc| matches!(&sc.hat, HatBlock::WhenBroadcastReceived { message: m } if m == message))
                    .map(move |sc| (sp.id, sc.body.clone()))
            })
            .collect();

        for (sprite_id, body) in to_spawn {
            self.threads.push(Thread {
                sprite_id,
                frames: vec![Frame::BlockList {
                    stmts: body,
                    index: 0,
                }],
                wait_remaining: 0.0,
                waiting_for_broadcast: None,
                waiting_for_answer: false,
                broadcast_tag: Some(message.to_string()),
            });
        }
    }

    /// 質問への回答を送信
    pub fn submit_answer(&mut self, ans: impl Into<String>) {
        self.answer = ans.into();
        self.pending_question = None;
        for th in &mut self.threads {
            th.waiting_for_answer = false;
        }
    }

    /// 1フレーム分（dt秒）進める
    pub fn step_frame(&mut self, dt: f64) {
        self.step_frame_with_budget(dt, 64);
    }

    /// 命令をひとつずつ見せる画面でも、待ち時間とスレッドを通常どおり進める。
    pub fn step_frame_with_budget(&mut self, dt: f64, instructions_per_thread: usize) {
        self.timer += dt;
        let mut i = 0;
        while i < self.threads.len() {
            if self.threads[i].wait_remaining > 0.0 {
                self.threads[i].wait_remaining = (self.threads[i].wait_remaining - dt).max(0.0);
                i += 1;
                continue;
            }
            if self.threads[i].waiting_for_answer {
                i += 1;
                continue;
            }
            if let Some(ref msg) = self.threads[i].waiting_for_broadcast {
                let still_running = self
                    .threads
                    .iter()
                    .any(|t| t.broadcast_tag.as_deref() == Some(msg.as_str()));
                if still_running {
                    i += 1;
                    continue;
                } else {
                    self.threads[i].waiting_for_broadcast = None;
                }
            }

            // 無限ループでもブラウザが固まらないよう、実行する命令数に上限を設ける。
            let mut budget = instructions_per_thread;
            let mut finished = false;
            while budget > 0 {
                budget -= 1;
                match self.step_thread(i) {
                    StepResult::Continue => {}
                    StepResult::Yield => break,
                    StepResult::Finished => {
                        finished = true;
                        break;
                    }
                }
            }
            if finished {
                self.threads.remove(i);
            } else {
                i += 1;
            }
        }
        if self.threads.is_empty() {
            self.active_block_id = None;
        }
    }

    /// デバッグ用：1命令だけ進める
    pub fn step_single_instruction(&mut self) -> Option<BlockId> {
        if self.threads.is_empty() {
            self.active_block_id = None;
            return None;
        }
        if matches!(self.step_thread(0), StepResult::Finished) {
            self.threads.remove(0);
        }
        self.active_block_id.clone()
    }

    fn sprite_index(&self, sprite_id: usize) -> Option<usize> {
        self.sprites.iter().position(|s| s.id == sprite_id)
    }

    fn eval_expr(&self, sprite_id: usize, expr: &Expr) -> Value {
        let sp = self.sprite_index(sprite_id).map(|idx| &self.sprites[idx]);
        match expr {
            Expr::Literal(v) => v.clone(),
            Expr::Variable(name) => {
                if let Some(s) = sp {
                    if let Some(v) = s.local_vars.get(name) {
                        return v.clone();
                    }
                }
                self.global_vars
                    .get(name)
                    .cloned()
                    .unwrap_or(Value::Number(0.0))
            }
            Expr::ListItem { list, index } => {
                let idx = self.eval_expr(sprite_id, index).to_number() as isize;
                if idx >= 1 {
                    if let Some(items) = self.lists.get(list) {
                        if let Some(v) = items.get((idx - 1) as usize) {
                            return v.clone();
                        }
                    }
                }
                Value::String(String::new())
            }
            Expr::ListLength(list) => {
                let len = self.lists.get(list).map(|v| v.len()).unwrap_or(0);
                Value::Number(len as f64)
            }
            Expr::Add(a, b) => Value::Number(
                self.eval_expr(sprite_id, a).to_number() + self.eval_expr(sprite_id, b).to_number(),
            ),
            Expr::Sub(a, b) => Value::Number(
                self.eval_expr(sprite_id, a).to_number() - self.eval_expr(sprite_id, b).to_number(),
            ),
            Expr::Mul(a, b) => Value::Number(
                self.eval_expr(sprite_id, a).to_number() * self.eval_expr(sprite_id, b).to_number(),
            ),
            Expr::Div(a, b) => {
                let rhs = self.eval_expr(sprite_id, b).to_number();
                let lhs = self.eval_expr(sprite_id, a).to_number();
                Value::Number(if rhs == 0.0 { 0.0 } else { lhs / rhs })
            }
            Expr::Random { min, max } => {
                let lo = self.eval_expr(sprite_id, min).to_number();
                let hi = self.eval_expr(sprite_id, max).to_number();
                let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
                let mut rng = rand::rng();
                if lo.fract() == 0.0 && hi.fract() == 0.0 {
                    Value::Number(rng.random_range(lo as i64..=hi as i64) as f64)
                } else {
                    Value::Number(rng.random_range(lo..=hi))
                }
            }
            Expr::Eq(a, b) => Value::Bool(
                self.eval_expr(sprite_id, a)
                    .scratch_equals(&self.eval_expr(sprite_id, b)),
            ),
            Expr::Lt(a, b) => Value::Bool(
                self.eval_expr(sprite_id, a).to_number() < self.eval_expr(sprite_id, b).to_number(),
            ),
            Expr::Gt(a, b) => Value::Bool(
                self.eval_expr(sprite_id, a).to_number() > self.eval_expr(sprite_id, b).to_number(),
            ),
            Expr::And(a, b) => Value::Bool(
                self.eval_expr(sprite_id, a).to_bool() && self.eval_expr(sprite_id, b).to_bool(),
            ),
            Expr::Or(a, b) => Value::Bool(
                self.eval_expr(sprite_id, a).to_bool() || self.eval_expr(sprite_id, b).to_bool(),
            ),
            Expr::Not(a) => Value::Bool(!self.eval_expr(sprite_id, a).to_bool()),
            Expr::XPosition => Value::Number(sp.map(|s| s.x).unwrap_or(0.0)),
            Expr::YPosition => Value::Number(sp.map(|s| s.y).unwrap_or(0.0)),
            Expr::Direction => Value::Number(sp.map(|s| s.direction).unwrap_or(90.0)),
            Expr::CostumeNumber => {
                Value::Number(sp.map(|s| (s.current_costume + 1) as f64).unwrap_or(1.0))
            }
            Expr::Timer => Value::Number(self.timer),
            Expr::Answer => Value::String(self.answer.clone()),
        }
    }

    fn move_sprite_to(&mut self, sprite_idx: usize, new_x: f64, new_y: f64) {
        let old_x = self.sprites[sprite_idx].x;
        let old_y = self.sprites[sprite_idx].y;
        let pen_down = self.sprites[sprite_idx].pen_down;
        let pen_color = self.sprites[sprite_idx].pen_color;
        self.sprites[sprite_idx].x = new_x;
        self.sprites[sprite_idx].y = new_y;
        if pen_down {
            self.pen_strokes.push(PenStroke {
                x1: old_x,
                y1: old_y,
                x2: new_x,
                y2: new_y,
                color: pen_color,
            });
        }
    }

    fn step_thread(&mut self, thread_idx: usize) -> StepResult {
        let sprite_id = self.threads[thread_idx].sprite_id;
        let Some(sp_idx) = self.sprite_index(sprite_id) else {
            return StepResult::Finished;
        };

        let Some(frame) = self.threads[thread_idx].frames.pop() else {
            return StepResult::Finished;
        };

        match frame {
            Frame::BlockList { stmts, index } => {
                if index >= stmts.len() {
                    return StepResult::Continue;
                }
                let stmt = stmts[index].clone();
                if index + 1 < stmts.len() {
                    self.threads[thread_idx].frames.push(Frame::BlockList {
                        stmts,
                        index: index + 1,
                    });
                }
                self.active_block_id = Some(stmt.id.clone());
                self.executed_steps += 1;
                self.exec_stmt(thread_idx, sprite_id, sp_idx, stmt.kind)
            }
            Frame::Repeat { remaining, body } => {
                if remaining == 0 {
                    return StepResult::Continue;
                }
                self.threads[thread_idx].frames.push(Frame::Repeat {
                    remaining: remaining - 1,
                    body: body.clone(),
                });
                self.threads[thread_idx].frames.push(Frame::BlockList {
                    stmts: body,
                    index: 0,
                });
                StepResult::Yield
            }
            Frame::Forever { body } => {
                self.threads[thread_idx]
                    .frames
                    .push(Frame::Forever { body: body.clone() });
                self.threads[thread_idx].frames.push(Frame::BlockList {
                    stmts: body,
                    index: 0,
                });
                StepResult::Yield
            }
            Frame::RepeatUntil { condition, body } => {
                if self.eval_expr(sprite_id, &condition).to_bool() {
                    return StepResult::Continue;
                }
                self.threads[thread_idx].frames.push(Frame::RepeatUntil {
                    condition,
                    body: body.clone(),
                });
                self.threads[thread_idx].frames.push(Frame::BlockList {
                    stmts: body,
                    index: 0,
                });
                StepResult::Yield
            }
        }
    }

    fn exec_stmt(
        &mut self,
        thread_idx: usize,
        sprite_id: usize,
        sp_idx: usize,
        kind: StmtKind,
    ) -> StepResult {
        match kind {
            StmtKind::MoveSteps(steps) => {
                let d = self.eval_expr(sprite_id, &steps).to_number();
                // Scratch: 0度=上(+Y), 90度=右(+X)
                let rad = (90.0 - self.sprites[sp_idx].direction).to_radians();
                let nx = self.sprites[sp_idx].x + d * rad.cos();
                let ny = self.sprites[sp_idx].y + d * rad.sin();
                self.move_sprite_to(sp_idx, nx, ny);
                StepResult::Continue
            }
            StmtKind::TurnRight(deg) => {
                let d = self.eval_expr(sprite_id, &deg).to_number();
                self.sprites[sp_idx].direction = (self.sprites[sp_idx].direction + d) % 360.0;
                StepResult::Continue
            }
            StmtKind::TurnLeft(deg) => {
                let d = self.eval_expr(sprite_id, &deg).to_number();
                self.sprites[sp_idx].direction = (self.sprites[sp_idx].direction - d) % 360.0;
                StepResult::Continue
            }
            StmtKind::PointInDirection(deg) => {
                self.sprites[sp_idx].direction = self.eval_expr(sprite_id, &deg).to_number();
                StepResult::Continue
            }
            StmtKind::GoToXY { x, y } => {
                let nx = self.eval_expr(sprite_id, &x).to_number();
                let ny = self.eval_expr(sprite_id, &y).to_number();
                self.move_sprite_to(sp_idx, nx, ny);
                StepResult::Continue
            }
            StmtKind::ChangeXBy(dx) => {
                let nx = self.sprites[sp_idx].x + self.eval_expr(sprite_id, &dx).to_number();
                let ny = self.sprites[sp_idx].y;
                self.move_sprite_to(sp_idx, nx, ny);
                StepResult::Continue
            }
            StmtKind::ChangeYBy(dy) => {
                let nx = self.sprites[sp_idx].x;
                let ny = self.sprites[sp_idx].y + self.eval_expr(sprite_id, &dy).to_number();
                self.move_sprite_to(sp_idx, nx, ny);
                StepResult::Continue
            }
            StmtKind::SetX(x) => {
                let nx = self.eval_expr(sprite_id, &x).to_number();
                let ny = self.sprites[sp_idx].y;
                self.move_sprite_to(sp_idx, nx, ny);
                StepResult::Continue
            }
            StmtKind::SetY(y) => {
                let nx = self.sprites[sp_idx].x;
                let ny = self.eval_expr(sprite_id, &y).to_number();
                self.move_sprite_to(sp_idx, nx, ny);
                StepResult::Continue
            }
            StmtKind::Say { message } => {
                let text = self.eval_expr(sprite_id, &message).to_string_val();
                self.sprites[sp_idx].speech = if text.is_empty() { None } else { Some(text) };
                StepResult::Continue
            }
            StmtKind::NextCostume => {
                let len = self.sprites[sp_idx].costumes.len().max(1);
                self.sprites[sp_idx].current_costume =
                    (self.sprites[sp_idx].current_costume + 1) % len;
                StepResult::Continue
            }
            StmtKind::SwitchCostume(expr) => {
                let target = self.eval_expr(sprite_id, &expr).to_string_val();
                if let Some(pos) = self.sprites[sp_idx]
                    .costumes
                    .iter()
                    .position(|c| c == &target)
                {
                    self.sprites[sp_idx].current_costume = pos;
                }
                StepResult::Continue
            }
            StmtKind::SwitchBackdrop(expr) => {
                self.backdrop = self.eval_expr(sprite_id, &expr).to_string_val();
                StepResult::Continue
            }
            StmtKind::ChangeSizeBy(delta) => {
                let d = self.eval_expr(sprite_id, &delta).to_number();
                self.sprites[sp_idx].size = (self.sprites[sp_idx].size + d).max(5.0);
                StepResult::Continue
            }
            StmtKind::SetSizeTo(size) => {
                self.sprites[sp_idx].size = self.eval_expr(sprite_id, &size).to_number().max(5.0);
                StepResult::Continue
            }
            StmtKind::ChangeEffectBy { value, .. } => {
                let d = self.eval_expr(sprite_id, &value).to_number();
                self.sprites[sp_idx].color_effect = (self.sprites[sp_idx].color_effect + d) % 200.0;
                StepResult::Continue
            }
            StmtKind::ClearGraphicEffects => {
                self.sprites[sp_idx].color_effect = 0.0;
                StepResult::Continue
            }
            StmtKind::GoToLayer { front } => {
                let target = if front {
                    self.sprites.iter().map(|s| s.layer_order).max().unwrap_or(0) + 1
                } else {
                    self.sprites.iter().map(|s| s.layer_order).min().unwrap_or(0) - 1
                };
                self.sprites[sp_idx].layer_order = target;
                StepResult::Continue
            }
            StmtKind::Show => {
                self.sprites[sp_idx].visible = true;
                StepResult::Continue
            }
            StmtKind::Hide => {
                self.sprites[sp_idx].visible = false;
                StepResult::Continue
            }
            StmtKind::Wait(secs) => {
                let s = self.eval_expr(sprite_id, &secs).to_number().max(0.0);
                self.threads[thread_idx].wait_remaining = s;
                StepResult::Yield
            }
            StmtKind::Repeat { times, body } => {
                let n = self.eval_expr(sprite_id, &times).to_number().max(0.0).round() as usize;
                self.threads[thread_idx].frames.push(Frame::Repeat {
                    remaining: n,
                    body,
                });
                StepResult::Continue
            }
            StmtKind::Forever { body } => {
                self.threads[thread_idx].frames.push(Frame::Forever { body });
                StepResult::Continue
            }
            StmtKind::If { condition, body } => {
                if self.eval_expr(sprite_id, &condition).to_bool() {
                    self.threads[thread_idx].frames.push(Frame::BlockList {
                        stmts: body,
                        index: 0,
                    });
                }
                StepResult::Continue
            }
            StmtKind::IfElse {
                condition,
                then_body,
                else_body,
            } => {
                let chosen = if self.eval_expr(sprite_id, &condition).to_bool() {
                    then_body
                } else {
                    else_body
                };
                self.threads[thread_idx].frames.push(Frame::BlockList {
                    stmts: chosen,
                    index: 0,
                });
                StepResult::Continue
            }
            StmtKind::RepeatUntil { condition, body } => {
                self.threads[thread_idx]
                    .frames
                    .push(Frame::RepeatUntil { condition, body });
                StepResult::Continue
            }
            StmtKind::CreateCloneOfSelf => {
                if self.clone_count < 300 {
                    let mut cloned = self.sprites[sp_idx].clone();
                    cloned.id = self.next_sprite_id;
                    self.next_sprite_id += 1;
                    cloned.is_clone = true;
                    let clone_id = cloned.id;
                    let clone_scripts: Vec<Vec<Stmt>> = cloned
                        .scripts
                        .iter()
                        .filter(|sc| matches!(sc.hat, HatBlock::WhenCloneStarted))
                        .map(|sc| sc.body.clone())
                        .collect();
                    self.sprites.push(cloned);
                    self.clone_count += 1;
                    for body in clone_scripts {
                        self.threads.push(Thread {
                            sprite_id: clone_id,
                            frames: vec![Frame::BlockList {
                                stmts: body,
                                index: 0,
                            }],
                            wait_remaining: 0.0,
                            waiting_for_broadcast: None,
                            waiting_for_answer: false,
                            broadcast_tag: None,
                        });
                    }
                }
                StepResult::Continue
            }
            StmtKind::DeleteThisClone => {
                if self.sprites[sp_idx].is_clone {
                    self.sprites.remove(sp_idx);
                    self.clone_count = self.clone_count.saturating_sub(1);
                    return StepResult::Finished;
                }
                StepResult::Continue
            }
            StmtKind::Broadcast { message } => {
                self.broadcast(&message);
                StepResult::Continue
            }
            StmtKind::BroadcastAndWait { message } => {
                self.broadcast(&message);
                self.threads[thread_idx].waiting_for_broadcast = Some(message);
                StepResult::Yield
            }
            StmtKind::SetVariable { name, value } => {
                let v = self.eval_expr(sprite_id, &value);
                if self.sprites[sp_idx].local_vars.contains_key(&name) {
                    self.sprites[sp_idx].local_vars.insert(name, v);
                } else {
                    self.global_vars.insert(name, v);
                }
                StepResult::Continue
            }
            StmtKind::ChangeVariableBy { name, delta } => {
                let d = self.eval_expr(sprite_id, &delta).to_number();
                if let Some(v) = self.sprites[sp_idx].local_vars.get_mut(&name) {
                    *v = Value::Number(v.to_number() + d);
                } else {
                    let cur = self
                        .global_vars
                        .get(&name)
                        .map(|v| v.to_number())
                        .unwrap_or(0.0);
                    self.global_vars.insert(name, Value::Number(cur + d));
                }
                StepResult::Continue
            }
            StmtKind::AddToList { list, item } => {
                let v = self.eval_expr(sprite_id, &item);
                self.lists.entry(list).or_default().push(v);
                StepResult::Continue
            }
            StmtKind::DeleteAllOfList { list } => {
                self.lists.entry(list).or_default().clear();
                StepResult::Continue
            }
            StmtKind::PenDown => {
                self.sprites[sp_idx].pen_down = true;
                StepResult::Continue
            }
            StmtKind::PenUp => {
                self.sprites[sp_idx].pen_down = false;
                StepResult::Continue
            }
            StmtKind::PenEraseAll => {
                self.pen_strokes.clear();
                StepResult::Continue
            }
            StmtKind::SetPenColor { r, g, b } => {
                self.sprites[sp_idx].pen_color = [r, g, b];
                StepResult::Continue
            }
            StmtKind::AskAndWait { question } => {
                let q = self.eval_expr(sprite_id, &question).to_string_val();
                self.pending_question = Some(q);
                self.threads[thread_idx].waiting_for_answer = true;
                StepResult::Yield
            }
            StmtKind::ResetTimer => {
                self.timer = 0.0;
                StepResult::Continue
            }
        }
    }
}

enum StepResult {
    Continue,
    Yield,
    Finished,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move_and_repeat() {
        let mut proj = ProjectDef::default();
        proj.sprites[0].scripts.push(Script {
            hat: HatBlock::WhenFlagClicked,
            body: vec![Stmt::new(
                "b1",
                StmtKind::Repeat {
                    times: Expr::num(4.0),
                    body: vec![Stmt::new("b2", StmtKind::MoveSteps(Expr::num(10.0)))],
                },
            )],
        });

        let mut vm = ScratchVm::from_project(&proj);
        vm.start_green_flag();
        for _ in 0..10 {
            vm.step_frame(1.0 / 30.0);
        }
        assert!((vm.sprites[0].x - 40.0).abs() < 1e-6);
        assert!(!vm.is_running());
    }

    #[test]
    fn test_broadcast_and_variables() {
        let mut proj = ProjectDef::default();
        proj.sprites[0].scripts.push(Script {
            hat: HatBlock::WhenFlagClicked,
            body: vec![
                Stmt::new(
                    "s1",
                    StmtKind::SetVariable {
                        name: "スコア".to_string(),
                        value: Expr::num(10.0),
                    },
                ),
                Stmt::new(
                    "s2",
                    StmtKind::BroadcastAndWait {
                        message: "ボーナス".to_string(),
                    },
                ),
            ],
        });
        proj.sprites[0].scripts.push(Script {
            hat: HatBlock::WhenBroadcastReceived {
                message: "ボーナス".to_string(),
            },
            body: vec![Stmt::new(
                "s3",
                StmtKind::ChangeVariableBy {
                    name: "スコア".to_string(),
                    delta: Expr::num(5.0),
                },
            )],
        });

        let mut vm = ScratchVm::from_project(&proj);
        vm.start_green_flag();
        for _ in 0..10 {
            vm.step_frame(1.0 / 30.0);
        }
        assert_eq!(vm.global_vars.get("スコア"), Some(&Value::Number(15.0)));
    }
}
