use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const WIDTH: i16 = 7;
pub const HEIGHT: i16 = 6;
pub const SOURCE_LIMIT: usize = 12_000;
const ACTION_LIMIT: usize = 512;
const STACK_LIMIT: usize = 16;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Point {
    pub x: i16,
    pub y: i16,
}

impl Point {
    pub const fn new(x: i16, y: i16) -> Self {
        Self { x, y }
    }

    fn on_board(self) -> bool {
        (1..=WIDTH).contains(&self.x) && (1..=HEIGHT).contains(&self.y)
    }

    fn next(self, direction: Direction) -> Self {
        let (dx, dy) = match direction {
            Direction::Right => (1, 0),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Up => (0, -1),
        };
        Self::new(self.x + dx, self.y + dy)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Kind {
    Robot,
    Ball,
    Wall,
    Goal,
}

impl Kind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Robot => "Robot",
            Self::Ball => "Ball",
            Self::Wall => "Wall",
            Self::Goal => "Goal",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Robot => "ピコ",
            Self::Ball => "玉",
            Self::Wall => "かべ",
            Self::Goal => "ゴール",
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            Self::Robot => "pico",
            Self::Ball => "tama",
            Self::Wall => "wall",
            Self::Goal => "goal",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Sprite {
    pub name: String,
    pub kind: Kind,
    pub at: Point,
}

pub fn sprite_code(name: &str, kind: Kind, at: Point) -> String {
    format!("sprite {name} = {}({}, {})", kind.code(), at.x, at.y)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problem {
    pub line: usize,
    pub message: String,
}

impl Problem {
    fn at(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

type CodeResult<T> = Result<T, Problem>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Direction {
    Right,
    Down,
    Left,
    Up,
}

impl Direction {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "right" => Some(Self::Right),
            "down" => Some(Self::Down),
            "left" => Some(Self::Left),
            "up" => Some(Self::Up),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Value {
    Count(u16),
    Direction(Direction),
    Sprite(usize),
}

#[derive(Clone, Copy)]
struct SourceLine<'a> {
    n: usize,
    text: &'a str,
}

impl<'a> SourceLine<'a> {
    fn content(n: usize, raw: &'a str) -> Self {
        Self {
            n,
            text: raw.split('#').next().unwrap_or_default().trim(),
        }
    }

    fn error(self, message: &str) -> Problem {
        Problem::at(self.n, message)
    }
}

fn identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

pub(super) fn binding(name: &str) -> bool {
    identifier(name)
        && Direction::parse(name).is_none()
        && !matches!(name, "sprite" | "fn" | "repeat" | "if" | "else" | "end")
}

fn name_and_args<'a>(line: SourceLine<'a>, text: &'a str) -> CodeResult<(&'a str, Vec<&'a str>)> {
    let (name, tail) = text
        .split_once('(')
        .ok_or_else(|| line.error("かっこ（ ）を つけよう。"))?;
    let args = tail
        .strip_suffix(')')
        .ok_or_else(|| line.error("さいごの ) を たしかめよう。"))?
        .trim();
    let args = if args.is_empty() {
        Vec::new()
    } else {
        args.split(',').map(str::trim).collect()
    };
    if args.iter().any(|arg| arg.is_empty()) {
        return Err(line.error("カンマの まえと あとに、ひきすうを かこう。"));
    }
    Ok((name.trim(), args))
}

pub fn objects(source: &str) -> CodeResult<Vec<Sprite>> {
    if source.len() > SOURCE_LIMIT {
        return Err(Problem::at(
            0,
            "コードが ながすぎるよ。つかっていない 行を へらそう。",
        ));
    }
    let mut board: Vec<Sprite> = Vec::new();
    for (i, raw) in source.lines().enumerate() {
        let line = SourceLine::content(i + 1, raw);
        let Some(definition) = line.text.strip_prefix("sprite ") else {
            continue;
        };
        let (name, rest) = definition
            .split_once('=')
            .ok_or_else(|| line.error("sprite なまえ = Robot(1, 2) の かたちで かこう。"))?;
        let name = name.trim();
        if !binding(name) {
            return Err(line.error("スプライトの なまえは、えいじか _ で はじめよう。"));
        }
        let (type_name, args) = name_and_args(line, rest.trim())?;
        let kind = match type_name {
            "Robot" => Kind::Robot,
            "Ball" => Kind::Ball,
            "Wall" => Kind::Wall,
            "Goal" => Kind::Goal,
            _ => return Err(line.error("Robot、Ball、Wall、Goal の どれかを かこう。")),
        };
        let [x, y] = args.as_slice() else {
            return Err(line.error("よこ x と たて y を 2つ かこう。"));
        };
        let point = Point::new(
            x.parse()
                .map_err(|_| line.error("x は せいすうで かこう。"))?,
            y.parse()
                .map_err(|_| line.error("y は せいすうで かこう。"))?,
        );
        if board.iter().any(|sprite| sprite.name == name) {
            return Err(line.error("おなじ なまえの スプライトが あるよ。"));
        }
        check_placement(&board, None, kind, point).map_err(|message| line.error(message))?;
        board.push(Sprite {
            name: name.to_owned(),
            kind,
            at: point,
        });
    }
    Ok(board)
}

pub(super) fn check_placement(
    board: &[Sprite],
    moving: Option<usize>,
    kind: Kind,
    point: Point,
) -> Result<(), &'static str> {
    if !point.on_board() {
        return Err("x は 1〜7、y は 1〜6 の マスを えらぼう。");
    }
    for (index, sprite) in board.iter().enumerate() {
        if moving == Some(index) {
            continue;
        }
        if kind == Kind::Robot && sprite.kind == Kind::Robot {
            return Err("ピコは 1つ だけ おこう。");
        }
        if sprite.at == point
            && !matches!(
                (kind, sprite.kind),
                (Kind::Goal, Kind::Robot | Kind::Ball) | (Kind::Robot | Kind::Ball, Kind::Goal)
            )
        {
            return Err("そのマスには、かさねられない スプライトが あるよ。");
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Expression {
    Number(u16),
    Symbol(String),
}

impl Expression {
    pub fn code(&self) -> String {
        match self {
            Self::Number(number) => number.to_string(),
            Self::Symbol(symbol) => symbol.clone(),
        }
    }

    fn parse(line: SourceLine<'_>, text: &str) -> CodeResult<Self> {
        if let Ok(number) = text.parse::<u16>() {
            Ok(Self::Number(number))
        } else if identifier(text) {
            Ok(Self::Symbol(text.to_owned()))
        } else {
            Err(line.error("ひきすうには、なまえか 0いじょうの せいすうを かこう。"))
        }
    }
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Condition {
    CanMove(String, Expression),
    OnGoal(String),
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Instruction {
    Move(String, Expression),
    Call(String, Vec<Expression>),
    Repeat(Expression, Vec<Statement>),
    If(Condition, Vec<Statement>, Vec<Statement>),
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Statement {
    /// The parsed line number, kept as a stable block ID while editing.
    pub id: usize,
    pub instruction: Instruction,
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Function {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Vec<Statement>,
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub(super) struct Program {
    pub board: Vec<Sprite>,
    pub functions: Vec<Function>,
    pub main: Vec<Statement>,
}

pub(super) fn parse(source: &str) -> CodeResult<Program> {
    Parser::program(source)
}

struct Parser<'a> {
    lines: std::vec::IntoIter<SourceLine<'a>>,
}

impl<'a> Parser<'a> {
    fn program(source: &'a str) -> CodeResult<Program> {
        let board = objects(source)?;
        let lines: Vec<_> = source
            .lines()
            .enumerate()
            .map(|(index, raw)| SourceLine::content(index + 1, raw))
            .filter(|line| !line.text.is_empty())
            .collect();
        let mut parser = Self {
            lines: lines.into_iter(),
        };
        let mut result = Program {
            board,
            functions: Vec::new(),
            main: Vec::new(),
        };
        while let Some(line) = parser.lines.next() {
            if line.text.starts_with("sprite ") {
                continue;
            }
            if let Some(signature) = line.text.strip_prefix("fn ") {
                let (name, parameters) = name_and_args(line, signature)?;
                if !binding(name) || parameters.iter().any(|name| !binding(name)) {
                    return Err(line.error("かんすうと ひきすうに、えいじの なまえを つけよう。"));
                }
                if parameters.iter().collect::<BTreeSet<_>>().len() != parameters.len() {
                    return Err(line.error("ひきすうの なまえが かさなって いるよ。"));
                }
                let (body, _) = parser.block(line, 1, false)?;
                if result
                    .functions
                    .iter()
                    .any(|function| function.name == name)
                {
                    return Err(line.error("おなじ なまえの かんすうが あるよ。"));
                }
                result.functions.push(Function {
                    name: name.to_owned(),
                    parameters: parameters.into_iter().map(str::to_owned).collect(),
                    body,
                });
            } else {
                result.main.push(parser.statement(line, 0)?);
            }
        }
        Ok(result)
    }

    fn block(
        &mut self,
        start: SourceLine<'a>,
        depth: usize,
        allows_else: bool,
    ) -> CodeResult<(Vec<Statement>, bool)> {
        if depth > STACK_LIMIT {
            return Err(start.error("ブロックの なかに ブロックが おおすぎるよ。"));
        }
        let mut statements = Vec::new();
        while let Some(line) = self.lines.next() {
            match line.text {
                "end" => return Ok((statements, false)),
                "else" if allows_else => return Ok((statements, true)),
                _ => statements.push(self.statement(line, depth)?),
            }
        }
        Err(start.error("この ブロックに end が ひつようだよ。"))
    }

    fn statement(&mut self, line: SourceLine<'a>, depth: usize) -> CodeResult<Statement> {
        let instruction = if let Some(count) = line.text.strip_prefix("repeat ") {
            let value = Expression::parse(line, count.trim())?;
            let (body, _) = self.block(line, depth + 1, false)?;
            Instruction::Repeat(value, body)
        } else if let Some(test) = line.text.strip_prefix("if ") {
            let (target, args) = name_and_args(line, test.trim())?;
            let (owner, method) = target
                .split_once('.')
                .ok_or_else(|| line.error("if pico.can_move(right) の かたちで かこう。"))?;
            if !identifier(owner) {
                return Err(line.error(" . の まえに スプライトの なまえを かこう。"));
            }
            let condition = match (method, args.as_slice()) {
                ("can_move", [arg]) => {
                    Condition::CanMove(owner.to_owned(), Expression::parse(line, arg)?)
                }
                ("on_goal", []) => Condition::OnGoal(owner.to_owned()),
                _ => return Err(line.error("if では can_move(むき) か on_goal() が つかえるよ。")),
            };
            let (yes, has_else) = self.block(line, depth + 1, true)?;
            let no = if has_else {
                self.block(line, depth + 1, false)?.0
            } else {
                Vec::new()
            };
            Instruction::If(condition, yes, no)
        } else {
            let (target, args) = name_and_args(line, line.text)?;
            match target.split_once('.') {
                Some((owner, "move")) if identifier(owner) => {
                    let [arg] = args.as_slice() else {
                        return Err(line.error("move には むきを 1つ かこう。"));
                    };
                    Instruction::Move(owner.to_owned(), Expression::parse(line, arg)?)
                }
                Some(_) => {
                    return Err(line.error("うごく めいれいは pico.move(right) の かたちだよ。"));
                }
                None if binding(target) => {
                    let args = args
                        .into_iter()
                        .map(|arg| Expression::parse(line, arg))
                        .collect::<CodeResult<_>>()?;
                    Instruction::Call(target.to_owned(), args)
                }
                _ => return Err(line.error("めいれいや かんすうの なまえを たしかめよう。")),
            }
        };
        Ok(Statement {
            id: line.n,
            instruction,
        })
    }
}

#[derive(Clone)]
pub struct Trace {
    pub line: usize,
    pub positions: Vec<Point>,
    pub message: &'static str,
}

pub struct Playback {
    pub frames: Vec<Trace>,
    pub problem: Option<Problem>,
    pub won: bool,
    pub reused_function: bool,
    pub tested_condition: bool,
}

struct ActiveCall<'a> {
    name: &'a str,
    directions: u8,
}

struct Machine<'a> {
    program: &'a Program,
    positions: Vec<Point>,
    goals: Vec<Point>,
    frames: Vec<Trace>,
    pushes: usize,
    tested_condition: bool,
    active_calls: Vec<ActiveCall<'a>>,
    pushes_by_function: BTreeMap<&'a str, u8>,
}

type Scope<'a> = BTreeMap<&'a str, Value>;

impl<'a> Machine<'a> {
    fn capture(&mut self, line: usize, message: &'static str) -> CodeResult<()> {
        if self.frames.len() >= ACTION_LIMIT {
            return Err(Problem::at(
                line,
                "めいれいを つかいすぎたよ。くりかえしや よびだしを たしかめよう。",
            ));
        }
        self.frames.push(Trace {
            line,
            positions: self.positions.clone(),
            message,
        });
        Ok(())
    }

    fn symbol(&self, name: &str, scope: &Scope<'_>, line: usize) -> CodeResult<Value> {
        scope
            .get(name)
            .copied()
            .or_else(|| Direction::parse(name).map(Value::Direction))
            .or_else(|| {
                self.program
                    .board
                    .iter()
                    .position(|sprite| sprite.name == name)
                    .map(Value::Sprite)
            })
            .ok_or_else(|| Problem::at(line, format!("「{name}」という なまえが みつからないよ。")))
    }

    fn value(&self, expr: &Expression, scope: &Scope<'_>, line: usize) -> CodeResult<Value> {
        match expr {
            Expression::Number(value) => Ok(Value::Count(*value)),
            Expression::Symbol(name) => self.symbol(name, scope, line),
        }
    }

    fn sprite(
        &self,
        name: &str,
        scope: &Scope<'_>,
        expected: Kind,
        line: usize,
    ) -> CodeResult<usize> {
        match self.symbol(name, scope, line)? {
            Value::Sprite(index) if self.program.board[index].kind == expected => Ok(index),
            _ => Err(Problem::at(
                line,
                format!(
                    "その どうさは {} の スプライトに つかうよ。",
                    expected.code()
                ),
            )),
        }
    }

    fn direction(
        &self,
        expr: &Expression,
        scope: &Scope<'_>,
        line: usize,
    ) -> CodeResult<Direction> {
        match self.value(expr, scope, line)? {
            Value::Direction(direction) => Ok(direction),
            _ => Err(Problem::at(
                line,
                "ここには right、down、left、up の むきが ひつようだよ。",
            )),
        }
    }

    fn obstacle_at(&self, point: Point) -> Option<usize> {
        self.program
            .board
            .iter()
            .zip(&self.positions)
            .position(|(sprite, &at)| sprite.kind != Kind::Goal && at == point)
    }

    fn movement(
        &self,
        index: usize,
        direction: Direction,
    ) -> Option<(Point, Option<(usize, Point)>)> {
        let next = self.positions[index].next(direction);
        if !next.on_board() {
            return None;
        }
        let Some(occupant) = self.obstacle_at(next) else {
            return Some((next, None));
        };
        if self.program.board[occupant].kind != Kind::Ball {
            return None;
        }
        let after = next.next(direction);
        (after.on_board() && self.obstacle_at(after).is_none())
            .then_some((next, Some((occupant, after))))
    }

    fn execute(&mut self, statements: &'a [Statement], scope: &Scope<'a>) -> CodeResult<()> {
        for stmt in statements {
            let line = stmt.id;
            match &stmt.instruction {
                Instruction::Move(name, facing) => {
                    let target = self.sprite(name, scope, Kind::Robot, line)?;
                    let dir = self.direction(facing, scope, line)?;
                    let (next, ball) = self.movement(target, dir).ok_or_else(|| {
                        Problem::at(
                            line,
                            "ここは すすめないよ。かべや 玉の さきの マスを みよう。",
                        )
                    })?;
                    self.positions[target] = next;
                    let message = if let Some((index, after)) = ball {
                        self.positions[index] = after;
                        self.pushes += 1;
                        for call in &self.active_calls {
                            let bit = 1 << dir as u8;
                            if call.directions & bit != 0 {
                                *self.pushes_by_function.entry(call.name).or_default() |= bit;
                            }
                        }
                        if self.goals.contains(&after) {
                            "玉が ゴールに のった！"
                        } else {
                            "玉を 1マス おした"
                        }
                    } else {
                        "ピコが 1マス すすんだ"
                    };
                    self.capture(line, message)?;
                }
                Instruction::Call(name, args) => {
                    let function = self.program.functions.iter().find(|function| function.name == *name).ok_or_else(|| {
                        Problem::at(line, format!("「{name}」の 関数が ないよ。関数を つくるか、よびだす 関数を えらびなおそう。"))
                    })?;
                    if function.parameters.len() != args.len() {
                        return Err(Problem::at(
                            line,
                            format!(
                                "{name} の ひきすうは {}こ だよ。",
                                function.parameters.len()
                            ),
                        ));
                    }
                    if self.active_calls.len() == STACK_LIMIT {
                        return Err(Problem::at(line, "かんすうの よびだしが ふかすぎるよ。"));
                    }
                    let values: Vec<_> = args
                        .iter()
                        .map(|arg| self.value(arg, scope, line))
                        .collect::<CodeResult<_>>()?;
                    let directions = values.iter().fold(0, |bits, value| match value {
                        Value::Direction(dir) => bits | (1 << *dir as u8),
                        _ => bits,
                    });
                    let locals = function
                        .parameters
                        .iter()
                        .map(String::as_str)
                        .zip(values)
                        .collect();
                    self.capture(line, "かんすうを よびだした")?;
                    self.active_calls.push(ActiveCall { name, directions });
                    self.execute(&function.body, &locals)?;
                    self.active_calls.pop();
                }
                Instruction::Repeat(amount, body) => {
                    let Value::Count(count @ 0..=20) = self.value(amount, scope, line)? else {
                        return Err(Problem::at(line, "repeat の かいすうは 0〜20 だよ。"));
                    };
                    self.capture(line, "くりかえしを はじめた")?;
                    for _ in 0..count {
                        self.execute(body, scope)?;
                    }
                }
                Instruction::If(condition, yes, no) => {
                    let test = match condition {
                        Condition::CanMove(name, direction) => {
                            let index = self.sprite(name, scope, Kind::Robot, line)?;
                            self.movement(index, self.direction(direction, scope, line)?)
                                .is_some()
                        }
                        Condition::OnGoal(name) => {
                            let index = self.sprite(name, scope, Kind::Ball, line)?;
                            self.goals.contains(&self.positions[index])
                        }
                    };
                    self.capture(
                        line,
                        if test {
                            "じょうけんに あっている"
                        } else {
                            "じょうけんに あっていない"
                        },
                    )?;
                    let pushes_before = self.pushes;
                    self.execute(if test { yes } else { no }, scope)?;
                    self.tested_condition |= self.pushes > pushes_before;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub fn run(source: &str) -> CodeResult<Playback> {
    let program = parse(source)?;
    run_program(&program)
}

pub(super) fn run_program(program: &Program) -> CodeResult<Playback> {
    if !program
        .board
        .iter()
        .any(|sprite| sprite.kind == Kind::Robot)
    {
        return Err(Problem::at(0, "ボードに ピコ（Robot）を おこう。"));
    }
    let goals: Vec<_> = program
        .board
        .iter()
        .filter(|sprite| sprite.kind == Kind::Goal)
        .map(|sprite| sprite.at)
        .collect();
    let balls: Vec<_> = program
        .board
        .iter()
        .enumerate()
        .filter(|(_, sprite)| sprite.kind == Kind::Ball)
        .map(|(index, _)| index)
        .collect();
    if balls.is_empty() || goals.len() != balls.len() {
        return Err(Problem::at(
            0,
            "玉と ゴールを おなじ かずだけ、1こ いじょう おこう。",
        ));
    }
    let positions = program.board.iter().map(|sprite| sprite.at).collect();
    let mut machine = Machine {
        program,
        positions,
        goals,
        frames: Vec::new(),
        pushes: 0,
        tested_condition: false,
        active_calls: Vec::new(),
        pushes_by_function: BTreeMap::new(),
    };
    machine.capture(0, "スタート")?;
    let problem = machine.execute(&program.main, &Scope::new()).err();
    let won = problem.is_none()
        && machine.pushes > 0
        && balls
            .iter()
            .all(|&index| machine.goals.contains(&machine.positions[index]));
    Ok(Playback {
        frames: machine.frames,
        problem,
        won,
        tested_condition: machine.tested_condition,
        reused_function: machine
            .pushes_by_function
            .values()
            .any(|bits| bits.count_ones() >= 2),
    })
}
