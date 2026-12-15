//! ブロックの 1〜4問目。目的だけを見せて、予想・実行・修正で解くパズル。

use scratch_ast::{Expr, HatBlock, ProjectDef, Script, Stmt, StmtKind};
use scratch_vm::ScratchVm;

pub const GRASS: &str = "そうげん";
pub const FOREST: &str = "もり";
pub const HELLO: &str = "こんにちは！";
type Point = (f64, f64);

/// 1問目：1マスは 60歩
pub const ROCK_GRID: f64 = 60.0;
pub const ROCK_GOAL: Point = (0.0, 0.0);
pub const ROCKS: [Point; 4] = [(0.0, -60.0), (60.0, 0.0), (-120.0, 60.0), (120.0, -60.0)];

/// 3問目：とび石の間は 40歩。曲がるまでに進む数は 4・3・5
pub const STONE_GAP: f64 = 40.0;
pub const STONE_LEGS: [usize; 3] = [4, 3, 5];

/// 4問目：目もりは 50ごと
pub const MAP_GRID: f64 = 50.0;
pub const MAP_KEY: Point = (-150.0, 50.0);
pub const MAP_CHEST: Point = (100.0, -50.0);

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub forest: bool,
    pub hat: bool,
    pub hello: bool,
}

/// 2問目のお手本。1つの命令で、1枚ずつ変わる
pub const LOOKS: [Look; 4] = [
    Look {
        forest: false,
        hat: true,
        hello: false,
    },
    Look {
        forest: true,
        hat: true,
        hello: false,
    },
    Look {
        forest: true,
        hat: false,
        hello: false,
    },
    Look {
        forest: true,
        hat: false,
        hello: true,
    },
];

pub fn stones() -> Vec<Point> {
    let mut at = start(3);
    let mut stones = vec![at];
    for (leg, count) in STONE_LEGS.into_iter().enumerate() {
        for _ in 0..count {
            if leg == 1 {
                at.1 += STONE_GAP;
            } else {
                at.0 += STONE_GAP;
            }
            stones.push(at);
        }
    }
    stones
}

fn start(step: u8) -> Point {
    match step {
        1 => (-120.0, -60.0),
        3 => (-180.0, -60.0),
        _ => (0.0, 0.0),
    }
}

/// 使えるブロック。答えに要らないものも混ぜる
pub fn choices(step: u8) -> Vec<StmtKind> {
    let turns = [
        StmtKind::TurnLeft(Expr::num(90.0)),
        StmtKind::TurnRight(Expr::num(90.0)),
    ];
    match step {
        1 => [StmtKind::MoveSteps(Expr::num(ROCK_GRID))]
            .into_iter()
            .chain(turns)
            .chain([StmtKind::NextCostume])
            .collect(),
        2 => vec![
            StmtKind::SwitchBackdrop(Expr::text(FOREST)),
            StmtKind::SwitchBackdrop(Expr::text(GRASS)),
            StmtKind::NextCostume,
            StmtKind::Say {
                message: Expr::text(HELLO),
            },
        ],
        3 => [StmtKind::Repeat {
            times: Expr::num(2.0),
            body: vec![Stmt::new("", StmtKind::MoveSteps(Expr::num(STONE_GAP)))],
        }]
        .into_iter()
        .chain(turns)
        .collect(),
        _ => vec![StmtKind::GoToXY {
            x: Expr::num(0.0),
            y: Expr::num(0.0),
        }],
    }
}

pub fn texts(step: u8) -> (&'static str, &'static str) {
    match step {
        1 => (
            "いわを よけて、★まで いこう。ブロックを ならべてから スタートだよ。",
            "すすむのは、ピコが むいている ほう。ピコに なった つもりで、むきを かえてみよう。",
        ),
        2 => (
            "おてほんの えと おなじ じゅんばんで、へんしん しよう。",
            "ひとつ まえの えと くらべて、なにが かわったか さがそう。",
        ),
        3 => (
            "とびいしの うえを とおって、★まで いこう。なんかい すすむ？",
            "ピコが いま いる いしは かぞえないよ。まがる ところまで、いくつ あるかな？",
        ),
        _ => (
            "カギを とってから、たからばこへ いこう。ばしょは めもりで しらべてね。",
            "よこの めもりが x、たての めもりが y だよ。0より ひだりと したは、マイナスに なるよ。",
        ),
    }
}

pub fn project(step: u8, blocks: &[Stmt]) -> ProjectDef {
    let mut project = ProjectDef::default();
    let pico = &mut project.sprites[0];
    (pico.x, pico.y) = start(step);
    pico.scripts.push(Script {
        hat: HatBlock::WhenFlagClicked,
        body: blocks.to_vec(),
    });
    project
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Cleared,
    /// 岩にぶつかった
    Rock,
    /// とび石から落ちた
    Water,
    /// ステージの外に出た
    Outside,
    /// ゴールまで届いていない
    Short,
    /// お手本とちがう
    Different,
    /// 鍵を取っていない
    NoKey,
}

/// 1回の実行の記録。1命令ごとに `observe` を呼ぶ
#[derive(Clone, Debug)]
pub struct Attempt {
    step: u8,
    at: Point,
    seen_steps: usize,
    pub looks: Vec<Look>,
    pub has_key: bool,
    pub crash: Option<Outcome>,
}

impl Attempt {
    pub fn new(step: u8) -> Self {
        Self {
            step,
            at: start(step),
            seen_steps: 0,
            looks: Vec::new(),
            has_key: false,
            crash: None,
        }
    }

    pub fn observe(&mut self, vm: &ScratchVm) {
        let Some(pico) = vm.sprites.first() else {
            return;
        };
        if self.crash.is_some() || vm.executed_steps as usize == self.seen_steps {
            return;
        }
        self.seen_steps = vm.executed_steps as usize;
        let from = self.at;
        self.at = (pico.x, pico.y);
        match self.step {
            1 => {
                if ROCKS.iter().any(|&rock| near(self.at, rock)) {
                    self.crash = Some(Outcome::Rock);
                    // 岩の手前で止まって見せる
                    self.at = (
                        from.0 + (self.at.0 - from.0) * 0.45,
                        from.1 + (self.at.1 - from.1) * 0.45,
                    );
                } else if self.at.0.abs() > 200.0 || self.at.1.abs() > 80.0 {
                    self.crash = Some(Outcome::Outside);
                }
            }
            2 => self.looks.push(Look {
                forest: vm.backdrop == FOREST,
                hat: pico.current_costume % 2 == 1,
                hello: pico.speech.is_some(),
            }),
            3 => {
                if !stones().into_iter().any(|stone| near(self.at, stone)) {
                    self.crash = Some(Outcome::Water);
                }
            }
            _ => self.has_key |= near(self.at, MAP_KEY),
        }
    }

    /// 絵に出すピコの位置
    pub fn position(&self) -> Point {
        self.at
    }

    pub fn outcome(&self) -> Outcome {
        if let Some(crash) = self.crash {
            return crash;
        }
        let cleared = match self.step {
            1 => near(self.at, ROCK_GOAL),
            2 if self.looks != LOOKS => return Outcome::Different,
            2 => true,
            3 => stones().last().is_some_and(|&goal| near(self.at, goal)),
            _ if near(self.at, MAP_CHEST) && !self.has_key => return Outcome::NoKey,
            _ => near(self.at, MAP_CHEST),
        };
        if cleared {
            Outcome::Cleared
        } else {
            Outcome::Short
        }
    }
}

fn near(a: Point, b: Point) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) < 5.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(step: u8, kinds: Vec<StmtKind>) -> Outcome {
        let blocks: Vec<_> = kinds
            .into_iter()
            .enumerate()
            .map(|(index, kind)| Stmt::new(index.to_string(), kind))
            .collect();
        let mut vm = ScratchVm::from_project(&project(step, &blocks));
        vm.start_green_flag();
        let mut attempt = Attempt::new(step);
        for _ in 0..500 {
            vm.step_frame_with_budget(0.1, 1);
            attempt.observe(&vm);
        }
        assert!(!vm.is_running());
        attempt.outcome()
    }

    fn pick(step: u8, order: &[usize]) -> Vec<StmtKind> {
        let choices = choices(step);
        order.iter().map(|&index| choices[index].clone()).collect()
    }

    fn times(count: usize) -> StmtKind {
        let StmtKind::Repeat { body, .. } = choices(3).remove(0) else {
            unreachable!()
        };
        StmtKind::Repeat {
            times: Expr::num(count as f64),
            body,
        }
    }

    fn go((x, y): Point) -> StmtKind {
        StmtKind::GoToXY {
            x: Expr::num(x),
            y: Expr::num(y),
        }
    }

    #[test]
    fn rocks_must_be_avoided() {
        assert_eq!(run(1, pick(1, &[0, 1, 0, 2, 0])), Outcome::Cleared);
        assert_eq!(run(1, pick(1, &[1, 0, 2, 0, 0])), Outcome::Cleared);
        assert_eq!(run(1, pick(1, &[0, 0, 1, 0])), Outcome::Rock);
        assert_eq!(run(1, pick(1, &[2, 0])), Outcome::Outside);
        assert_eq!(run(1, pick(1, &[0, 1, 0])), Outcome::Short);
    }

    #[test]
    fn changes_must_follow_the_sample() {
        assert_eq!(run(2, pick(2, &[2, 0, 2, 3])), Outcome::Cleared);
        // さいごの えが おなじでも、じゅんばんが ちがう
        assert_eq!(run(2, pick(2, &[0, 2, 2, 3])), Outcome::Different);
        assert_eq!(run(2, pick(2, &[2, 0])), Outcome::Different);
    }

    #[test]
    fn stones_must_be_counted() {
        let [left, right] = [1, 2].map(|index| choices(3)[index].clone());
        let path =
            |[a, b, c]: [usize; 3]| vec![times(a), left.clone(), times(b), right.clone(), times(c)];
        assert_eq!(run(3, path(STONE_LEGS)), Outcome::Cleared);
        assert_eq!(run(3, path([5, 3, 5])), Outcome::Water);
        assert_eq!(run(3, path([4, 2, 5])), Outcome::Water);
        assert_eq!(run(3, path([4, 3, 4])), Outcome::Short);
    }

    #[test]
    fn key_comes_before_the_chest() {
        assert_eq!(run(4, vec![go(MAP_KEY), go(MAP_CHEST)]), Outcome::Cleared);
        assert_eq!(run(4, vec![go(MAP_CHEST)]), Outcome::NoKey);
        assert_eq!(run(4, vec![go(MAP_CHEST), go(MAP_KEY)]), Outcome::Short);
        assert_eq!(
            run(4, vec![go((150.0, 50.0)), go(MAP_CHEST)]),
            Outcome::NoKey
        );
    }

    #[test]
    fn pressing_every_block_once_never_clears() {
        for step in 1..=4 {
            let all: Vec<_> = (0..choices(step).len()).collect();
            assert_ne!(run(step, pick(step, &all)), Outcome::Cleared, "{step}");
            assert_ne!(run(step, Vec::new()), Outcome::Cleared, "{step}");
        }
    }
}
