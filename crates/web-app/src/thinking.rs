use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{
    RowAction, program_row, section_title,
    INK, MUTED, PicoMood, card_frame, draw_pico_avatar, draw_pico_guide, pill_button,
};
use eframe::egui::{self, Color32, Ui};
use std::collections::{HashSet, VecDeque};

type Cell = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Right,
    Down,
    Left,
    Up,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Right, Self::Down, Self::Left, Self::Up];

    fn label(self) -> &'static str {
        match self {
            Self::Right => "みぎ",
            Self::Down => "した",
            Self::Left => "ひだり",
            Self::Up => "うえ",
        }
    }

    fn arrow(self) -> &'static str {
        match self {
            Self::Right => "→",
            Self::Down => "↓",
            Self::Left => "←",
            Self::Up => "↑",
        }
    }

    fn delta(self) -> egui::Vec2 {
        match self {
            Self::Right => egui::vec2(1.0, 0.0),
            Self::Down => egui::vec2(0.0, 1.0),
            Self::Left => egui::vec2(-1.0, 0.0),
            Self::Up => egui::vec2(0.0, -1.0),
        }
    }

    fn neighbor(self, (x, y): Cell, size: usize) -> Option<Cell> {
        match self {
            Self::Right if x + 1 < size => Some((x + 1, y)),
            Self::Down if y + 1 < size => Some((x, y + 1)),
            Self::Left if x > 0 => Some((x - 1, y)),
            Self::Up if y > 0 => Some((x, y - 1)),
            _ => None,
        }
    }
}

/// S スタート、G ゴール、K カギ、# かべ。どのコースも いちばん みじかい みちは 1つだけ
const MAZES: [&[&str]; 12] = [
    &["..G..", "###.#", ".....", "#.#.#", "..S.."],
    &["..#..", "#S##.", ".....", "#.##.", "G..K."],
    &[".#.#.", "...K.", ".#.#G", ".....", ".#.#S"],
    &[".S...", ".#.##", ".....", ".#G##", "K...."],
    &[".#.#.G", ".....#", ".#.#..", "..#..#", "S#.#..", ".....#"],
    &["......", "#.#.#.", ".G.##.", "#.#..K", "...S#.", "#.#..."],
    &["#.....", "GK#.#.", ".##.#.", "......", "###.#.", "....S."],
    &["...#.#", ".#.K..", ".G.#.#", ".##...", ".S..#.", ".#.#.."],
    &["..S.G.", ".##.#.", "......", "##.#.#", "..K...", ".#.#.#"],
    &[".#.G..", "...#.#", "#.#..S", "K...#.", ".#.##.", "..###."],
    &["#.....", "..##K#", "#.....", "G.#.##", "#.#.#.", "....S."],
    &["###...", "####.#", "##....", "##.##K", "#S.G#.", "..#..."],
];

/// 近い みちは 曲がる ところが 多くて、めいれいが たりなくなる コース
const REPEAT_MAZES: [&[&str]; 12] = [
    &["...#...", ".#...#.", "#..#.G.", "S.#.#.#", ".#.....", ".##.#.#", "......."],
    &["......#", ".#.##..", "....#.#", ".##...#", "....#S.", "G##..##", "...#..#"],
    &["##..##.", "##.##..", "#...#.#", ".G#....", ".##.#S#", ".......", "#.#.#.#"],
    &["#...S..", "..#.#.#", "#......", "..##.#.", "#.#G...", "....#.#", "#.#.#.."],
    &[".#.###.", "..S.##.", ".##..#.", ".#.#...", ".....#.", ".##G#.#", "......."],
    &[".#.....", "..##.#.", "#..#...", "..#.G#.", "#...##.", "S#.#.#.", "......."],
    &["#.#.S..", "....##.", ".#.#...", "....#.#", "#.#....", "....#.#", "#.#G..."],
    &["..##..S", "#....#.", "G#.#...", "....#.#", ".##....", ".#.##.#", "......."],
    &["...S#.#", ".##...G", "...#.#.", ".#.#.##", "...K...", ".##.#.#", "......."],
    &["....K..", "###.#.#", ".......", "#.#.#.#", "..S...#", "#.#.#..", "#G...#."],
    &[".......", ".#.##.#", ".#.....", "...##K#", ".#.....", "##.#.#.", "S..#G.."],
    &["....#..", "#.#..K#", "G#..#..", ".#.#..#", "....#.#", "#.#..S.", "...#.#."],
];

#[derive(Clone, Copy, Debug)]
enum Command {
    Move(Direction, usize),
    IfOpen {
        probe: Direction,
        otherwise: Direction,
    },
}

impl Command {
    fn label(self) -> String {
        match self {
            Self::Move(dir, 1) => format!("{}へ 1マス", dir.label()),
            Self::Move(dir, count) => format!("{}へ 1マスを {count}かい", dir.label()),
            Self::IfOpen { probe, otherwise } => format!(
                "{}へ いけたら {}、むりなら {}",
                probe.label(),
                probe.label(),
                otherwise.label()
            ),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Board {
    size: usize,
    path: Vec<Cell>,
    start: Cell,
    goal: Cell,
    key: Option<Cell>,
    gate: Option<Cell>,
}

impl Board {
    pub(crate) fn custom(
        size: usize,
        path: Vec<Cell>,
        start: Cell,
        goal: Cell,
        key: Option<Cell>,
    ) -> Self {
        Self {
            size,
            path,
            start,
            goal,
            key,
            gate: None,
        }
    }

    fn new(size: usize, start: Cell, legs: &[(Direction, usize)]) -> Self {
        let mut path = vec![start];
        let goal = Self::draw_path(&mut path, size, start, legs);
        Self {
            size,
            path,
            start,
            goal,
            key: None,
            gate: None,
        }
    }

    fn from_rows(rows: &[&str]) -> Self {
        let find = |mark: char| {
            rows.iter()
                .enumerate()
                .find_map(|(y, row)| row.chars().position(|cell| cell == mark).map(|x| (x, y)))
        };
        let path = rows
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                let open = row.chars().enumerate().filter(|(_, cell)| *cell != '#');
                open.map(move |(x, _)| (x, y))
            })
            .collect();
        Self::custom(
            rows.len(),
            path,
            find('S').expect("the maze has a start"),
            find('G').expect("the maze has a goal"),
            find('K'),
        )
    }

    fn draw_path(
        path: &mut Vec<Cell>,
        size: usize,
        mut cell: Cell,
        legs: &[(Direction, usize)],
    ) -> Cell {
        for &(direction, distance) in legs {
            for _ in 0..distance {
                cell = direction
                    .neighbor(cell, size)
                    .expect("route leaves the board");
                if !path.contains(&cell) {
                    path.push(cell);
                }
            }
        }
        cell
    }

    fn oriented(mut self, step: u8) -> Self {
        let size = self.size;
        let rotation = (step - 1) % 4;
        let reflect = ((step - 1) / 4) % 2 == 1;
        let map = |(mut x, mut y): Cell| {
            if reflect {
                x = size - 1 - x;
            }
            for _ in 0..rotation {
                (x, y) = (size - 1 - y, x);
            }
            (x, y)
        };
        self.start = map(self.start);
        self.goal = map(self.goal);
        self.key = self.key.map(map);
        self.gate = self.gate.map(map);
        self.path.iter_mut().for_each(|cell| *cell = map(*cell));
        self
    }

    fn open(&self, from: Cell, direction: Direction, has_key: bool) -> Option<Cell> {
        let cell = direction.neighbor(from, self.size)?;
        (self.path.contains(&cell) && (self.gate != Some(cell) || has_key)).then_some(cell)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RunState {
    Ready,
    Running,
    /// 「1つ すすむ」で とちゅうまで うごいた ところ
    Stepping,
    Blocked,
    KeyNeeded,
    OutOfCommands,
    Cleared,
}

#[derive(Clone, Copy)]
pub(crate) struct TreasureMarkers<'a> {
    pub key: &'a egui::TextureHandle,
    pub chest: &'a egui::TextureHandle,
}

pub struct ThinkingGame {
    boards: Vec<Board>,
    level: u8,
    repeats: bool,
    branches: bool,
    debug: bool,
    board_index: usize,
    preview: usize,
    moves_per_command: usize,
    probe: Direction,
    otherwise: Direction,
    commands: Vec<Command>,
    budget: usize,
    exec_index: usize,
    remaining: usize,
    position: Cell,
    trail: Vec<Cell>,
    /// ぶつかった ときの ばしょと むき
    bump: Option<(Cell, Direction)>,
    has_key: bool,
    state: RunState,
    timer: f32,
}

impl Default for ThinkingGame {
    fn default() -> Self {
        Self::for_stage(1, 1)
    }
}

impl ThinkingGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        use Direction::{Down as D, Right as R, Up as U};
        let variant = usize::from((step - 1) / 4);
        let (boards, budget) = match level {
            1 | 2 => {
                let mazes = if level == 1 { MAZES } else { REPEAT_MAZES };
                (vec![Board::from_rows(mazes[usize::from(step - 1)])], 12)
            }
            3 => {
                let junction = 2 + variant;
                let mut board = Board::new(9, (0, 4), &[(R, 8)]);
                let depth = 2 + usize::from(step % 2);
                board.key = Some(Board::draw_path(
                    &mut board.path,
                    9,
                    (junction, 4),
                    &[(U, depth)],
                ));
                Board::draw_path(&mut board.path, 9, (junction, 4), &[(D, 2), (R, 2)]);
                board.gate = Some((junction + 2, 4));
                (vec![board.oriented(step)], 4)
            }
            _ => {
                let entrance = 2 + variant;
                let exit = 6 + usize::from(step % 2);
                let board = |out, back| {
                    let mut board = Board::new(
                        9,
                        (0, 4),
                        &[
                            (R, entrance),
                            (out, 1),
                            (R, exit - entrance),
                            (back, 1),
                            (R, 8 - exit),
                        ],
                    );
                    board.key = Some(board.path[entrance + 2]);
                    board.gate = Some((7.max(exit), 4));
                    board.oriented(step)
                };
                (vec![board(U, D), board(D, U)], 5)
            }
        };
        let mut game = Self::from_boards(boards, budget, level, level >= 2, level >= 4);
        if level < 3 {
            let solution = game.find_solution().expect("the maze can be solved");
            game.budget = solution.len();
            if level == 1 && step.is_multiple_of(4) {
                game.debug = true;
                game.commands = solution;
                // 1つめの デバッグは 1かしょ、そのあとは 2かしょ まちがえておく
                let last = game.budget - 2;
                let wrong = if step == 4 { vec![last] } else { vec![2, last] };
                for index in wrong {
                    let Command::Move(right, _) = game.commands[index] else {
                        unreachable!("level 1 only moves")
                    };
                    let turned = Direction::ALL
                        .into_iter()
                        .position(|dir| dir == right)
                        .map_or(0, |dir| (dir + 1) % 4);
                    game.commands[index] = Command::Move(Direction::ALL[turned], 1);
                }
            }
        }
        game
    }

    pub(crate) fn for_workshop(
        boards: Vec<Board>,
        budget: usize,
        repeats: bool,
        branches: bool,
    ) -> Self {
        Self::from_boards(boards, budget, 1, repeats, branches)
    }

    fn from_boards(
        boards: Vec<Board>,
        budget: usize,
        level: u8,
        repeats: bool,
        branches: bool,
    ) -> Self {
        let start = boards[0].start;
        let has_key = boards[0].key.is_none();
        Self {
            level,
            repeats,
            branches,
            debug: false,
            boards,
            board_index: 0,
            preview: 0,
            moves_per_command: 1,
            probe: Direction::Up,
            otherwise: Direction::Down,
            commands: Vec::new(),
            budget,
            exec_index: 0,
            remaining: 0,
            position: start,
            trail: vec![start],
            bump: None,
            has_key,
            state: RunState::Ready,
            timer: 0.0,
        }
    }

    fn reset_board(&mut self, index: usize) {
        self.board_index = index;
        self.preview = index;
        self.position = self.boards[index].start;
        self.trail = vec![self.position];
        self.bump = None;
        self.has_key = self.boards[index].key.is_none();
        self.exec_index = 0;
        self.remaining = 0;
        self.timer = 0.0;
    }

    fn advance(&mut self) {
        let Some(&command) = self.commands.get(self.exec_index) else {
            self.state = RunState::OutOfCommands;
            return;
        };
        let board = &self.boards[self.board_index];
        let direction = match command {
            Command::Move(dir, count) => {
                if self.remaining == 0 {
                    self.remaining = count;
                }
                self.remaining -= 1;
                dir
            }
            Command::IfOpen { probe, otherwise } => {
                if board.open(self.position, probe, self.has_key).is_some() {
                    probe
                } else {
                    otherwise
                }
            }
        };
        let Some(cell) = board.open(self.position, direction, self.has_key) else {
            self.bump = Some((self.position, direction));
            self.state = if direction.neighbor(self.position, board.size) == board.gate
                && board.gate.is_some()
            {
                RunState::KeyNeeded
            } else {
                RunState::Blocked
            };
            return;
        };
        self.position = cell;
        self.trail.push(cell);
        self.has_key |= Some(cell) == board.key;
        if self.remaining == 0 {
            self.exec_index += 1;
        }
        if cell == board.goal {
            if !self.has_key {
                self.state = RunState::KeyNeeded;
            } else if self.board_index + 1 == self.boards.len() {
                self.state = RunState::Cleared;
            } else {
                self.reset_board(self.board_index + 1);
                self.timer = -0.55;
            }
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        self.show(ui, voice, None, false)
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        voice: &mut VoicePlayer,
        markers: Option<TreasureMarkers<'_>>,
        short_challenge: bool,
    ) -> bool {
        if self.state == RunState::Running {
            self.timer += ui.input(|input| input.stable_dt).min(0.05);
            if self.timer >= 0.3 {
                self.timer = 0.0;
                self.advance();
            }
            ui.ctx().request_repaint();
        }

        let (mood, text) = match self.state {
            RunState::Cleared => (
                PicoMood::Happy,
                if markers.is_some() {
                    "たからものを みつけたよ！"
                } else {
                    "ゴール！ ならべた めいれいが うまく いったよ。"
                },
            ),
            RunState::Blocked if self.went_outside() => (
                PicoMood::Surprised,
                "マップの そとに でちゃう！ 色が ついた めいれいの むきを たしかめよう。",
            ),
            RunState::Blocked => (
                PicoMood::Surprised,
                "かべに ぶつかったよ。色が ついた めいれいを なおしてみよう。",
            ),
            RunState::KeyNeeded => (
                PicoMood::Surprised,
                if markers.is_some() {
                    "たからばこを あけるには、先に カギを とろう。"
                } else {
                    "とびらを あけるには、先に カギを とる ひつようが あるよ。"
                },
            ),
            RunState::OutOfCommands if markers.is_none() && self.commands.len() == self.budget => (
                PicoMood::Surprised,
                if self.level == 1 {
                    "めいれいを つかいきったよ。もっと みじかい みちが あるのかな？"
                } else {
                    "めいれいを つかいきったよ。まがる ところが もっと すくない みちは ある？"
                },
            ),
            RunState::OutOfCommands => (
                PicoMood::Surprised,
                "めいれいが なくなったよ。めいれいを たして「1つ すすむ」を おすと、ここから つづけられるよ。",
            ),
            RunState::Stepping => (
                PicoMood::Normal,
                "1つずつ ためしているよ。ピコの うごきを みて、つぎを よそうしよう。",
            ),
            RunState::Running => (
                PicoMood::Normal,
                "ピコが めいれいを じゅんばんに ためしているよ。",
            ),
            RunState::Ready => (
                PicoMood::Normal,
                match (markers.is_some(), self.boards.len(), self.level) {
                    (true, 2, _) => "おなじ めいれいで、2つの コースの たからばこを あけよう。",
                    (true, _, _) if short_challenge => {
                        "おなじ むきを まとめて、3ブロックで たからばこまで いこう！"
                    }
                    (true, _, _) => {
                        "めいれいを ならべて たからばこへ。カギが あれば、先に とってね。"
                    }
                    (_, _, 1) if self.debug => {
                        "ピコの めいれいが、どこか まちがっているよ。じっこうして みつけたら、めいれいを おして むきを なおそう。"
                    }
                    (_, _, 1) => {
                        "めいれいの かずは ぎりぎり！ いちばん みじかい みちは どれ？ ◆カギが あれば、先に とろう。"
                    }
                    (_, _, 2) => {
                        "ちかい みちが いいとは かぎらないよ。まがる ところが すくない みちを さがして、まとめて すすもう。"
                    }
                    (_, _, 3) => {
                        "カギの ある えだ道へ よって とびらを あけよう。もどる めいれいも わすれずに！"
                    }
                    _ => {
                        "2つの コースを 同じ めいれいで クリア！ 『もし』で かべを しらべて、進む むきを かえよう。"
                    }
                },
            ),
        };
        let workshop = markers.is_some();
        let cue = match self.state {
            RunState::Cleared => VoiceCue::Clear,
            RunState::Blocked if self.went_outside() => VoiceCue::Guide("maze.outside"),
            RunState::Blocked => VoiceCue::Guide("maze.blocked"),
            RunState::Stepping => VoiceCue::Guide("maze.step"),
            RunState::KeyNeeded if markers.is_some() => VoiceCue::Guide("treasure.key"),
            RunState::KeyNeeded => VoiceCue::Guide("maze.need_key"),
            RunState::OutOfCommands if !workshop && self.commands.len() == self.budget => {
                VoiceCue::Guide(if self.level == 1 {
                    "maze.spent"
                } else {
                    "maze.spent_turns"
                })
            }
            RunState::OutOfCommands => VoiceCue::Guide("maze.short"),
            RunState::Running if self.board_index == 1 => VoiceCue::Guide("maze.second"),
            _ => VoiceCue::Guide(match (markers.is_some(), self.boards.len(), self.level) {
                (true, 2, _) => "treasure.two",
                (true, _, _) if short_challenge => "treasure.short",
                (true, _, _) => "treasure.play",
                (_, _, 1) if self.debug => "maze.debug",
                (_, _, 1) => "maze.begin",
                (_, _, 2) => "maze.repeat",
                (_, _, 3) => "maze.key",
                _ => "maze.branch",
            }),
        };
        draw_pico_guide(ui, mood, text, voice, cue);
        if ui.available_width() >= 740.0 {
            ui.columns(2, |columns| {
                self.program(&mut columns[0], workshop);
                self.map(&mut columns[1], markers);
            });
        } else {
            self.map(ui, markers);
            self.program(ui, workshop);
        }
        self.state == RunState::Cleared
    }

    fn went_outside(&self) -> bool {
        self.bump.is_some_and(|(from, direction)| {
            direction
                .neighbor(from, self.boards[self.board_index].size)
                .is_none()
        })
    }

    /// 1マスだけ うごかす。とちゅうで とまって いたら、そこから つづける
    fn step_once(&mut self) {
        let resume = self.state == RunState::Stepping
            || (self.state == RunState::OutOfCommands && self.exec_index < self.commands.len());
        if !resume {
            self.reset_board(0);
        }
        self.state = RunState::Stepping;
        self.advance();
    }

    pub(crate) fn cleared_command_count(&self) -> Option<usize> {
        (self.state == RunState::Cleared).then_some(self.commands.len())
    }

    fn program(&mut self, ui: &mut Ui, workshop: bool) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let running = self.state == RunState::Running;
            section_title(ui, 1, "めいれいを えらぶ");
            ui.add_enabled_ui(!running, |ui| {
                ui.add_enabled_ui(self.commands.len() < self.budget, |ui| {
                    if workshop && self.repeats {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("1つの めいれいで");
                            for count in 1..=3 {
                                if ui
                                    .add(
                                        egui::Button::new(format!("{count}マス"))
                                            .selected(self.moves_per_command == count)
                                            .min_size(egui::vec2(44.0, 44.0)),
                                    )
                                    .clicked()
                                {
                                    self.moves_per_command = count;
                                }
                            }
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        if self.repeats {
                            ui.label(if workshop {
                                "すきな マスすう"
                            } else {
                                "いどうする マス"
                            });
                            ui.add(egui::DragValue::new(&mut self.moves_per_command).range(1..=8));
                        }
                        for direction in Direction::ALL {
                            let label = format!("{} {}", direction.arrow(), direction.label());
                            if ui
                                .add(egui::Button::new(label).min_size(egui::vec2(44.0, 44.0)))
                                .clicked()
                                && self.commands.len() < self.budget
                            {
                                self.commands
                                    .push(Command::Move(direction, self.moves_per_command));
                            }
                        }
                    });
                    if self.branches {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("もし");
                            direction_choice(ui, "probe", &mut self.probe);
                            ui.label("へ いけたら そちらへ。むりなら");
                            direction_choice(ui, "otherwise", &mut self.otherwise);
                            if ui.button("もしを ついか").clicked()
                                && self.commands.len() < self.budget
                            {
                                self.commands.push(Command::IfOpen {
                                    probe: self.probe,
                                    otherwise: self.otherwise,
                                });
                            }
                        });
                    }
                });
                ui.separator();
                section_title(ui, 2, "うえから じゅんばんに うごく");
                ui.horizontal_wrapped(|ui| {
                    if !self.commands.is_empty()
                        && pill_button(ui, "▶ じっこう", Color32::from_rgb(37, 116, 83)).clicked()
                    {
                        self.reset_board(0);
                        self.state = RunState::Running;
                        ui.ctx().request_repaint();
                    }
                    if !self.commands.is_empty()
                        && ui
                            .add(egui::Button::new("1つ すすむ").min_size(egui::vec2(44.0, 44.0)))
                            .on_hover_text("ピコを 1マスずつ うごかして ためせるよ")
                            .clicked()
                    {
                        self.step_once();
                    }
                    if !self.commands.is_empty() && ui.button("ぜんぶ けす").clicked() {
                        self.commands.clear();
                        self.reset_board(0);
                        self.state = RunState::Ready;
                    }
                    ui.colored_label(
                        MUTED,
                        format!("{} / {} ブロック", self.commands.len(), self.budget),
                    );
                });
            });
            if self.commands.is_empty() {
                ui.colored_label(MUTED, "めいれいを おすと、ここに たてに ならぶよ。");
            } else if !running {
                ui.colored_label(MUTED, "ならべた めいれいの もじを おすと、むきが かわるよ。");
            }
            if running && ui.button("とめる").clicked() {
                self.state = RunState::Ready;
            }
            let mut edit = None;
            let mut turned = None;
            for (index, command) in self.commands.iter().enumerate() {
                ui.push_id(index, |ui| {
                    let active = self.exec_index == index
                        && !matches!(self.state, RunState::Ready | RunState::Cleared);
                    let action = program_row(
                        ui,
                        index,
                        Color32::from_rgb(35, 100, 159),
                        active,
                        !running,
                        |ui| {
                            let text = egui::RichText::new(command.label()).strong().color(INK);
                            let label = egui::Label::new(text).wrap();
                            // 1マスの めいれいは、おすと むきが かわる
                            let turnable = !running && matches!(command, Command::Move(_, _));
                            let label = if turnable { label.sense(egui::Sense::click()) } else { label };
                            if ui.add(label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                                && turnable
                            {
                                turned = Some(index);
                            }
                        },
                    );
                    match action {
                        Some(RowAction::Earlier) => edit = Some((index, true)),
                        Some(RowAction::Remove) => edit = Some((index, false)),
                        None => {}
                    }
                });
            }
            if let Some(index) = turned
                && let Command::Move(direction, count) = self.commands[index]
            {
                let next = Direction::ALL
                    .into_iter()
                    .cycle()
                    .skip_while(|&other| other != direction)
                    .nth(1)
                    .unwrap_or(direction);
                self.commands[index] = Command::Move(next, count);
                self.state = RunState::Ready;
            }
            if let Some((index, earlier)) = edit {
                if earlier {
                    self.commands.swap(index, index - 1);
                } else {
                    self.commands.remove(index);
                }
                self.state = RunState::Ready;
            }
        });
    }

    fn map(&mut self, ui: &mut Ui, markers: Option<TreasureMarkers<'_>>) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.boards.len() > 1 {
                ui.horizontal_wrapped(|ui| {
                    for (index, name) in ["コース A", "コース B"].into_iter().enumerate() {
                        let button = egui::Button::new(name).selected(self.preview == index);
                        if ui
                            .add_enabled(self.state != RunState::Running, button)
                            .clicked()
                        {
                            self.preview = index;
                        }
                    }
                });
            }
            ui.colored_label(
                MUTED,
                if markers.is_some() {
                    "S スタート　・ あるいた みち"
                } else {
                    "S スタート　★ ゴール　◆ カギ　▣ とびら"
                },
            );
            let board = &self.boards[self.preview];
            let current = self.preview == self.board_index;
            // まわりに「そと」の ふちを つけて、はみだした ことが みえるように する
            let ring = 0.45;
            let cell_size =
                (ui.available_width() / (board.size as f32 + 2.0 * ring)).min(78.0);
            let margin = cell_size * ring;
            let (outer, _) = ui.allocate_exact_size(
                egui::Vec2::splat(cell_size * board.size as f32 + 2.0 * margin),
                egui::Sense::hover(),
            );
            let rect = outer.shrink(margin);
            let painter = ui.painter_at(outer);
            painter.rect_filled(outer, 10.0, Color32::from_rgb(222, 214, 198));
            painter.rect_stroke(
                rect.expand(1.0),
                4.0,
                egui::Stroke::new(2.0, Color32::from_rgb(66, 83, 87)),
                egui::StrokeKind::Outside,
            );
            for y in 0..board.size {
                for x in 0..board.size {
                    let cell = (x, y);
                    let tile = egui::Rect::from_min_size(
                        rect.min + egui::vec2(x as f32, y as f32) * cell_size,
                        egui::Vec2::splat(cell_size - 2.0),
                    );
                    let walked = current && self.trail.contains(&cell);
                    let open = board.path.contains(&cell);
                    let fill = if !open {
                        Color32::from_rgb(66, 83, 87)
                    } else if walked {
                        Color32::from_rgb(183, 225, 231)
                    } else {
                        if let Some(markers) = markers {
                            let icon = if cell == board.goal {
                                Some(markers.chest)
                            } else if board.key == Some(cell) && !(current && self.has_key) {
                                Some(markers.key)
                            } else {
                                None
                            };
                            if let Some(icon) = icon {
                                egui::Image::new(icon).paint_at(ui, tile.shrink(2.0));
                                continue;
                            }
                        }
                        Color32::from_rgb(231, 239, 219)
                    };
                    painter.rect_filled(tile, 5.0, fill);
                    if current && self.position == cell {
                        draw_pico_avatar(
                            &painter,
                            tile.center() + egui::vec2(0.0, cell_size * 0.10),
                            cell_size * 0.016,
                            PicoMood::Normal,
                        );
                    } else {
                        let marker = if cell == board.goal {
                            "★"
                        } else if board.key == Some(cell) && !(current && self.has_key) {
                            "◆"
                        } else if board.gate == Some(cell) && !(current && self.has_key) {
                            "▣"
                        } else if cell == board.start {
                            "S"
                        } else if walked {
                            "·"
                        } else {
                            ""
                        };
                        if !marker.is_empty() {
                            painter.text(
                                tile.center(),
                                egui::Align2::CENTER_CENTER,
                                marker,
                                egui::FontId::proportional(cell_size * 0.55),
                                INK,
                            );
                        }
                    }
                }
            }
            if current && let Some((from, direction)) = self.bump {
                let center = rect.min
                    + (egui::vec2(from.0 as f32, from.1 as f32) + egui::Vec2::splat(0.5))
                        * cell_size
                    - egui::Vec2::splat(1.0);
                let reach = if direction.neighbor(from, board.size).is_some() {
                    cell_size
                } else {
                    cell_size * 0.5 + margin * 0.5
                };
                let target = center + direction.delta() * reach;
                let red = Color32::from_rgb(214, 69, 65);
                painter.line_segment(
                    [center + direction.delta() * cell_size * 0.3, target],
                    egui::Stroke::new(3.0, red),
                );
                painter.circle_filled(target, (margin * 0.45).max(9.0), red);
                painter.text(
                    target,
                    egui::Align2::CENTER_CENTER,
                    "✕",
                    egui::FontId::proportional((margin * 0.6).max(13.0)),
                    Color32::WHITE,
                );
            }
        });
    }

    fn find_solution(&self) -> Option<Vec<Command>> {
        let mut instructions = Vec::new();
        for dir in Direction::ALL {
            for count in 1..=if self.repeats { 8 } else { 1 } {
                instructions.push(Command::Move(dir, count));
            }
            if self.branches {
                for otherwise in Direction::ALL {
                    if dir != otherwise {
                        instructions.push(Command::IfOpen {
                            probe: dir,
                            otherwise,
                        });
                    }
                }
            }
        }
        let start: Vec<_> = self
            .boards
            .iter()
            .map(|board| (board.start, board.key.is_none()))
            .collect();
        let mut seen = HashSet::from([start.clone()]);
        let mut queue = VecDeque::from([(start, Vec::new())]);
        while let Some((states, program)) = queue.pop_front() {
            if states
                .iter()
                .zip(&self.boards)
                .all(|(&(cell, key), board)| cell == board.goal && key)
            {
                return Some(program);
            }
            if program.len() == self.budget {
                continue;
            }
            for &instruction in &instructions {
                let next: Option<Vec<_>> = states
                    .iter()
                    .zip(&self.boards)
                    .map(|(&(mut cell, mut key), board)| {
                        let (dir, count) = match instruction {
                            Command::Move(dir, count) => (dir, count),
                            Command::IfOpen { probe, otherwise } => (
                                if board.open(cell, probe, key).is_some() {
                                    probe
                                } else {
                                    otherwise
                                },
                                1,
                            ),
                        };
                        for _ in 0..count {
                            if cell == board.goal {
                                break;
                            }
                            cell = board.open(cell, dir, key)?;
                            key |= board.key == Some(cell);
                            if cell == board.goal && !key {
                                return None;
                            }
                        }
                        Some((cell, key))
                    })
                    .collect();
                if let Some(next) = next.filter(|state| seen.insert(state.clone())) {
                    let mut appended = program.clone();
                    appended.push(instruction);
                    queue.push_back((next, appended));
                }
            }
        }
        None
    }

    pub(crate) fn can_clear(&self) -> bool {
        self.find_solution().is_some()
    }
}

fn direction_choice(ui: &mut Ui, id: &str, current: &mut Direction) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(current.label())
        .width(55.0)
        .show_ui(ui, |ui| {
            for direction in Direction::ALL {
                ui.selectable_value(current, direction, direction.label());
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_courses_have_a_working_solution_within_the_visible_block_budget() {
        for level in 1..=4 {
            for step in 1..=12 {
                let mut game = ThinkingGame::for_stage(level, step);
                game.commands = game
                    .find_solution()
                    .unwrap_or_else(|| panic!("level {level}, step {step}"));
                if level == 4 {
                    assert!(
                        game.commands
                            .iter()
                            .any(|cmd| matches!(cmd, Command::IfOpen { .. }))
                    );
                }
                game.state = RunState::Running;
                for _ in 0..120 {
                    if game.state != RunState::Running {
                        break;
                    }
                    game.advance();
                }
                assert_eq!(game.state, RunState::Cleared, "level {level}, step {step}");
            }
        }
    }

    fn run(game: &mut ThinkingGame) -> RunState {
        game.reset_board(0);
        game.state = RunState::Running;
        for _ in 0..120 {
            if game.state == RunState::Running {
                game.advance();
            }
        }
        game.state
    }

    #[test]
    fn the_early_mazes_need_a_choice_of_route() {
        for (step, (maze, repeat)) in (1..).zip(MAZES.iter().zip(REPEAT_MAZES)) {
            for rows in [maze, &repeat] {
                assert!(rows.iter().all(|row| row.len() == rows.len()));
                let board = Board::from_rows(rows);
                let ways = |cell: Cell| {
                    let open = |dir: &&Direction| board.open(cell, **dir, true).is_some();
                    Direction::ALL.iter().filter(open).count()
                };
                let forks = board.path.iter().filter(|&&cell| ways(cell) > 2).count();
                assert!(forks >= 3, "step {step}");
            }
            // 近道を 1マスずつ すすむと、めいれいの かずが たりない
            let mut game = ThinkingGame::for_stage(2, step);
            let budget = game.budget;
            game.repeats = false;
            game.budget = 49;
            assert!(game.find_solution().unwrap().len() > budget);
        }
    }

    #[test]
    fn debugging_stages_start_with_a_program_that_fails() {
        for step in [4, 8, 12] {
            let mut game = ThinkingGame::for_stage(1, step);
            assert_eq!(game.commands.len(), game.budget);
            assert_ne!(run(&mut game), RunState::Cleared, "step {step}");
            assert!(game.exec_index > 1, "step {step} fails too early");
        }
    }

    #[test]
    fn stepping_shows_where_pico_leaves_the_map_and_can_go_on() {
        let mut game = ThinkingGame::for_stage(1, 1);
        let solution = game.find_solution().unwrap();
        // 1つめだけ ならべて、1マスずつ ためす
        game.commands = solution[..1].to_vec();
        game.step_once();
        assert_eq!(game.state, RunState::Stepping);
        assert_eq!(game.trail.len(), 2);
        game.step_once();
        assert_eq!(game.state, RunState::OutOfCommands);
        // めいれいを たせば、いまの ばしょから つづく
        game.commands.extend_from_slice(&solution[1..]);
        let at = game.position;
        game.step_once();
        assert_eq!(game.trail.len(), 3, "kept going from {at:?}");
        while game.state == RunState::Stepping {
            game.step_once();
        }
        assert_eq!(game.state, RunState::Cleared);

        // スタートは いちばん したの れつ。したへ いくと マップの そと
        game.commands = vec![Command::Move(Direction::Down, 1)];
        game.state = RunState::Ready;
        game.step_once();
        assert_eq!(game.state, RunState::Blocked);
        assert!(game.went_outside());
    }
}
