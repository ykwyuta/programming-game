use super::{TREASURE, WorkshopArt};
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{
    INK, MUTED, PicoMood, draw_pico_avatar, draw_pico_guide, pill_button, voice_button,
};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, Ui, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};

const SAVE_KEY: &str = "joho-first-maze-v1";
/// 1本道だった ころの きろく。クリアした ことだけ ひきつぐ
const OLD_SAVE_KEY: &str = "joho-first-treasure-v1";
const WIDTH: usize = 7;
const HEIGHT: usize = 6;
const MIN_WALLS: usize = 3;
const STEP_TIME: f64 = 0.2;
const GOLD: Color32 = Color32::from_rgb(255, 201, 75);
const TEAL: Color32 = Color32::from_rgb(25, 103, 117);
type Cell = (usize, usize);

/// S: スタート、K: カギ、G: ほうせき、T: たからばこ、#: かべ
const MAZES: [[&str; HEIGHT]; 3] = [
    // たからばこは ちかくに みえるけれど、カギは はんたいがわ
    [
        "S..#K.#", ".#.#.#.", ".#...#.", ".###.##", ".#T..#.", "...##..",
    ],
    // 上の みちは ちかそうで、とおまわり
    [
        "S..#...", ".#...#.", ".###.#.", ".#T#.#.", ".#.###.", ".......",
    ],
    // ほうせきの ほうが ちかいけれど、さきに カギを とらないと たりない
    [
        "......#", ".K#..##", "#..#.##", "#..#..#", "...G.#.", "S#....T",
    ],
];

const TITLES: [&str; 3] = ["カギは どこ？", "どっちの みち？", "どっちを さきに？"];
const TASKS: [&str; 3] = [
    "カギを とって、たからばこを あけよう。みちは じぶんで えらんでね。",
    "こんどは あるける かずが きまっているよ。あるく まえに、みちを よく みてね。",
    "カギと ほうせきを りょうほう とって、たからばこへ。どっちを さきに とる？",
];
const HINTS: [&str; 3] = [
    "カギから たからばこまで、どの みちが つながっているかな？",
    "たからばこから、ぎゃくに みちを たどって みよう。",
    "とりに いって もどる みちも かぞえよう。とおる とちゅうに あるのは どっち？",
];

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Spot {
    at: Cell,
    key: bool,
    gem: bool,
}

#[derive(Clone)]
struct Maze {
    walls: HashSet<Cell>,
    start: Cell,
    key: Cell,
    gem: Option<Cell>,
    chest: Cell,
    needs_key: bool,
}

impl Maze {
    fn sample(rows: [&str; HEIGHT]) -> Self {
        let find = |mark: char| {
            rows.iter()
                .enumerate()
                .find_map(|(y, row)| row.find(mark).map(|x| (x, y)))
        };
        let walls = (0..HEIGHT)
            .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
            .filter(|&(x, y)| rows[y].as_bytes()[x] == b'#')
            .collect();
        Self {
            walls,
            start: find('S').expect("start"),
            key: find('K').unwrap_or_default(),
            gem: find('G'),
            chest: find('T').expect("chest"),
            needs_key: find('K').is_some(),
        }
    }

    fn first(&self) -> Spot {
        self.pick_up(Spot {
            at: self.start,
            key: !self.needs_key,
            gem: self.gem.is_none(),
        })
    }

    fn pick_up(&self, mut spot: Spot) -> Spot {
        spot.key |= spot.at == self.key;
        spot.gem |= Some(spot.at) == self.gem;
        spot
    }

    fn walk(&self, spot: Spot, (dx, dy): (i32, i32)) -> Option<Spot> {
        let x = spot.at.0.checked_add_signed(dx as isize)?;
        let y = spot.at.1.checked_add_signed(dy as isize)?;
        (x < WIDTH && y < HEIGHT && !self.walls.contains(&(x, y)))
            .then(|| self.pick_up(Spot { at: (x, y), ..spot }))
    }

    fn opens(&self, spot: Spot) -> bool {
        spot.at == self.chest && spot.key && spot.gem
    }

    /// たからばこを あけるまでの いちばん すくない ほすう
    fn shortest(&self) -> Option<usize> {
        let first = self.first();
        let mut seen = HashSet::from([first]);
        let mut queue = VecDeque::from([(first, 0)]);
        while let Some((spot, steps)) = queue.pop_front() {
            if self.opens(spot) {
                return Some(steps);
            }
            for way in Way::ALL {
                if let Some(next) = self.walk(spot, way.delta())
                    && seen.insert(next)
                {
                    queue.push_back((next, steps + 1));
                }
            }
        }
        None
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Left,
    Up,
    Down,
    Right,
}

impl Way {
    const ALL: [Self; 4] = [Self::Left, Self::Up, Self::Down, Self::Right];

    fn delta(self) -> (i32, i32) {
        match self {
            Self::Left => (-1, 0),
            Self::Up => (0, -1),
            Self::Down => (0, 1),
            Self::Right => (1, 0),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Left => "←",
            Self::Up => "↑",
            Self::Down => "↓",
            Self::Right => "→",
        }
    }

    fn key(self) -> egui::Key {
        match self {
            Self::Left => egui::Key::ArrowLeft,
            Self::Up => egui::Key::ArrowUp,
            Self::Down => egui::Key::ArrowDown,
            Self::Right => egui::Key::ArrowRight,
        }
    }
}

/// じぶんで つくる めいろ。スタートは いつも ひだりうえ
#[derive(Clone, Deserialize, Serialize)]
struct Plan {
    walls: Vec<Cell>,
    key: Cell,
    chest: Cell,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            walls: Vec::new(),
            key: (4, 1),
            chest: (6, 5),
        }
    }
}

impl Plan {
    fn maze(&self) -> Maze {
        Maze {
            walls: self.walls.iter().copied().collect(),
            start: (0, 0),
            key: self.key,
            gem: None,
            chest: self.chest,
            needs_key: true,
        }
    }

    /// ほぞんデータが こわれていても、あそべる ものだけ つかう
    fn sound(&self) -> bool {
        let inside = |cell: &Cell| cell.0 < WIDTH && cell.1 < HEIGHT && *cell != (0, 0);
        self.walls.iter().all(inside)
            && inside(&self.key)
            && inside(&self.chest)
            && self.key != self.chest
            && !self.walls.contains(&self.key)
            && !self.walls.contains(&self.chest)
    }

    fn put(&mut self, tool: Tool, cell: Cell) {
        if cell == (0, 0) || cell == self.key || cell == self.chest {
            return;
        }
        let had_wall = self.walls.contains(&cell);
        self.walls.retain(|wall| *wall != cell);
        match tool {
            Tool::Wall if !had_wall => self.walls.push(cell),
            Tool::Wall => {}
            Tool::Key => self.key = cell,
            Tool::Chest => self.chest = cell,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Tool {
    #[default]
    Wall,
    Key,
    Chest,
}

#[derive(Default, Deserialize, Serialize)]
struct Save {
    cleared: usize,
    completed: bool,
    opened: bool,
    plan: Plan,
}

impl Save {
    fn load() -> Self {
        if let Some(save) = crate::storage::read::<Self>(SAVE_KEY) {
            return Self {
                cleared: save.cleared.min(MAZES.len()),
                plan: if save.plan.sound() {
                    save.plan
                } else {
                    Plan::default()
                },
                ..save
            };
        }
        let (completed, opened) = crate::storage::read::<(serde_json::Value, bool)>(OLD_SAVE_KEY)
            .map_or((false, false), |old| old_progress(&old));
        Self {
            completed,
            opened,
            ..Self::default()
        }
    }
}

fn old_progress((step, completed): &(serde_json::Value, bool)) -> (bool, bool) {
    let before_chest = matches!(step.as_str(), Some("Key" | "Chest"));
    (*completed, *completed || !before_chest)
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Maze(usize),
    Make,
    Own,
}

/// めいろを 1かい あるく あいだの ようす
struct Walk {
    maze: Maze,
    limit: Option<usize>,
    trail: Vec<Spot>,
    motion: Option<(Cell, Way, bool, f64)>,
    note: Option<Note>,
}

#[derive(Clone, Copy, PartialEq)]
enum Note {
    Bump,
    Locked,
    Tired,
    Open,
}

impl Walk {
    fn new(maze: Maze, limited: bool) -> Self {
        Self {
            limit: maze.shortest().filter(|_| limited),
            trail: vec![maze.first()],
            maze,
            motion: None,
            note: None,
        }
    }

    fn spot(&self) -> Spot {
        self.trail[self.trail.len() - 1]
    }

    fn steps(&self) -> usize {
        self.trail.len() - 1
    }

    fn stopped(&self) -> bool {
        self.motion.is_some() || matches!(self.note, Some(Note::Tired | Note::Open))
    }

    fn go(&mut self, way: Way, now: f64) {
        if self.stopped() {
            return;
        }
        let from = self.spot();
        let next = self.maze.walk(from, way.delta());
        self.motion = Some((from.at, way, next.is_none(), now));
        self.note = None;
        // かべに ぶつかっても、あるいた かずには いれない
        self.trail.extend(next);
    }

    /// うごきおわった ときの できごとを きめる
    fn arrive(&mut self, bumped: bool) {
        self.motion = None;
        self.note = if self.maze.opens(self.spot()) {
            Some(Note::Open)
        } else if self.limit.is_some_and(|limit| self.steps() >= limit) {
            Some(Note::Tired)
        } else if bumped {
            Some(Note::Bump)
        } else if self.spot().at == self.maze.chest {
            Some(Note::Locked)
        } else {
            None
        };
    }

    fn undo(&mut self) {
        if self.trail.len() > 1 && self.motion.is_none() {
            self.trail.pop();
            self.note = None;
        }
    }
}

pub enum IntroAction {
    Stay,
    FoundTreasure,
    CreatedCourse,
    Blocks,
    Workshop,
}

pub struct TreasureIntro {
    save: Save,
    view: View,
    walk: Walk,
    /// うごいている あいだに おされた つぎの むき
    queued: Option<Way>,
    tool: Tool,
    fails: usize,
    show_hint: bool,
}

impl Default for TreasureIntro {
    fn default() -> Self {
        let save = Save::load();
        let view = if save.cleared < MAZES.len() {
            View::Maze(save.cleared)
        } else {
            View::Make
        };
        let mut intro = Self {
            save,
            view,
            walk: Walk::new(Maze::sample(MAZES[0]), false),
            queued: None,
            tool: Tool::default(),
            fails: 0,
            show_hint: false,
        };
        intro.open(view);
        intro
    }
}

impl TreasureIntro {
    pub fn started(&self) -> bool {
        self.save.cleared > 0
    }

    pub fn completed(&self) -> bool {
        self.save.completed
    }

    pub fn opened_chest(&self) -> bool {
        self.save.completed || self.save.opened
    }

    pub fn restart(&mut self) {
        self.save.cleared = 0;
        self.store();
        self.open(View::Maze(0));
    }

    fn store(&self) {
        crate::storage::write(SAVE_KEY, &self.save);
    }

    fn open(&mut self, view: View) {
        self.view = view;
        self.queued = None;
        self.fails = 0;
        self.show_hint = false;
        match view {
            View::Maze(index) => self.walk = Walk::new(Maze::sample(MAZES[index]), index > 0),
            View::Own => self.walk = Walk::new(self.save.plan.maze(), true),
            View::Make => {}
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
    ) -> IntroAction {
        let title = match self.view {
            View::Maze(index) => {
                format!("めいろ {} / {}　{}", index + 1, MAZES.len(), TITLES[index])
            }
            View::Make => "じぶんの めいろを つくろう".to_owned(),
            View::Own => "きみの めいろ".to_owned(),
        };
        ui.heading(RichText::new(title).color(TREASURE));
        match self.view {
            View::Make => self.make(ui, art, voice),
            _ => self.play(ui, art, voice),
        }
    }

    fn play(&mut self, ui: &mut Ui, art: &WorkshopArt, voice: &mut VoicePlayer) -> IntroAction {
        let now = ui.input(|input| input.time);
        let mut action = IntroAction::Stay;
        if let Some((_, _, bumped, start)) = self.walk.motion {
            ui.ctx().request_repaint();
            if now - start >= STEP_TIME {
                self.walk.arrive(bumped);
                match self.walk.note {
                    Some(Note::Open) => action = self.cleared(),
                    Some(Note::Tired) => self.fails += 1,
                    _ => {}
                }
            }
        }

        let (message, cue) = self.message();
        let mood = match self.walk.note {
            Some(Note::Open) => PicoMood::Happy,
            Some(_) => PicoMood::Surprised,
            None => PicoMood::Normal,
        };
        draw_pico_guide(ui, mood, message, voice, cue);
        if let View::Maze(index) = self.view
            && self.walk.note != Some(Note::Open)
            && (self.show_hint || self.fails >= 2)
        {
            ui.horizontal(|ui| {
                voice_button(
                    ui,
                    voice,
                    VoiceCue::Indexed("intro.hint", index as u8),
                    "▶ きく",
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("ヒント：{}", HINTS[index])).color(MUTED),
                    )
                    .wrap(),
                );
            });
        }
        if let Some(limit) = self.walk.limit {
            steps_left(ui, limit, self.walk.steps());
        }

        let spot = self.walk.spot();
        let tapped = draw_board(
            ui,
            art,
            &self.walk.maze,
            spot,
            mood,
            self.walk.motion.map(|(from, way, bumped, start)| {
                let t = ((now - start) / STEP_TIME).clamp(0.0, 1.0) as f32;
                let (dx, dy) = way.delta();
                let far = if bumped {
                    (t * std::f32::consts::PI).sin() * 0.28
                } else {
                    t
                };
                vec2(
                    from.0 as f32 + dx as f32 * far,
                    from.1 as f32 + dy as f32 * far,
                )
            }),
            self.walk.note == Some(Note::Open),
        );

        if self.walk.note == Some(Note::Open) {
            ui.horizontal_wrapped(|ui| match self.view {
                View::Maze(index) if index + 1 < MAZES.len() => {
                    if pill_button(ui, "つぎの めいろへ ▶", TREASURE).clicked() {
                        self.open(View::Maze(index + 1));
                    }
                }
                View::Own => {
                    if pill_button(ui, "ブロックで あそぶ ▶", TREASURE).clicked() {
                        action = IntroAction::Blocks;
                    }
                    if pill_button(ui, "もういちど あそぶ", TEAL).clicked() {
                        self.open(View::Own);
                    }
                    if pill_button(ui, "もっと つくる", TEAL).clicked() {
                        action = IntroAction::Workshop;
                    }
                    if ui.button("めいろを なおす").clicked() {
                        self.open(View::Make);
                    }
                }
                _ => {
                    if pill_button(ui, "じぶんの めいろを つくる ▶", TREASURE).clicked()
                    {
                        self.open(View::Make);
                    }
                }
            });
            return action;
        }

        let mut chosen = Way::ALL
            .into_iter()
            .find(|way| ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, way.key())));
        if let Some(cell) = tapped {
            chosen = chosen.or_else(|| {
                Way::ALL.into_iter().find(|way| {
                    let (dx, dy) = way.delta();
                    (cell.0 as i32, cell.1 as i32) == (spot.at.0 as i32 + dx, spot.at.1 as i32 + dy)
                })
            });
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let width = ((ui.available_width() - 30.0) / 4.0).min(84.0);
            // マスの まんなかに そろえる
            ui.add_space(((ui.available_width() - width * 4.0 - 30.0) / 2.0 - 10.0).max(0.0));
            for way in Way::ALL {
                let button = egui::Button::new(
                    RichText::new(way.label())
                        .size(26.0)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(TEAL)
                .corner_radius(14.0)
                .min_size(vec2(width, 54.0));
                let tired = self.walk.note == Some(Note::Tired);
                if ui.add_enabled(!tired, button).clicked() {
                    chosen = Some(way);
                }
            }
        });
        self.queued = chosen.or(self.queued);
        if self.walk.motion.is_none()
            && let Some(way) = self.queued.take()
        {
            self.walk.go(way, now);
            ui.ctx().request_repaint();
        }
        ui.horizontal_wrapped(|ui| {
            let moved = self.walk.steps() > 0;
            let small = |text: &str| egui::Button::new(text.to_owned()).min_size(vec2(44.0, 44.0));
            if ui.add_enabled(moved, small("ひとつ もどす")).clicked() {
                self.walk.undo();
            }
            if ui.add_enabled(moved, small("はじめから")).clicked() {
                let maze = self.walk.maze.clone();
                self.walk = Walk::new(maze, self.walk.limit.is_some());
            }
            match self.view {
                View::Own => {
                    if ui.add(small("めいろを なおす")).clicked() {
                        self.open(View::Make);
                    }
                }
                _ if self.fails < 2 => {
                    let label = if self.show_hint {
                        "ヒントを かくす"
                    } else {
                        "ヒント"
                    };
                    if ui.add(small(label)).clicked() {
                        self.show_hint = !self.show_hint;
                    }
                }
                _ => {}
            }
            // いちど つくった こは、3つの めいろを とばして もどれる
            if matches!(self.view, View::Maze(_))
                && self.save.completed
                && ui.add(small("じぶんの めいろへ")).clicked()
            {
                self.open(View::Make);
            }
        });
        action
    }

    fn cleared(&mut self) -> IntroAction {
        let action = match self.view {
            View::Maze(index) => {
                self.save.cleared = self.save.cleared.max(index + 1);
                self.save.opened = true;
                IntroAction::FoundTreasure
            }
            _ => {
                self.save.completed = true;
                IntroAction::CreatedCourse
            }
        };
        self.store();
        action
    }

    fn message(&self) -> (&'static str, VoiceCue) {
        match (self.walk.note, self.view) {
            (Some(Note::Bump), _) => (
                "そこは かべだよ。ほかの みちを さがそう。",
                VoiceCue::Guide("intro.bump"),
            ),
            (Some(Note::Locked), _) => (
                "たからばこは まだ あかないよ。わすれものは ないかな？",
                VoiceCue::Guide("intro.locked"),
            ),
            (Some(Note::Tired), _) => (
                "あるける かずが なくなったよ。どこを かえれば いいかな？",
                VoiceCue::Guide("intro.tired"),
            ),
            (Some(Note::Open), View::Own) => (
                "じぶんで つくった めいろを クリア！ だれかにも あそんで もらおう。",
                VoiceCue::Guide("intro.done"),
            ),
            (Some(Note::Open), _) => (
                "たからばこが あいた！ じぶんで みちを みつけたね！",
                VoiceCue::Guide("intro.open"),
            ),
            (None, View::Maze(index)) => {
                (TASKS[index], VoiceCue::Indexed("intro.task", index as u8))
            }
            (None, _) => (
                "きみの めいろだよ。いちばん みじかい みちで いけるかな？",
                VoiceCue::Guide("intro.own"),
            ),
        }
    }

    fn make(&mut self, ui: &mut Ui, art: &WorkshopArt, voice: &mut VoicePlayer) -> IntroAction {
        draw_pico_guide(
            ui,
            PicoMood::Normal,
            "こんどは きみが つくる ばん。かべを おいて、とおまわりの みちを つくろう。",
            voice,
            VoiceCue::Guide("intro.make"),
        );
        ui.horizontal_wrapped(|ui| {
            for (tool, label) in [
                (Tool::Wall, "かべ"),
                (Tool::Key, "カギ"),
                (Tool::Chest, "たからばこ"),
            ] {
                let button = egui::Button::new(label)
                    .selected(self.tool == tool)
                    .min_size(vec2(72.0, 44.0));
                if ui.add(button).clicked() {
                    self.tool = tool;
                }
            }
        });
        let maze = self.save.plan.maze();
        let first = maze.first();
        if let Some(cell) = draw_board(ui, art, &maze, first, PicoMood::Normal, None, false) {
            self.save.plan.put(self.tool, cell);
            self.store();
            ui.ctx().request_repaint();
        }
        let walls = self.save.plan.walls.len();
        let shortest = maze.shortest();
        let state = match shortest {
            None => "みちが ふさがっているよ。かべを おすと けせるよ。".to_owned(),
            Some(_) if walls < MIN_WALLS => {
                format!("かべを あと {}こ おこう。", MIN_WALLS - walls)
            }
            Some(steps) => {
                format!("いちばん みじかい みちは {steps}ほ。もっと ながく できるかな？")
            }
        };
        ui.label(RichText::new(state).strong().color(INK));
        ui.horizontal_wrapped(|ui| {
            let ready = shortest.is_some() && walls >= MIN_WALLS;
            let play = ui.add_enabled_ui(ready, |ui| pill_button(ui, "▶ あそんでみる", TREASURE));
            if play.inner.clicked() {
                self.open(View::Own);
            }
            let clear = egui::Button::new("かべを ぜんぶ けす").min_size(vec2(44.0, 44.0));
            if ui.add_enabled(walls > 0, clear).clicked() {
                self.save.plan.walls.clear();
                self.store();
            }
        });
        IntroAction::Stay
    }
}

fn steps_left(ui: &mut Ui, limit: usize, used: usize) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let left = limit.saturating_sub(used);
        ui.label(
            RichText::new(format!("のこり {left}ほ "))
                .strong()
                .color(INK),
        );
        for index in 0..limit {
            let (rect, _) = ui.allocate_exact_size(vec2(12.0, 18.0), egui::Sense::hover());
            let color = if index < left {
                GOLD
            } else {
                Color32::from_rgb(211, 216, 207)
            };
            ui.painter().circle(
                rect.center(),
                5.5,
                color,
                Stroke::new(1.0, Color32::from_rgb(150, 140, 100)),
            );
        }
    });
}

/// めいろを かいて、おされた マスを かえす
fn draw_board(
    ui: &mut Ui,
    art: &WorkshopArt,
    maze: &Maze,
    spot: Spot,
    mood: PicoMood,
    moving: Option<Vec2>,
    open: bool,
) -> Option<Cell> {
    let side = ((ui.available_width() - 12.0) / WIDTH as f32).min(58.0);
    let (outer, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), side * HEIGHT as f32 + 12.0),
        egui::Sense::hover(),
    );
    let board = Rect::from_center_size(
        outer.center(),
        vec2(side * WIDTH as f32, side * HEIGHT as f32),
    );
    let response = ui.interact(board, ui.id().with("first_maze"), egui::Sense::click());
    let painter = ui.painter_at(outer);
    painter.rect_filled(board.expand(6.0), 14.0, Color32::from_rgb(23, 67, 76));
    let center = |x: f32, y: f32| board.min + vec2((x + 0.5) * side, (y + 0.5) * side);
    let cell_center = |cell: Cell| center(cell.0 as f32, cell.1 as f32);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let rect = Rect::from_center_size(cell_center((x, y)), Vec2::splat(side - 3.0));
            if maze.walls.contains(&(x, y)) {
                painter.rect_filled(rect, 8.0, Color32::from_rgb(45, 104, 78));
                for (dx, dy, r) in [(-0.2, 0.1, 0.2), (0.2, 0.12, 0.2), (0.0, -0.12, 0.25)] {
                    painter.circle_filled(
                        rect.center() + vec2(dx, dy) * side,
                        r * side,
                        Color32::from_rgb(82, 152, 98),
                    );
                }
            } else {
                painter.rect_filled(rect, 8.0, Color32::from_rgb(238, 231, 201));
            }
        }
    }
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    let icon = |cell| Rect::from_center_size(cell_center(cell), Vec2::splat(side * 0.74));
    if maze.needs_key && !spot.key {
        painter.image(art.key.id(), icon(maze.key), uv, Color32::WHITE);
    }
    if let Some(gem) = maze.gem.filter(|_| !spot.gem) {
        draw_gem(&painter, cell_center(gem), side * 0.28);
    }
    let chest = icon(maze.chest);
    if open {
        let split = chest.top() + chest.height() * 0.52;
        let lift = chest.height() * 0.17;
        painter.rect_filled(
            Rect::from_center_size(
                pos2(chest.center().x, split),
                vec2(chest.width() * 0.84, lift * 2.0),
            ),
            6.0,
            GOLD,
        );
        painter.image(
            art.chest.id(),
            Rect::from_min_max(pos2(chest.left(), split), chest.max),
            Rect::from_min_max(pos2(0.0, 0.52), uv.max),
            Color32::WHITE,
        );
        painter.image(
            art.chest.id(),
            Rect::from_min_max(chest.min, pos2(chest.right(), split)).translate(vec2(0.0, -lift)),
            Rect::from_min_max(uv.min, pos2(1.0, 0.52)),
            Color32::WHITE,
        );
    } else {
        painter.image(art.chest.id(), chest, uv, Color32::WHITE);
    }
    let mut pico = moving.map_or_else(|| cell_center(spot.at), |at| center(at.x, at.y));
    if open {
        pico -= vec2(side * 0.3, 0.0);
    }
    draw_pico_avatar(&painter, pico + vec2(0.0, side * 0.08), side / 72.0, mood);
    // もっている ものを ピコの そばに みせる
    if maze.needs_key && spot.key && !open {
        painter.image(
            art.key.id(),
            Rect::from_center_size(
                pico + vec2(side * 0.3, side * 0.28),
                Vec2::splat(side * 0.36),
            ),
            uv,
            Color32::WHITE,
        );
    }
    if maze.gem.is_some() && spot.gem && !open {
        draw_gem(&painter, pico + vec2(-side * 0.3, side * 0.3), side * 0.14);
    }
    response
        .clicked()
        .then(|| response.interact_pointer_pos())
        .flatten()
        .map(|point| {
            let at = (point - board.min) / side;
            (
                (at.x.max(0.0) as usize).min(WIDTH - 1),
                (at.y.max(0.0) as usize).min(HEIGHT - 1),
            )
        })
}

fn draw_gem(painter: &egui::Painter, center: Pos2, size: f32) {
    let at = |x: f32, y: f32| center + vec2(x, y) * size;
    painter.add(egui::Shape::convex_polygon(
        vec![
            at(-0.55, -0.8),
            at(0.55, -0.8),
            at(1.0, -0.2),
            at(0.0, 1.0),
            at(-1.0, -0.2),
        ],
        Color32::from_rgb(232, 78, 128),
        Stroke::new(2.0, Color32::from_rgb(128, 28, 68)),
    ));
    painter.line_segment(
        [at(-0.9, -0.2), at(0.9, -0.2)],
        Stroke::new(1.5, Color32::from_rgb(255, 190, 212)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distance(maze: &Maze, from: Cell, to: Cell) -> usize {
        Maze {
            start: from,
            chest: to,
            gem: None,
            needs_key: false,
            ..maze.clone()
        }
        .shortest()
        .expect("connected")
    }

    #[test]
    fn every_maze_can_be_solved_but_needs_thought() {
        let [first, second, third] = MAZES.map(Maze::sample);
        // たからばこへ まっすぐ いっても、カギが ない
        assert!(distance(&first, first.start, first.chest) < first.shortest().unwrap());
        // うえの みちを えらぶと たりない
        let mut detour = second.clone();
        detour.walls.insert((0, 3));
        assert!(detour.shortest().unwrap() > second.shortest().unwrap());
        // ちかい ほうせきから とると たりない
        let gem = third.gem.unwrap();
        assert!(distance(&third, third.start, gem) < distance(&third, third.start, third.key));
        let gem_first = distance(&third, third.start, gem)
            + distance(&third, gem, third.key)
            + distance(&third, third.key, third.chest);
        assert!(gem_first > third.shortest().unwrap());
    }

    #[test]
    fn running_out_of_steps_stops_pico_and_undo_revives() {
        let mut walk = Walk::new(Maze::sample(MAZES[1]), true);
        let limit = walk.limit.unwrap();
        for step in 0..limit {
            walk.go(if step % 2 == 0 { Way::Right } else { Way::Left }, 0.0);
            walk.arrive(false);
        }
        assert!(walk.note == Some(Note::Tired));
        walk.go(Way::Down, 0.0);
        assert_eq!(walk.steps(), limit);
        walk.undo();
        assert!(walk.note.is_none());
        // かべは かぞえない
        let before = walk.steps();
        walk.go(Way::Up, 0.0);
        walk.arrive(true);
        assert_eq!(walk.steps(), before);
    }

    #[test]
    fn plans_keep_the_start_and_treasure_free() {
        let mut plan = Plan::default();
        for cell in [(0, 0), plan.key, plan.chest, (2, 0)] {
            plan.put(Tool::Wall, cell);
        }
        assert_eq!(plan.walls, [(2, 0)]);
        plan.put(Tool::Key, (2, 0));
        assert!(plan.walls.is_empty() && plan.key == (2, 0) && plan.sound());
        plan.put(Tool::Wall, (1, 0));
        plan.put(Tool::Wall, (0, 1));
        assert!(plan.maze().shortest().is_none());
    }

    #[test]
    fn old_progress_is_kept() {
        let read = |text| old_progress(&serde_json::from_str(text).unwrap());
        assert_eq!(read(r#"["Key",false]"#), (false, false));
        assert_eq!(read(r#"[{"Try":"Left"},false]"#), (false, true));
        assert_eq!(read(r#"["Key",true]"#), (true, true));
    }
}
