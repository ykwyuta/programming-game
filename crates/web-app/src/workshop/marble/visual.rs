use super::program::{
    self, Condition, Expression, Function, Instruction, Kind, Program, Statement,
};
use crate::theme::{INK, MUTED, number_badge, pill_button};
use eframe::egui::{self, Color32, RichText, Stroke, Ui, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

const MOVE: Color32 = Color32::from_rgb(215, 234, 251);
const CALL: Color32 = Color32::from_rgb(232, 222, 250);
const REPEAT: Color32 = Color32::from_rgb(251, 230, 170);
const TEST: Color32 = Color32::from_rgb(207, 237, 218);
const ACTIVE: Color32 = Color32::from_rgb(183, 104, 10);
const MAX_NESTING: usize = 14;

pub(super) const DIRECTIONS: [(&str, &str); 4] = [
    ("みぎ", "right"),
    ("した", "down"),
    ("ひだり", "left"),
    ("うえ", "up"),
];

#[derive(Clone, Deserialize, Serialize)]
pub struct Workspace {
    pub program: Program,
    next_id: usize,
}

impl Workspace {
    pub fn import(source: &str) -> Result<Self, program::Problem> {
        Ok(Self {
            program: program::parse(source)?,
            next_id: source.lines().count() + 1,
        })
    }

    pub fn add_move(&mut self, direction: &str) {
        if self.program.main.len() >= STACK_CAPACITY {
            return;
        }
        let robot = self
            .program
            .board
            .iter()
            .find(|sprite| sprite.kind == Kind::Robot)
            .map_or("pico", |sprite| sprite.name.as_str())
            .to_owned();
        add_block(
            &mut self.program.main,
            &mut self.next_id,
            Instruction::Move(robot, symbol(direction)),
        );
    }

    fn for_each_instruction(&mut self, mut visit: impl FnMut(&mut Instruction)) {
        visit_stack(&mut self.program.main, &mut visit);
        for function in &mut self.program.functions {
            visit_stack(&mut function.body, &mut visit);
        }
    }

    fn rename_function(&mut self, index: usize, name: String) -> bool {
        if !program::binding(&name)
            || self
                .program
                .functions
                .iter()
                .any(|other| other.name == name)
        {
            return false;
        }
        let old = std::mem::replace(&mut self.program.functions[index].name, name.clone());
        self.for_each_instruction(|instruction| {
            if let Instruction::Call(target, _) = instruction
                && *target == old
            {
                *target = name.clone();
            }
        });
        true
    }

    pub fn rename_sprite(&mut self, index: usize, name: String) {
        let old = std::mem::replace(&mut self.program.board[index].name, name.clone());
        visit_stack(&mut self.program.main, &mut |op| {
            rename_inputs(op, &old, &name)
        });
        for function in &mut self.program.functions {
            if !function.parameters.contains(&old) {
                visit_stack(&mut function.body, &mut |op| rename_inputs(op, &old, &name));
            }
        }
    }

    fn add_parameter(&mut self, index: usize, role: ParamRole) {
        let suggested = role.name();
        let function = &self.program.functions[index];
        let name = next_name(suggested, |candidate| {
            function.parameters.iter().any(|param| param == candidate)
                || self
                    .program
                    .board
                    .iter()
                    .any(|sprite| sprite.name == candidate)
        });
        let function_name = function.name.clone();
        let argument = role.default_argument(&self.program);
        self.program.functions[index].parameters.push(name);
        self.for_each_instruction(|instruction| {
            if let Instruction::Call(target, args) = instruction
                && *target == function_name
            {
                args.push(argument.clone());
            }
        });
    }

    fn remove_parameter(&mut self, index: usize, parameter: usize) -> bool {
        let function = &mut self.program.functions[index];
        let name = function.parameters[parameter].clone();
        let mut used = false;
        visit_stack(&mut function.body, &mut |instruction| {
            used |= uses_input(instruction, &name);
        });
        if used {
            return false;
        }
        let function_name = function.name.clone();
        function.parameters.remove(parameter);
        self.for_each_instruction(|instruction| {
            if let Instruction::Call(target, args) = instruction
                && *target == function_name
                && parameter < args.len()
            {
                args.remove(parameter);
            }
        });
        true
    }

    fn remove_function(&mut self, index: usize) -> bool {
        let name = self.program.functions[index].name.clone();
        let mut used = false;
        for stack in std::iter::once(&self.program.main).chain(
            self.program
                .functions
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != index)
                .map(|(_, function)| &function.body),
        ) {
            used |= contains_call(stack, &name);
        }
        if used {
            return false;
        }
        self.program.functions.remove(index);
        true
    }

    pub fn preview(&self) -> Preview {
        let mut writer = Writer::default();
        for sprite in &self.program.board {
            writer.line(
                0,
                &program::sprite_code(&sprite.name, sprite.kind, sprite.at),
            );
        }
        for function in &self.program.functions {
            writer.line(0, "");
            writer.line(
                0,
                &format!("fn {}({})", function.name, function.parameters.join(", ")),
            );
            writer.stack(&function.body, 1);
            writer.line(0, "end");
        }
        if !self.program.main.is_empty() {
            writer.line(0, "");
            writer.stack(&self.program.main, 0);
        }
        writer.preview
    }
}

pub(super) fn next_name(base: &str, occupied: impl Fn(&str) -> bool) -> String {
    if !occupied(base) {
        return base.to_owned();
    }
    (2..)
        .map(|i| format!("{base}{i}"))
        .find(|name| !occupied(name))
        .expect("a free name")
}

fn visit_stack(body: &mut [Statement], visit: &mut impl FnMut(&mut Instruction)) {
    for block in body {
        visit(&mut block.instruction);
        match &mut block.instruction {
            Instruction::Repeat(_, body) => visit_stack(body, visit),
            Instruction::If(_, yes, no) => {
                visit_stack(yes, visit);
                visit_stack(no, visit);
            }
            _ => {}
        }
    }
}

fn contains_call(body: &[Statement], name: &str) -> bool {
    body.iter().any(|block| match &block.instruction {
        Instruction::Call(target, _) => target == name,
        Instruction::Repeat(_, body) => contains_call(body, name),
        Instruction::If(_, yes, no) => contains_call(yes, name) || contains_call(no, name),
        _ => false,
    })
}

fn contains_block(body: &[Statement], id: usize) -> bool {
    body.iter().any(|block| {
        block.id == id
            || match &block.instruction {
                Instruction::Repeat(_, body) => contains_block(body, id),
                Instruction::If(_, yes, no) => contains_block(yes, id) || contains_block(no, id),
                _ => false,
            }
    })
}

fn edit_inputs(op: &mut Instruction, mut visit: impl FnMut(&mut String)) {
    let mut arg = |expression: &mut Expression| {
        if let Expression::Symbol(name) = expression {
            visit(name);
        }
    };
    match op {
        Instruction::Move(receiver, direction)
        | Instruction::If(Condition::CanMove(receiver, direction), _, _) => {
            arg(direction);
            visit(receiver);
        }
        Instruction::Call(_, values) => values.iter_mut().for_each(arg),
        Instruction::Repeat(amount, _) => arg(amount),
        Instruction::If(Condition::OnGoal(receiver), _, _) => visit(receiver),
    }
}

fn rename_inputs(op: &mut Instruction, old: &str, name: &str) {
    edit_inputs(op, |input| {
        if input == old {
            *input = name.to_owned();
        }
    });
}

fn uses_input(op: &mut Instruction, name: &str) -> bool {
    let mut used = false;
    edit_inputs(op, |input| used |= input == name);
    used
}

#[derive(Default)]
pub struct Preview {
    pub code: String,
    pub block_lines: BTreeMap<usize, usize>,
}

#[derive(Default)]
struct Writer {
    preview: Preview,
    rows: usize,
}

impl Writer {
    fn line(&mut self, indent: usize, code: &str) {
        self.rows += 1;
        let _ = writeln!(self.preview.code, "{}{code}", "  ".repeat(indent));
    }

    fn stack(&mut self, blocks: &[Statement], indent: usize) {
        for block in blocks {
            self.preview.block_lines.insert(block.id, self.rows + 1);
            match &block.instruction {
                Instruction::Move(receiver, direction) => {
                    self.line(indent, &format!("{receiver}.move({})", direction.code()));
                }
                Instruction::Call(name, args) => {
                    let arguments = args
                        .iter()
                        .map(Expression::code)
                        .collect::<Vec<_>>()
                        .join(", ");
                    self.line(indent, &format!("{name}({arguments})"));
                }
                Instruction::Repeat(count, body) => {
                    self.line(indent, &format!("repeat {}", count.code()));
                    self.stack(body, indent + 1);
                    self.line(indent, "end");
                }
                Instruction::If(condition, yes, no) => {
                    let test = match condition {
                        Condition::CanMove(receiver, direction) => {
                            format!("{receiver}.can_move({})", direction.code())
                        }
                        Condition::OnGoal(receiver) => format!("{receiver}.on_goal()"),
                    };
                    self.line(indent, &format!("if {test}"));
                    self.stack(yes, indent + 1);
                    if !no.is_empty() {
                        self.line(indent, "else");
                        self.stack(no, indent + 1);
                    }
                    self.line(indent, "end");
                }
            }
        }
    }
}

fn symbol(value: &str) -> Expression {
    Expression::Symbol(value.to_owned())
}

#[derive(Clone, Copy)]
enum ParamRole {
    Sprite,
    Direction,
    Count,
}

impl ParamRole {
    fn name(self) -> &'static str {
        match self {
            Self::Sprite => "robot",
            Self::Direction => "muki",
            Self::Count => "kazu",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        [Self::Sprite, Self::Direction, Self::Count]
            .into_iter()
            .find(|role| {
                name.strip_prefix(role.name())
                    .is_some_and(|suffix| suffix.bytes().all(|digit| digit.is_ascii_digit()))
            })
    }

    fn label(self) -> &'static str {
        match self {
            Self::Sprite => "スプライト",
            Self::Direction => "むき",
            Self::Count => "かいすう",
        }
    }

    fn default_argument(self, program: &Program) -> Expression {
        match self {
            Self::Sprite => symbol(
                program
                    .board
                    .iter()
                    .find(|sprite| sprite.kind == Kind::Robot)
                    .map_or("pico", |sprite| sprite.name.as_str()),
            ),
            Self::Direction => symbol("right"),
            Self::Count => Expression::Number(3),
        }
    }
}

struct Choices {
    sprites: Vec<(String, Kind)>,
    params: Vec<String>,
    calls: Vec<(String, Vec<String>, Vec<Expression>)>,
}

impl Choices {
    fn new(program: &Program, function: Option<usize>) -> Self {
        Self {
            sprites: program
                .board
                .iter()
                .map(|sprite| (sprite.name.clone(), sprite.kind))
                .collect(),
            params: function
                .map(|index| program.functions[index].parameters.clone())
                .unwrap_or_default(),
            calls: program
                .functions
                .iter()
                .map(|function| {
                    (
                        function.name.clone(),
                        function.parameters.clone(),
                        function
                            .parameters
                            .iter()
                            .map(|param| {
                                ParamRole::from_name(param)
                                    .unwrap_or(ParamRole::Count)
                                    .default_argument(program)
                            })
                            .collect(),
                    )
                })
                .collect(),
        }
    }

    fn initial_receiver(&self, kind: Kind, independent: bool) -> String {
        if independent
            && let Some(name) = self
                .params
                .iter()
                .find(|name| matches!(ParamRole::from_name(name), Some(ParamRole::Sprite)))
        {
            return name.clone();
        }
        self.sprites
            .iter()
            .find(|(_, each)| *each == kind)
            .map(|(name, _)| name.clone())
            .unwrap_or_else(|| kind.prefix().to_owned())
    }

    fn args(&self, name: &str) -> Option<&[String]> {
        self.calls
            .iter()
            .find(|(target, _, _)| target == name)
            .map(|(_, params, _)| params.as_slice())
    }

    fn label(&self, value: &Expression) -> String {
        match value {
            Expression::Number(n) => format!("{n} かい"),
            Expression::Symbol(name) => {
                if let Some((label, _)) = DIRECTIONS.iter().find(|(_, code)| name == code) {
                    (*label).to_owned()
                } else if self.params.contains(name) {
                    format!("ひきすう {name}")
                } else {
                    name.clone()
                }
            }
        }
    }
}

#[derive(Default)]
pub struct Editor {
    function: Option<usize>,
    name_draft: String,
    feedback: Option<&'static str>,
}

impl Editor {
    pub fn debug_link(&mut self, ui: &mut Ui, workspace: &Workspace, active: usize) {
        let place = workspace
            .program
            .functions
            .iter()
            .position(|function| contains_block(&function.body, active));
        if self.function != place && ui.button("いまの ブロックを みる ▶").clicked() {
            self.select(place, workspace);
        }
    }

    fn select(&mut self, index: Option<usize>, workspace: &Workspace) {
        self.function = index;
        self.name_draft = index.map_or(String::new(), |index| {
            workspace.program.functions[index].name.clone()
        });
        self.feedback = None;
    }

    pub fn show(&mut self, ui: &mut Ui, work: &mut Workspace, active: Option<usize>) -> bool {
        let mut changed = false;
        let mut show_function = self.function;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    egui::Button::new("はじめの めいれい")
                        .min_size(Vec2::splat(44.0))
                        .selected(self.function.is_none()),
                )
                .clicked()
            {
                show_function = None;
            }
            let selected = self.function.map_or("関数を えらぶ", |index| {
                work.program.functions[index].name.as_str()
            });
            if !work.program.functions.is_empty() {
                egui::ComboBox::from_id_salt("choose-method")
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        for (index, function) in work.program.functions.iter().enumerate() {
                            ui.selectable_value(&mut show_function, Some(index), &function.name);
                        }
                    });
            }
            if work.program.functions.len() < 24
                && pill_button(ui, "＋ 関数を つくる", CALL).clicked()
            {
                let name = next_name("hakobu", |name| {
                    work.program.functions.iter().any(|item| item.name == name)
                });
                work.program.functions.push(Function {
                    name,
                    parameters: Vec::new(),
                    body: Vec::new(),
                });
                show_function = Some(work.program.functions.len() - 1);
                changed = true;
            }
        });
        if show_function != self.function {
            self.select(show_function, work);
        }
        if let Some(index) = self.function {
            changed |= self.function_header(ui, work, index);
        } else {
            ui.label(RichText::new("▶ じっこうすると うごく").color(MUTED));
        }
        let choices = Choices::new(&work.program, self.function);
        let stack = if let Some(index) = self.function {
            &mut work.program.functions[index].body
        } else {
            &mut work.program.main
        };
        changed |= render_stack(ui, stack, &choices, &mut work.next_id, active, 0);
        changed
    }

    fn function_header(&mut self, ui: &mut Ui, work: &mut Workspace, index: usize) -> bool {
        let mut changed = false;
        let mut remove = false;
        ui.horizontal_wrapped(|ui| {
            ui.label("関数の なまえ");
            ui.add(
                egui::TextEdit::singleline(&mut self.name_draft)
                    .desired_width(105.0)
                    .char_limit(24),
            );
            let candidate = self.name_draft.trim().to_owned();
            if candidate != work.program.functions[index].name
                && ui.button("なまえを かえる").clicked()
            {
                changed = work.rename_function(index, candidate);
                self.feedback = (!changed)
                    .then_some("えいじで はじまる、ほかと かぶらない なまえを つけよう。");
            }
            remove = ui.button("この 関数を けす").clicked();
        });
        if remove {
            if work.remove_function(index) {
                self.select(None, work);
                return true;
            }
            self.feedback = Some("この 関数を よびだす ブロックを さきに なおそう。");
        }
        let mut removed_parameter = None;
        if !work.program.functions[index].parameters.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.strong("ひきすう");
                for (position, param) in work.program.functions[index].parameters.iter().enumerate()
                {
                    if ui
                        .button(format!("{param} ×"))
                        .on_hover_text("この ひきすうを けす")
                        .clicked()
                    {
                        removed_parameter = Some(position);
                    }
                }
            });
        }
        if let Some(position) = removed_parameter {
            let removed = work.remove_parameter(index, position);
            changed |= removed;
            self.feedback =
                (!removed).then_some("この ひきすうを つかう ブロックを さきに なおそう。");
        }
        if work.program.functions[index].parameters.len() < 8 {
            ui.horizontal_wrapped(|ui| {
                for role in [ParamRole::Sprite, ParamRole::Direction, ParamRole::Count] {
                    if ui
                        .add(
                            egui::Button::new(format!("＋ {}", role.label()))
                                .min_size(Vec2::splat(44.0)),
                        )
                        .clicked()
                    {
                        work.add_parameter(index, role);
                        self.feedback = None;
                        changed = true;
                    }
                }
            });
        }
        if let Some(message) = self.feedback {
            ui.colored_label(ACTIVE, message);
        }
        changed
    }
}

fn add_block(stack: &mut Vec<Statement>, next: &mut usize, instruction: Instruction) {
    stack.push(Statement {
        id: *next,
        instruction,
    });
    *next += 1;
}

const STACK_CAPACITY: usize = 64;

fn palette(
    ui: &mut Ui,
    stack: &mut Vec<Statement>,
    choices: &Choices,
    next: &mut usize,
    depth: usize,
) -> bool {
    let before = stack.len();
    if before >= STACK_CAPACITY {
        ui.colored_label(MUTED, "ここは ブロックが いっぱいだよ。");
        return false;
    }
    ui.horizontal_wrapped(|ui| {
        if pill_button(ui, "＋ うごく", MOVE).clicked() {
            add_block(
                stack,
                next,
                Instruction::Move(choices.initial_receiver(Kind::Robot, true), symbol("right")),
            );
        }
        if let Some((name, _, args)) = choices.calls.first()
            && pill_button(ui, "＋ 関数を よぶ", CALL).clicked()
        {
            add_block(stack, next, Instruction::Call(name.clone(), args.clone()));
        }
        if depth < MAX_NESTING {
            if pill_button(ui, "＋ くりかえす", REPEAT).clicked() {
                add_block(
                    stack,
                    next,
                    Instruction::Repeat(Expression::Number(3), Vec::new()),
                );
            }
            if pill_button(ui, "＋ もし", TEST).clicked() {
                add_block(
                    stack,
                    next,
                    Instruction::If(
                        Condition::OnGoal(choices.initial_receiver(Kind::Ball, false)),
                        Vec::new(),
                        Vec::new(),
                    ),
                );
            }
        }
    });
    stack.len() != before
}

#[derive(Clone, Copy)]
enum StackChange {
    Earlier(usize),
    Later(usize),
    Remove(usize),
}

fn render_stack(
    ui: &mut Ui,
    stack: &mut Vec<Statement>,
    choices: &Choices,
    next: &mut usize,
    active: Option<usize>,
    depth: usize,
) -> bool {
    let mut changed = palette(ui, stack, choices, next, depth);
    let mut action = None;
    let count = stack.len();
    for (index, block) in stack.iter_mut().enumerate() {
        let id = block.id;
        ui.push_id(id, |ui| {
            let (name, color) = match block.instruction {
                Instruction::Move(..) => ("うごく", MOVE),
                Instruction::Call(..) => ("関数を よぶ", CALL),
                Instruction::Repeat(..) => ("くりかえす", REPEAT),
                Instruction::If(..) => ("もし", TEST),
            };
            egui::Frame::new()
                .inner_margin(egui::Margin::same(7))
                .corner_radius(9.0)
                .fill(color)
                .stroke(if active == Some(id) {
                    Stroke::new(3.0, ACTIVE)
                } else {
                    Stroke::NONE
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        number_badge(ui, index + 1, Color32::from_black_alpha(130));
                        ui.label(RichText::new(name).strong().color(INK));
                        if active == Some(id) {
                            ui.colored_label(ACTIVE, "▶");
                        }
                        if ui
                            .add_enabled(
                                index > 0,
                                egui::Button::new("↑").min_size(Vec2::splat(32.0)),
                            )
                            .on_hover_text("ひとつ うえ")
                            .clicked()
                        {
                            action = Some(StackChange::Earlier(index));
                        }
                        if ui
                            .add_enabled(
                                index + 1 < count,
                                egui::Button::new("↓").min_size(Vec2::splat(32.0)),
                            )
                            .on_hover_text("ひとつ した")
                            .clicked()
                        {
                            action = Some(StackChange::Later(index));
                        }
                        if ui
                            .add(egui::Button::new("×").min_size(Vec2::splat(32.0)))
                            .on_hover_text("この ブロックを けす")
                            .clicked()
                        {
                            action = Some(StackChange::Remove(index));
                        }
                    });
                    changed |= edit_block(ui, block, choices, next, active, depth);
                });
        });
    }
    match action {
        Some(StackChange::Earlier(i)) => stack.swap(i - 1, i),
        Some(StackChange::Later(i)) => stack.swap(i, i + 1),
        Some(StackChange::Remove(i)) => {
            stack.remove(i);
        }
        None => {}
    }
    changed || action.is_some()
}

fn child_stack(
    ui: &mut Ui,
    label: &'static str,
    stack: &mut Vec<Statement>,
    choices: &Choices,
    next: &mut usize,
    active: Option<usize>,
    depth: usize,
) -> bool {
    ui.indent(label, |ui| {
        ui.strong(label);
        render_stack(ui, stack, choices, next, active, depth + 1)
    })
    .inner
}

fn edit_block(
    ui: &mut Ui,
    block: &mut Statement,
    choices: &Choices,
    next: &mut usize,
    active: Option<usize>,
    depth: usize,
) -> bool {
    match &mut block.instruction {
        Instruction::Move(receiver, direction) => {
            ui.horizontal_wrapped(|ui| {
                let mut changed = receiver_combo(ui, receiver, choices, Kind::Robot);
                changed |= value_combo(ui, "direction", direction, choices, ValueChoice::Direction);
                changed
            })
            .inner
        }
        Instruction::Call(name, args) => {
            let mut choice = None;
            egui::ComboBox::from_id_salt("call")
                .selected_text(name.as_str())
                .show_ui(ui, |ui| {
                    for (candidate, _, defaults) in &choices.calls {
                        if ui.selectable_label(candidate == name, candidate).clicked()
                            && candidate != name
                        {
                            choice = Some((candidate.clone(), defaults.clone()));
                        }
                    }
                });
            let mut changed = false;
            if let Some((target, values)) = choice {
                *name = target;
                *args = values;
                changed = true;
            }
            let params = choices.args(name).unwrap_or_default();
            if let Some((_, _, defaults)) =
                choices.calls.iter().find(|(target, _, _)| target == name)
                && args.len() != defaults.len()
                && ui.button("ひきすうを そろえる").clicked()
            {
                args.truncate(defaults.len());
                args.extend(defaults.iter().skip(args.len()).cloned());
                changed = true;
            }
            ui.horizontal_wrapped(|ui| {
                for (index, argument) in args.iter_mut().enumerate() {
                    let parameter = params.get(index).map_or("ひきすう", String::as_str);
                    ui.label(parameter);
                    let kind = match ParamRole::from_name(parameter) {
                        Some(ParamRole::Direction) => ValueChoice::Direction,
                        Some(ParamRole::Count) => ValueChoice::Count,
                        Some(ParamRole::Sprite) => ValueChoice::Sprite,
                        None => ValueChoice::Any,
                    };
                    changed |= value_combo(ui, ("arg", index), argument, choices, kind);
                }
            });
            changed
        }
        Instruction::Repeat(amount, body) => {
            let changed = ui
                .horizontal_wrapped(|ui| {
                    ui.label("なんかい");
                    value_combo(ui, "amount", amount, choices, ValueChoice::Count)
                })
                .inner;
            changed | child_stack(ui, "くりかえす 中", body, choices, next, active, depth)
        }
        Instruction::If(condition, yes, no) => {
            let mut changed = ui
                .horizontal_wrapped(|ui| {
                    let mut checks_goal = matches!(condition, Condition::OnGoal(_));
                    let prior = checks_goal;
                    egui::ComboBox::from_id_salt("condition")
                        .selected_text(if checks_goal {
                            "玉が ゴールに いる"
                        } else {
                            "すすめる"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut checks_goal, true, "玉が ゴールに いる");
                            ui.selectable_value(&mut checks_goal, false, "すすめる");
                        });
                    if checks_goal != prior {
                        *condition = if checks_goal {
                            Condition::OnGoal(choices.initial_receiver(Kind::Ball, false))
                        } else {
                            Condition::CanMove(
                                choices.initial_receiver(Kind::Robot, true),
                                symbol("right"),
                            )
                        };
                    }
                    let changed = match condition {
                        Condition::OnGoal(name) => receiver_combo(ui, name, choices, Kind::Ball),
                        Condition::CanMove(name, direction) => {
                            receiver_combo(ui, name, choices, Kind::Robot)
                                | value_combo(
                                    ui,
                                    "direction",
                                    direction,
                                    choices,
                                    ValueChoice::Direction,
                                )
                        }
                    };
                    changed || prior != checks_goal
                })
                .inner;
            changed |= child_stack(ui, "あてはまる とき", yes, choices, next, active, depth);
            changed |= egui::CollapsingHeader::new("ちがう とき")
                .default_open(!no.is_empty())
                .show(ui, |ui| {
                    render_stack(ui, no, choices, next, active, depth + 1)
                })
                .body_returned
                .unwrap_or(false);
            changed
        }
    }
}

fn receiver_combo(ui: &mut Ui, name: &mut String, choices: &Choices, kind: Kind) -> bool {
    let mut value = symbol(name);
    let changed = value_combo(
        ui,
        "receiver",
        &mut value,
        choices,
        ValueChoice::Receiver(kind),
    );
    if let Expression::Symbol(value) = value
        && changed
    {
        *name = value;
    }
    changed
}

#[derive(Clone, Copy)]
enum ValueChoice {
    Direction,
    Count,
    Sprite,
    Receiver(Kind),
    Any,
}

impl ValueChoice {
    fn accepts_parameter(self, name: &str) -> bool {
        match (self, ParamRole::from_name(name)) {
            (Self::Any, _) | (_, None) => true,
            (Self::Direction, Some(ParamRole::Direction))
            | (Self::Count, Some(ParamRole::Count))
            | (Self::Sprite | Self::Receiver(_), Some(ParamRole::Sprite)) => true,
            _ => false,
        }
    }
}

fn value_combo(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    value: &mut Expression,
    choices: &Choices,
    kind: ValueChoice,
) -> bool {
    let before = value.clone();
    egui::ComboBox::from_id_salt(id)
        .height(250.0)
        .selected_text(choices.label(value))
        .show_ui(ui, |ui| {
            for parameter in choices
                .params
                .iter()
                .filter(|name| kind.accepts_parameter(name))
            {
                ui.selectable_value(value, symbol(parameter), format!("ひきすう {parameter}"));
            }
            if matches!(kind, ValueChoice::Direction | ValueChoice::Any) {
                for (name, code) in DIRECTIONS {
                    ui.selectable_value(value, symbol(code), name);
                }
            }
            if matches!(kind, ValueChoice::Count | ValueChoice::Any) {
                for count in 0..=20 {
                    ui.selectable_value(value, Expression::Number(count), format!("{count} かい"));
                }
            }
            if matches!(
                kind,
                ValueChoice::Any | ValueChoice::Sprite | ValueChoice::Receiver(_)
            ) {
                for (name, object) in &choices.sprites {
                    if !matches!(kind, ValueChoice::Receiver(expected) if *object != expected) {
                        ui.selectable_value(
                            value,
                            symbol(name),
                            format!("{name}（{}）", object.label()),
                        );
                    }
                }
            }
        });
    *value != before
}
