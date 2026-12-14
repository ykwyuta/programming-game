mod program;
mod visual;

use super::{WorkshopClear, WorkshopGame};
use crate::adventure::cover;
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{MUTED, PicoMood, card_frame, draw_pico_avatar, pill_button, voice_button};
use eframe::egui::{self, Color32, Rect, RichText, TextureHandle, Ui, Vec2, pos2, vec2};
use program::{HEIGHT, Kind, Playback, Point, Problem, Sprite, WIDTH};
use std::time::Duration;
use visual::{DIRECTIONS, Editor, Preview, Workspace};

const ACCENT: Color32 = Color32::from_rgb(19, 104, 105);
const GOLD: Color32 = Color32::from_rgb(245, 194, 75);
const DARK: Color32 = Color32::from_rgb(19, 60, 66);
const PROGRESS_KEY: &str = "joho-marble-lessons-v1";

const FIRST: &str = "sprite pico = Robot(1, 3)\nsprite tama = Ball(3, 3)\nsprite goal = Goal(5, 3)\nsprite wall1 = Wall(3, 2)\nsprite wall2 = Wall(4, 2)\nsprite wall3 = Wall(2, 4)\n\npico.move(right)\n";
const TURN: &str = "sprite pico = Robot(1, 2)\nsprite tama = Ball(3, 2)\nsprite goal = Goal(5, 4)\nsprite wall1 = Wall(2, 3)\nsprite wall2 = Wall(4, 3)\nsprite wall3 = Wall(6, 2)\nsprite wall4 = Wall(5, 5)\n\n# hakobu を ていぎして、2つの むきに つかおう。\n";
const TWO_BOARD: &str = "sprite pico = Robot(1, 2)\nsprite tama = Ball(3, 2)\nsprite ao = Ball(3, 5)\nsprite goal1 = Goal(5, 2)\nsprite goal2 = Goal(5, 5)\nsprite wall1 = Wall(2, 3)\nsprite wall2 = Wall(3, 4)\nsprite wall3 = Wall(5, 3)\n";
const LAB_BOARD: &str = "sprite pico = Robot(1, 3)\nsprite tama = Ball(3, 3)\nsprite goal = Goal(5, 3)\nsprite wall1 = Wall(3, 2)\nsprite wall2 = Wall(4, 4)\n";
const FUNCTION: &str =
    "fn hakobu(robot, muki, kazu)\n  repeat kazu\n    robot.move(muki)\n  end\nend";

#[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
enum Course {
    #[default]
    Sprite,
    Function,
    Condition,
    Create,
}

impl Course {
    const ALL: [Self; 4] = [Self::Sprite, Self::Function, Self::Condition, Self::Create];

    fn label(self) -> &'static str {
        match self {
            Self::Sprite => "スプライト",
            Self::Function => "関数",
            Self::Condition => "条件分岐",
            Self::Create => "ステージを つくる",
        }
    }

    fn goal(self) -> (&'static str, &'static str) {
        match self {
            Self::Sprite => (
                "ピコを うごかして、玉を ゴールに はこぼう。",
                "marble.sprite",
            ),
            Self::Function => (
                "関数の ブロックを つくろう。向きと 回数を 変えて、同じ 関数で 右と 下へ はこぼう。",
                "marble.function",
            ),
            Self::Condition => (
                "あかい 玉が ゴールに のったら、条件分岐で あおい 玉を はこぼう。",
                "marble.condition",
            ),
            Self::Create => (
                "ピコ、玉、かべ、ゴールを おいて、ブロックで クリアできる ステージを つくろう。",
                "marble.create",
            ),
        }
    }

    fn starter(self) -> String {
        match self {
            Self::Sprite => FIRST.to_owned(),
            Self::Function => TURN.to_owned(),
            Self::Condition => format!("{TWO_BOARD}\n{FUNCTION}\n\nhakobu(pico, right, 3)\n"),
            Self::Create => LAB_BOARD.to_owned(),
        }
    }

    fn key(self) -> String {
        format!("joho-marble-blocks-v1-{}", self as usize)
    }

    fn legacy_key(self) -> String {
        format!("joho-marble-draft-v1-{}", self as usize)
    }
}

pub(super) struct MarbleArt {
    pub(super) header: TextureHandle,
    atlas: TextureHandle,
}

impl MarbleArt {
    pub(super) fn new(ctx: &egui::Context) -> Self {
        Self {
            header: crate::decode_texture(
                ctx,
                "marble_lab",
                include_bytes!("../../../../../assets/images/marble_lab.jpg"),
                false,
            ),
            atlas: crate::decode_texture(
                ctx,
                "marble_sprites",
                include_bytes!("../../../../../assets/images/marble_sprites.png"),
                false,
            ),
        }
    }

    fn uv(index: usize) -> Rect {
        let cell = vec2(1.0 / 3.0, 1.0 / 2.0);
        Rect::from_min_size(
            pos2((index % 3) as f32 * cell.x, (index / 3) as f32 * cell.y),
            cell,
        )
        .shrink(0.0015)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Place(Kind),
    Erase,
}

struct RunView {
    result: Playback,
    frame: usize,
    playing: bool,
    last: f64,
    reported: bool,
}

impl RunView {
    fn finished(&self) -> bool {
        self.frame + 1 >= self.result.frames.len()
    }

    fn step(&mut self) {
        if !self.finished() {
            self.frame += 1;
        }
        if self.finished() {
            self.playing = false;
        }
    }

    fn unmet_goal(&self, course: Course) -> Option<&'static str> {
        if !self.result.won {
            Some("ぜんぶの 玉を ゴールに のせよう。")
        } else if course == Course::Function && !self.result.reused_function {
            Some("同じ 関数に ちがう むきを わたして、2つの むきに 玉を はこぼう。")
        } else if course == Course::Condition && !self.result.tested_condition {
            Some("「もし」で しらべて、あおい 玉を はこぼう。")
        } else {
            None
        }
    }
}

pub(super) struct MarbleDesk {
    course: Course,
    workspace: Workspace,
    preview: Preview,
    editor: Editor,
    old_draft: Option<String>,
    migration_problem: bool,
    completed: [bool; 3],
    tool: Tool,
    editing_stage: bool,
    last_board_edit: Option<Workspace>,
    run: Option<RunView>,
    notice: Option<Problem>,
    selected_object: Option<usize>,
    object_name: String,
    scroll_to_editor: bool,
    scroll_to_board: bool,
}

impl Default for MarbleDesk {
    fn default() -> Self {
        let course = Course::Sprite;
        let completed: [bool; 3] = crate::storage::read(PROGRESS_KEY).unwrap_or_default();
        let first = completed
            .iter()
            .position(|&done| !done)
            .map_or(Course::Create, |index| Course::ALL[index]);
        let mut desk = Self {
            course,
            workspace: Workspace::import(FIRST).expect("valid first course"),
            preview: Preview::default(),
            editor: Editor::default(),
            old_draft: None,
            migration_problem: false,
            completed,
            tool: Tool::Place(Kind::Wall),
            editing_stage: false,
            last_board_edit: None,
            run: None,
            notice: None,
            selected_object: None,
            object_name: String::new(),
            scroll_to_editor: false,
            scroll_to_board: false,
        };
        desk.open(first);
        desk
    }
}

impl MarbleDesk {
    fn open(&mut self, course: Course) {
        self.course = course;
        let (workspace, old_draft, migration_problem) = load_workspace(course);
        self.workspace = workspace;
        self.preview = self.workspace.preview();
        self.editor = Editor::default();
        self.old_draft = old_draft;
        self.migration_problem = migration_problem;
        self.editing_stage = course == Course::Create;
        self.last_board_edit = None;
        self.run = None;
        self.notice = None;
        self.selected_object = None;
        self.object_name.clear();
        self.scroll_to_editor = false;
        self.scroll_to_board = false;
    }

    pub(super) fn return_to_course(&mut self) {
        self.editing_stage = self.course == Course::Create && self.run.is_none();
    }

    pub(super) fn course_id(&self) -> usize {
        self.course as usize
    }

    fn persist(&mut self) {
        self.run = None;
        self.preview = self.workspace.preview();
        self.notice =
            (!crate::storage::write(&self.course.key(), &self.workspace)).then(|| Problem {
                line: 0,
                message: "この たんまつには ほぞん できなかったよ。コードを コピーできます。"
                    .to_owned(),
            });
    }

    fn start(&mut self, playing: bool, now: f64) {
        self.editing_stage = false;
        self.notice = None;
        match program::run_program(&self.workspace.program) {
            Ok(result) => {
                self.run = Some(RunView {
                    result,
                    frame: 0,
                    playing,
                    last: now,
                    reported: false,
                })
            }
            Err(error) => {
                self.run = None;
                self.notice = Some(error);
            }
        }
    }

    fn advance(&mut self, ctx: &egui::Context) -> Option<WorkshopClear> {
        let run = self.run.as_mut()?;
        if run.playing {
            let now = ctx.input(|input| input.time);
            if now - run.last >= 0.25 {
                run.last = now;
                run.step();
            }
            ctx.request_repaint_after(Duration::from_millis(35));
        }
        if !run.finished() || run.reported {
            return None;
        }
        run.reported = true;
        if run.result.problem.is_some() || run.unmet_goal(self.course).is_some() {
            return None;
        }
        if let Some(done) = self.completed.get_mut(self.course as usize) {
            *done = true;
            let saved: [bool; 3] = crate::storage::read(PROGRESS_KEY).unwrap_or_default();
            for (done, already) in self.completed.iter_mut().zip(saved) {
                *done |= already;
            }
            crate::storage::write(PROGRESS_KEY, &self.completed);
        }
        ctx.request_repaint();
        let changed = self.course == Course::Create && changed_stage(&self.workspace.program.board);
        Some(WorkshopClear {
            game: WorkshopGame::Marble,
            tested_project: changed,
            changed_project: changed,
            bonus: None,
        })
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        art: &MarbleArt,
        voice: &mut VoicePlayer,
    ) -> Option<WorkshopClear> {
        let clear = self.advance(ui.ctx());
        if ui.available_width() >= 740.0 {
            cover(
                ui,
                &art.header,
                (ui.available_width() * 0.125).min(140.0),
                12.0,
            );
        }
        ui.heading(
            RichText::new("ピコの 玉はこびラボ")
                .size(27.0)
                .strong()
                .color(ACCENT),
        );
        ui.horizontal_wrapped(|ui| {
            for course in Course::ALL {
                let done = self
                    .completed
                    .get(course as usize)
                    .copied()
                    .unwrap_or(false);
                let label = if done {
                    format!("✓ {}", course.label())
                } else {
                    course.label().to_owned()
                };
                if ui
                    .add(
                        egui::Button::new(label)
                            .selected(self.course == course)
                            .min_size(Vec2::splat(44.0)),
                    )
                    .clicked()
                    && self.course != course
                {
                    self.open(course);
                }
            }
        });
        let (message, cue) = self.course.goal();
        let cue = if self.finished_successfully() {
            VoiceCue::Clear
        } else if self.notice.is_some()
            || self
                .run
                .as_ref()
                .is_some_and(|run| run.finished() && run.result.problem.is_some())
        {
            VoiceCue::Guide("marble.fix")
        } else {
            VoiceCue::Guide(cue)
        };
        voice.guide(cue);
        ui.horizontal(|ui| {
            voice_button(ui, voice, cue, "▶ きく");
            ui.add(egui::Label::new(RichText::new(message).strong()).wrap());
        });
        if self.course == Course::Create {
            ui.horizontal_wrapped(|ui| {
                for (editing, label) in [(true, "マスに おく"), (false, "ブロックで ためす")]
                {
                    if ui
                        .add(
                            egui::Button::new(label)
                                .selected(self.editing_stage == editing)
                                .min_size(Vec2::splat(44.0)),
                        )
                        .clicked()
                    {
                        self.editing_stage = editing;
                        if editing {
                            self.run = None;
                        }
                    }
                }
            });
        }
        if ui.available_width() >= 825.0 {
            ui.columns(2, |columns| {
                self.board_panel(&mut columns[0], art);
                self.program_panel(&mut columns[1]);
            });
        } else {
            self.board_panel(ui, art);
            self.program_panel(ui);
        }
        clear
    }

    fn finished_successfully(&self) -> bool {
        self.run.as_ref().is_some_and(|run| {
            run.finished() && run.result.problem.is_none() && run.unmet_goal(self.course).is_none()
        })
    }

    fn controls(&mut self, ui: &mut Ui) {
        let now = ui.input(|input| input.time);
        ui.horizontal_wrapped(|ui| {
            if self.run.as_ref().is_some_and(|run| run.playing) {
                if pill_button(ui, "とめる", ACCENT).clicked()
                    && let Some(run) = &mut self.run
                {
                    run.playing = false;
                }
            } else if self.run.as_ref().is_some_and(|run| !run.finished()) {
                if pill_button(ui, "▶ つづける", ACCENT).clicked()
                    && let Some(run) = &mut self.run
                {
                    run.last = now;
                    run.playing = true;
                    ui.ctx().request_repaint();
                }
            } else if pill_button(ui, "▶ じっこう", ACCENT).clicked() {
                self.start(true, now);
                ui.ctx().request_repaint();
            }
            if ui
                .add(egui::Button::new("1つ すすむ").min_size(Vec2::splat(44.0)))
                .clicked()
            {
                if self.run.as_ref().is_none_or(RunView::finished) {
                    self.start(false, now);
                }
                if let Some(run) = &mut self.run {
                    run.playing = false;
                    run.step();
                }
                ui.ctx().request_repaint();
            }
            if ui
                .add(egui::Button::new("リセット").min_size(Vec2::splat(44.0)))
                .clicked()
            {
                self.run = None;
                self.notice = None;
            }
        });
    }

    fn board_panel(&mut self, ui: &mut Ui, art: &MarbleArt) {
        if std::mem::take(&mut self.scroll_to_board) {
            ui.scroll_to_cursor(Some(egui::Align::Min));
        }
        card_frame()
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if self.editing_stage {
                    self.tools(ui, art);
                } else {
                    self.controls(ui);
                    if self.course == Course::Sprite {
                        ui.add_enabled_ui(
                            !self.run.as_ref().is_some_and(|run| run.playing),
                            |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label("ついか");
                                    for (label, code) in DIRECTIONS {
                                        if ui
                                            .add(
                                                egui::Button::new(label)
                                                    .min_size(Vec2::splat(44.0)),
                                            )
                                            .clicked()
                                        {
                                            self.workspace.add_move(code);
                                            self.last_board_edit = None;
                                            self.persist();
                                        }
                                    }
                                });
                            },
                        );
                    }
                }
                if ui.ctx().screen_rect().width() < 855.0
                    && ui.button("ブロックを くむ ↓").clicked()
                {
                    self.scroll_to_editor = true;
                }
                let trace = self.run.as_ref().map(|run| &run.result.frames[run.frame]);
                let selected = draw_board(
                    ui,
                    art,
                    &self.workspace.program.board,
                    trace.map(|frame| frame.positions.as_slice()),
                    self.editing_stage,
                );
                if let Some(point) = selected {
                    let mut board = self.workspace.program.board.clone();
                    match edit_stage(&mut board, point, self.tool) {
                        Ok(()) if board != self.workspace.program.board => {
                            self.commit_board(board);
                            self.selected_object = None;
                        }
                        Ok(()) => {}
                        Err(message) => self.board_problem(message),
                    }
                }
                if let Some(problem) = self.notice.as_ref() {
                    show_problem(ui, problem, None);
                } else if let Some(problem) = self
                    .run
                    .as_ref()
                    .filter(|run| run.finished())
                    .and_then(|run| run.result.problem.as_ref())
                {
                    show_problem(ui, problem, Some(&self.preview));
                } else if let Some(run) = &self.run {
                    if run.finished() {
                        let status = run
                            .unmet_goal(self.course)
                            .unwrap_or("クリア！ 玉が ぜんぶ ゴールに のったよ。");
                        ui.colored_label(ACCENT, RichText::new(status).strong());
                        if self.finished_successfully()
                            && self.course != Course::Create
                            && pill_button(ui, "つぎへ ▶", ACCENT).clicked()
                        {
                            self.open(Course::ALL[self.course as usize + 1]);
                        }
                    } else {
                        let frame = &run.result.frames[run.frame];
                        ui.colored_label(
                            ACCENT,
                            RichText::new(format!(
                                "{}　{} / {}",
                                frame.message,
                                run.frame,
                                run.result.frames.len() - 1
                            ))
                            .strong(),
                        );
                    }
                } else {
                    ui.colored_label(MUTED, "ピコは 玉を 1こずつ おせるよ。かべは とおれない。");
                }
                if self.editing_stage {
                    self.sprite_properties(ui);
                } else {
                    show_objects(ui, &self.workspace.program.board, self.run.as_ref());
                }
            });
    }

    fn commit_board(&mut self, board: Vec<Sprite>) {
        self.last_board_edit = Some(self.workspace.clone());
        self.workspace.program.board = board;
        self.persist();
    }

    fn board_problem(&mut self, message: &str) {
        self.notice = Some(Problem {
            line: 0,
            message: message.to_owned(),
        });
    }

    fn tools(&mut self, ui: &mut Ui, art: &MarbleArt) {
        ui.horizontal_wrapped(|ui| {
            for kind in [Kind::Robot, Kind::Ball, Kind::Wall, Kind::Goal] {
                let tool = Tool::Place(kind);
                if ui
                    .add(
                        egui::Button::new(kind.label())
                            .selected(self.tool == tool)
                            .min_size(Vec2::splat(44.0)),
                    )
                    .clicked()
                {
                    self.tool = tool;
                }
            }
            if ui
                .add(
                    egui::Button::new("けす")
                        .selected(self.tool == Tool::Erase)
                        .min_size(Vec2::splat(44.0)),
                )
                .clicked()
            {
                self.tool = Tool::Erase;
            }
            if ui
                .add_enabled(
                    self.last_board_edit.is_some(),
                    egui::Button::new("ひとつ もどす"),
                )
                .clicked()
                && let Some(previous) = self.last_board_edit.take()
            {
                self.workspace = previous;
                self.selected_object = None;
                self.persist();
            }
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::new(&art.atlas)
                    .uv(MarbleArt::uv(5))
                    .maintain_aspect_ratio(false)
                    .fit_to_exact_size(Vec2::splat(28.0)),
            );
            ui.add(egui::Label::new("おく ものを えらんで、マスを おそう。").wrap());
        });
    }

    fn sprite_properties(&mut self, ui: &mut Ui) {
        if self.workspace.program.board.is_empty() {
            return;
        }
        egui::CollapsingHeader::new("スプライトの 定義（なまえ・座標）").show(ui, |ui| {
            let mut selection = self.selected_object;
            egui::ComboBox::from_id_salt("marble-sprite")
                .selected_text(selection.map_or("スプライトを えらぶ", |index| {
                    self.workspace.program.board[index].name.as_str()
                }))
                .show_ui(ui, |ui| {
                    for (index, object) in self.workspace.program.board.iter().enumerate() {
                        ui.selectable_value(
                            &mut selection,
                            Some(index),
                            format!("{}（{}）", object.name, object.kind.label()),
                        );
                    }
                });
            if selection != self.selected_object {
                self.selected_object = selection;
                self.object_name = selection.map_or(String::new(), |index| {
                    self.workspace.program.board[index].name.clone()
                });
            }
            let Some(index) = self.selected_object else {
                return;
            };
            let sprite = self.workspace.program.board[index].clone();
            let mut at = sprite.at;
            ui.horizontal_wrapped(|ui| {
                ui.label("よこ x");
                ui.add(egui::DragValue::new(&mut at.x).range(1..=WIDTH));
                ui.label("たて y");
                ui.add(egui::DragValue::new(&mut at.y).range(1..=HEIGHT));
            });
            if at != sprite.at {
                let mut board = self.workspace.program.board.clone();
                match program::check_placement(&board, Some(index), sprite.kind, at) {
                    Ok(()) => {
                        board[index].at = at;
                        self.commit_board(board);
                    }
                    Err(message) => self.board_problem(message),
                }
            }
            ui.horizontal_wrapped(|ui| {
                ui.label("なまえ");
                ui.add(
                    egui::TextEdit::singleline(&mut self.object_name)
                        .desired_width(112.0)
                        .char_limit(24),
                );
                let name = self.object_name.trim().to_owned();
                if name != sprite.name && ui.button("なまえを かえる").clicked() {
                    if program::binding(&name)
                        && self
                            .workspace
                            .program
                            .board
                            .iter()
                            .all(|other| other.name != name)
                        && self
                            .workspace
                            .program
                            .functions
                            .iter()
                            .all(|function| !function.parameters.contains(&name))
                    {
                        self.last_board_edit = Some(self.workspace.clone());
                        self.workspace.rename_sprite(index, name);
                        self.persist();
                    } else {
                        self.board_problem(
                            "ほかの スプライトや ひきすうと かぶらない えいじの なまえに しよう。",
                        );
                    }
                }
            });
        });
    }

    fn program_panel(&mut self, ui: &mut Ui) {
        if std::mem::take(&mut self.scroll_to_editor) {
            ui.scroll_to_cursor(Some(egui::Align::Min));
        }
        card_frame().inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("ブロックで プログラムを つくる");
            if ui.ctx().screen_rect().width() < 855.0 && pill_button(ui, "▶ ボードで じっこう", ACCENT).clicked() {
                self.start(true, ui.input(|input| input.time));
                self.scroll_to_board = true;
                ui.ctx().request_repaint();
            }
            if self.migration_problem {
                ui.colored_label(MUTED, "前の 下書きに 組み立てられない 行が あったよ。もとの コードは 下の 参考欄に のこっているよ。");
            }
            let active = self.run.as_ref().map(|run| {
                run.result.problem.as_ref().filter(|_| run.finished())
                    .map_or(run.result.frames[run.frame].line, |error| error.line)
            }).filter(|&id| id != 0);
            if let Some(id) = active {
                self.editor.debug_link(ui, &self.workspace, id);
            }
            if self.editor.show(ui, &mut self.workspace, active) {
                self.last_board_edit = None;
                self.persist();
            }
            ui.collapsing("ヒント", |ui| self.reference(ui));
            ui.collapsing("参考コード（読むだけ）", |ui| {
                if ui.button("コードを コピー").clicked() {
                    ui.ctx().copy_text(self.preview.code.clone());
                }
                if let Some(id) = active && let Some(line) = self.preview.block_lines.get(&id) {
                    ui.colored_label(ACCENT, format!("いまの ブロックは {line} 行め"));
                }
                egui::ScrollArea::vertical().id_salt("marble-source-reference").max_height(280.0)
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(self.preview.code.as_str()).monospace()).wrap().selectable(true));
                    });
                if let Some(source) = &self.old_draft {
                    ui.collapsing("前の エディターの 下書き", |ui| {
                        if ui.button("前の 下書きを コピー").clicked() {
                            ui.ctx().copy_text(source.clone());
                        }
                        ui.add(egui::Label::new(RichText::new(source).monospace()).wrap().selectable(true));
                    });
                }
            });
        });
    }

    fn reference(&self, ui: &mut Ui) {
        ui.label(match self.course {
            Course::Sprite => "みぎに 3マス すすむと、とちゅうから 玉を おせるよ。",
            Course::Function => "関数を つくって、ひきすうを たそう。中の「くりかえす」で kazu を えらぶよ。その中の「うごく」で robot と muki を えらぼう。",
            Course::Condition => "「もし」の 中で、あかい 玉 tama が ゴールに いるか しらべよう。あてはまったら、ピコを ひだりの はしまで もどし、したへ すすんで、あおい 玉を おそう。",
            Course::Create => "玉と ゴールは おなじ かずだけ。かべを よける みちと、玉の うしろに まわれる マスを のこそう。",
        });
        if self.course == Course::Function {
            ui.label("はじめの めいれいに もどって、関数を 右へ 3回 よぼう。ピコを うえ・みぎへ すすめたら、おなじ 関数を 下へ 2回 よぼう。");
        }
    }
}

fn load_workspace(course: Course) -> (Workspace, Option<String>, bool) {
    let existing = crate::storage::read(&course.key());
    let legacy = crate::storage::read(&course.legacy_key());
    migrate_workspace(course, existing, legacy)
}

fn migrate_workspace(
    course: Course,
    existing: Option<Workspace>,
    legacy: Option<String>,
) -> (Workspace, Option<String>, bool) {
    if let Some(workspace) = existing {
        return (workspace, legacy, false);
    }
    let mut starter = Workspace::import(&course.starter()).expect("valid starter workspace");
    let Some(text) = legacy.as_deref() else {
        return (starter, None, false);
    };
    if let Ok(workspace) = Workspace::import(text) {
        return (workspace, legacy, false);
    }
    if let Ok(board) = program::objects(text)
        && !board.is_empty()
    {
        starter.program.board = board;
    }
    (starter, legacy, true)
}

fn show_problem(ui: &mut Ui, problem: &Problem, preview: Option<&Preview>) {
    let line = if problem.line == 0 {
        String::new()
    } else if let Some(preview) = preview {
        preview
            .block_lines
            .get(&problem.line)
            .map_or_else(String::new, |line| format!("参考コード {line}行　"))
    } else {
        format!("{}行　", problem.line)
    };
    ui.colored_label(
        Color32::from_rgb(152, 58, 31),
        RichText::new(format!("{line}{}", problem.message)).strong(),
    );
}

fn show_objects(ui: &mut Ui, objects: &[Sprite], run: Option<&RunView>) {
    if objects.is_empty() {
        return;
    }
    egui::CollapsingHeader::new("スプライトの なかみ（x・y）")
        .default_open(true)
        .show(ui, |ui| {
            let positions = run.map(|run| &run.result.frames[run.frame].positions);
            ui.horizontal_wrapped(|ui| {
                for (index, sprite) in objects
                    .iter()
                    .enumerate()
                    .filter(|(_, sprite)| sprite.kind != Kind::Wall)
                {
                    let at = positions
                        .and_then(|points| points.get(index))
                        .copied()
                        .unwrap_or(sprite.at);
                    ui.colored_label(
                        MUTED,
                        format!(
                            "{} {} ({}, {})",
                            sprite.name,
                            sprite.kind.code(),
                            at.x,
                            at.y
                        ),
                    );
                }
            });
        });
}

fn draw_board(
    ui: &mut Ui,
    art: &MarbleArt,
    objects: &[Sprite],
    positions: Option<&[Point]>,
    edit: bool,
) -> Option<Point> {
    let available = ui.available_width().min(510.0);
    let step = (available - 22.0) / f32::from(WIDTH);
    let (rect, _) = ui.allocate_exact_size(
        vec2(available, f32::from(HEIGHT) * step + 22.0),
        egui::Sense::hover(),
    );
    let origin = rect.min + vec2(17.0, 17.0);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 10.0, DARK);
    let tile = |at: Point| {
        Rect::from_min_size(
            origin + vec2(f32::from(at.x - 1), f32::from(at.y - 1)) * step,
            Vec2::splat(step),
        )
    };
    let mut pressed = None;
    for y in 1..=HEIGHT {
        for x in 1..=WIDTH {
            let at = Point::new(x, y);
            let rect = tile(at);
            let response = if edit {
                Some(
                    ui.interact(
                        rect,
                        ui.id().with(("marble-tile", x, y)),
                        egui::Sense::click(),
                    )
                    .on_hover_text(format!("x={x} y={y}")),
                )
            } else {
                None
            };
            let fill = if response.as_ref().is_some_and(|response| response.hovered()) {
                Color32::from_rgb(255, 216, 110)
            } else if (x + y) % 2 == 0 {
                Color32::from_rgb(237, 223, 177)
            } else {
                Color32::from_rgb(251, 239, 204)
            };
            painter.rect_filled(rect.shrink(1.5), 5.0, fill);
            if response.is_some_and(|response| response.clicked()) {
                pressed = Some(at);
            }
        }
    }
    let font = egui::FontId::proportional(11.0);
    for x in 1..=WIDTH {
        painter.text(
            pos2(tile(Point::new(x, 1)).center().x, origin.y - 8.0),
            egui::Align2::CENTER_CENTER,
            x,
            font.clone(),
            Color32::WHITE,
        );
    }
    for y in 1..=HEIGHT {
        painter.text(
            pos2(origin.x - 8.0, tile(Point::new(1, y)).center().y),
            egui::Align2::CENTER_CENTER,
            y,
            font.clone(),
            Color32::WHITE,
        );
    }
    let at = |index: usize, sprite: &Sprite| {
        positions
            .and_then(|points| points.get(index))
            .copied()
            .unwrap_or(sprite.at)
    };
    let goals: Vec<_> = objects
        .iter()
        .filter(|sprite| sprite.kind == Kind::Goal)
        .map(|sprite| sprite.at)
        .collect();
    let sprites = objects
        .iter()
        .enumerate()
        .filter(|(_, sprite)| sprite.kind == Kind::Goal)
        .chain(
            objects
                .iter()
                .enumerate()
                .filter(|(_, sprite)| sprite.kind != Kind::Goal),
        );
    let mut ball_color = 0;
    for (index, sprite) in sprites {
        let point = at(index, sprite);
        let bounds = tile(point);
        match sprite.kind {
            Kind::Robot => draw_pico_avatar(
                &painter,
                bounds.center() + vec2(0.0, step * 0.12),
                step * 0.0145,
                PicoMood::Normal,
            ),
            kind => {
                let part = match kind {
                    Kind::Wall => 3,
                    Kind::Goal => 4,
                    Kind::Ball => {
                        let color = ball_color % 3;
                        ball_color += 1;
                        if goals.contains(&point) {
                            painter.circle_stroke(
                                bounds.center(),
                                step * 0.43,
                                egui::Stroke::new(3.0, GOLD),
                            );
                        }
                        color
                    }
                    Kind::Robot => unreachable!(),
                };
                let image = if kind == Kind::Ball && goals.contains(&point) {
                    bounds.shrink(step * 0.15)
                } else {
                    bounds
                };
                painter.image(art.atlas.id(), image, MarbleArt::uv(part), Color32::WHITE);
            }
        }
    }
    pressed
}

fn edit_stage(board: &mut Vec<Sprite>, point: Point, tool: Tool) -> Result<(), &'static str> {
    match tool {
        Tool::Erase => {
            let found = board
                .iter()
                .enumerate()
                .filter(|(_, sprite)| sprite.at == point)
                .min_by_key(|(_, sprite)| sprite.kind == Kind::Goal);
            if let Some((index, _)) = found {
                board.remove(index);
            }
        }
        Tool::Place(kind) => {
            if board
                .iter()
                .any(|sprite| sprite.kind == kind && sprite.at == point)
            {
                return Ok(());
            }
            let moving = if kind == Kind::Robot {
                board.iter().position(|sprite| sprite.kind == Kind::Robot)
            } else {
                None
            };
            program::check_placement(board, moving, kind, point)?;
            if let Some(index) = moving {
                board[index].at = point;
            } else {
                let name = visual::next_name(kind.prefix(), |name| {
                    board.iter().any(|sprite| sprite.name == name)
                });
                board.push(Sprite {
                    name,
                    kind,
                    at: point,
                });
            }
        }
    }
    Ok(())
}

fn changed_stage(board: &[Sprite]) -> bool {
    let placement = |board: &[Sprite]| {
        let mut values: Vec<_> = board
            .iter()
            .map(|sprite| (sprite.kind as u8, sprite.at.x, sprite.at.y))
            .collect();
        values.sort_unstable();
        values
    };
    let original = program::objects(LAB_BOARD).expect("valid lab board");
    placement(board) != placement(&original)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_function_reuses_the_robot_and_direction_arguments_around_a_corner() {
        let source = format!(
            "{TURN}\nhakobu(pico, right, 3)\npico.move(up)\npico.move(right)\nhakobu(pico, down, 2)\n{FUNCTION}\n"
        );
        let result = program::run(&source).unwrap();
        assert!(result.won);
        assert!(result.reused_function);
        let positions = &result.frames.last().unwrap().positions;
        assert_eq!(positions[1], Point::new(5, 4));
    }

    #[test]
    fn a_ball_property_can_guard_delivery_of_a_second_object() {
        let source = Course::Condition.starter()
            + "if tama.on_goal()\n  hakobu(pico, left, 3)\n  hakobu(pico, down, 3)\n  hakobu(pico, right, 3)\nelse\n  pico.move(up)\nend\n";
        let result = program::run(&source).unwrap();
        assert!(result.problem.is_none());
        assert!(result.won && result.tested_condition);
        let positions = &result.frames.last().unwrap().positions;
        assert_eq!(positions[1], Point::new(5, 2));
        assert_eq!(positions[2], Point::new(5, 5));
    }

    #[test]
    fn a_wall_blocks_a_push_and_conditions_can_take_the_else_branch() {
        let board = "sprite pico = Robot(2, 3)\nsprite tama = Ball(3, 3)\nsprite wall = Wall(4, 3)\nsprite goal = Goal(5, 3)\n";
        let blocked = program::run(&(board.to_owned() + "pico.move(right)\n")).unwrap();
        assert_eq!(blocked.problem.unwrap().line, 5);
        assert_eq!(blocked.frames[0].positions[1], Point::new(3, 3));
        let detour = program::run(
            &(board.to_owned()
                + "if pico.can_move(right)\n  pico.move(right)\nelse\n  pico.move(up)\nend\n"),
        )
        .unwrap();
        assert!(detour.problem.is_none());
        assert_eq!(detour.frames.last().unwrap().positions[0], Point::new(2, 2));
    }

    #[test]
    fn visual_placement_updates_the_reference_and_keeps_the_program() {
        let source = format!("{LAB_BOARD}\n{FUNCTION}\nhakobu(pico, right, 3)\n");
        let mut work = Workspace::import(&source).unwrap();
        edit_stage(
            &mut work.program.board,
            Point::new(3, 4),
            Tool::Place(Kind::Wall),
        )
        .unwrap();
        let preview = work.preview();
        assert!(preview.code.contains("sprite wall = Wall(3, 4)"));
        assert!(preview.code.contains(FUNCTION));
        assert!(program::run_program(&work.program).unwrap().won);
        assert!(changed_stage(&work.program.board));
        let main = work.program.main.clone();
        let block_line = preview.block_lines[&main[0].id];
        assert_eq!(
            preview.code.lines().nth(block_line - 1),
            Some("hakobu(pico, right, 3)")
        );
        assert!(program::run(&preview.code).unwrap().won);
        edit_stage(
            &mut work.program.board,
            Point::new(2, 3),
            Tool::Place(Kind::Robot),
        )
        .unwrap();
        assert!(work.preview().code.contains("sprite pico = Robot(2, 3)"));
        assert!(work.program.main == main);
        assert_eq!(
            work.program
                .board
                .iter()
                .filter(|sprite| sprite.kind == Kind::Robot)
                .count(),
            1
        );
    }

    #[test]
    fn legacy_drafts_become_blocks_and_invalid_source_remains_available() {
        let valid = format!("{FIRST}pico.move(right)\npico.move(right)\n");
        let (work, original, failed) = migrate_workspace(Course::Sprite, None, Some(valid.clone()));
        assert_eq!(original.as_deref(), Some(valid.as_str()));
        assert!(!failed);
        assert!(program::run_program(&work.program).unwrap().won);

        let invalid = "sprite pico = Robot(2, 5)\nfn unfinished()\n".to_owned();
        let (fallback, original, failed) =
            migrate_workspace(Course::Sprite, None, Some(invalid.clone()));
        assert_eq!(original.as_deref(), Some(invalid.as_str()));
        assert!(failed);
        assert_eq!(fallback.program.board[0].at, Point::new(2, 5));

        let (existing, _, failed) = migrate_workspace(Course::Sprite, Some(work), Some(invalid));
        assert!(!failed);
        assert_eq!(existing.program.main.len(), 3);
    }

    #[test]
    fn unclosed_functions_point_to_the_declaration_and_recursive_calls_stop() {
        let unclosed = program::run(&(format!("{LAB_BOARD}\nfn go(muki)\n  pico.move(muki)\n")));
        assert_eq!(unclosed.err().unwrap().line, 7);
        let recursion =
            program::run(&(format!("{LAB_BOARD}\nfn loop()\n  loop()\nend\nloop()\n"))).unwrap();
        assert!(recursion.problem.is_some());
        assert!(!recursion.won);
    }
}
