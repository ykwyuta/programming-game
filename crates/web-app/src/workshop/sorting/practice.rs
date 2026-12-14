//! つくりかたを おぼえる 4つの れんしゅう

use super::art::{Goods, Look, Place, Sky};
use super::engine::{Board, CORRECT, Machine, Parcel, Rule, Test, Tint, blank, rule, side_by_side};
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{card_frame, pill_button, voice_button};
use crate::workshop::{HARBOR, WorkshopArt, WorkshopBonus, WorkshopClear, WorkshopGame};
use eframe::egui::{self, RichText, Ui, vec2};

const SAVE_KEY: &str = "joho-sorting-machine-v1";

struct Problem {
    title: &'static str,
    task: &'static str,
    parcels: &'static [(Parcel, usize)],
    choices: &'static [Test],
    start: &'static [Rule],
    weighs: bool,
}

const fn light(tint: Tint) -> Parcel {
    Parcel { tint, heavy: false }
}

const fn heavy(tint: Tint) -> Parcel {
    Parcel { tint, heavy: true }
}

const RED: Test = Test::Tint(Tint::Red);
const BLUE: Test = Test::Tint(Tint::Blue);

const PROBLEMS: [Problem; 4] = [
    Problem {
        title: "いろで わける",
        task: "ふねに かいてある えと おなじに、はこを のせたいな。1の ふねに のせるのは、なにいろ？",
        parcels: &[
            (light(Tint::Red), 0),
            (light(Tint::Blue), 1),
            (light(Tint::Red), 0),
            (light(Tint::Blue), 1),
        ],
        choices: &[RED, BLUE],
        start: &[blank(0)],
        weighs: false,
    },
    Problem {
        title: "なにで わける？",
        task: "こんどは いろが まざっているよ。1の ふねの はこは、なにが おなじかな？",
        parcels: &[
            (heavy(Tint::Red), 0),
            (light(Tint::Blue), 1),
            (light(Tint::Red), 1),
            (heavy(Tint::Blue), 0),
        ],
        choices: &[RED, BLUE, Test::Heavy, Test::Light],
        start: &[blank(0)],
        weighs: true,
    },
    Problem {
        title: "ルールを 2つ",
        task: "ふねが 3つに なったよ。ルールを 2つ つくろう。どれにも あわない はこは、3の ふねに いくよ。",
        parcels: &[
            (light(Tint::Red), 0),
            (light(Tint::Yellow), 2),
            (light(Tint::Blue), 1),
            (light(Tint::Green), 2),
            (light(Tint::Red), 0),
            (light(Tint::Blue), 1),
        ],
        choices: &[RED, BLUE, Test::Tint(Tint::Yellow), Test::Tint(Tint::Green)],
        start: &[blank(0), blank(1)],
        weighs: false,
    },
    Problem {
        title: "じゅんばんが だいじ",
        task: "この マシンは、どこか おかしいみたい。スタートで うごきを みて、なおしてみよう。",
        parcels: &[
            (light(Tint::Red), 0),
            (heavy(Tint::Red), 1),
            (light(Tint::Blue), 2),
            (heavy(Tint::Blue), 1),
            (light(Tint::Red), 0),
        ],
        choices: &[RED, BLUE, Test::Heavy, Test::Light],
        start: &[rule(RED, 0), rule(Test::Heavy, 1)],
        weighs: true,
    },
];

/// ルールの じゅんばんを なおす おだい
const ORDER_PROBLEM: usize = 3;

impl Problem {
    fn board(&self) -> Board {
        Board {
            parcels: self.parcels.to_vec(),
            choices: self.choices.to_vec(),
            places: self.start.len() + 1,
            weighs: self.weighs,
            look: Look {
                goods: Goods::Boxes,
                place: Place::Boats,
                sky: Sky::Day,
            },
        }
    }
}

enum Next {
    Problem(usize),
    Make,
}

pub(super) struct Practice {
    pub problem: usize,
    machine: Machine,
    reported: bool,
    cleared: [bool; PROBLEMS.len()],
}

impl Default for Practice {
    fn default() -> Self {
        let mut practice = Self {
            problem: 0,
            machine: Machine::default(),
            reported: false,
            cleared: crate::storage::read(SAVE_KEY).unwrap_or_default(),
        };
        practice.open(0);
        practice
    }
}

impl Practice {
    pub fn started(&self) -> bool {
        self.cleared.contains(&true)
    }

    /// まだ クリアしていない おだいから はじめる
    pub fn open_next(&mut self) {
        let next = self.cleared.iter().position(|cleared| !cleared);
        self.open(next.unwrap_or(0));
    }

    fn open(&mut self, problem: usize) {
        self.problem = problem;
        self.machine.load(PROBLEMS[problem].start.to_vec());
        self.reported = false;
    }

    /// 2つめが true なら「じぶんの ゲーム」へ すすむ
    pub fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
    ) -> (Option<WorkshopClear>, bool) {
        let problem = &PROBLEMS[self.problem];
        let board = problem.board();
        let outcome = self.machine.outcome(ui, &board);
        let mut next = None;
        ui.horizontal_wrapped(|ui| {
            for (index, cleared) in self.cleared.into_iter().enumerate() {
                let star = if cleared { " ★" } else { "" };
                let tab = egui::Button::new(format!("{}{star}", index + 1))
                    .selected(index == self.problem)
                    .min_size(vec2(52.0, 44.0));
                if ui.add(tab).clicked() {
                    next = Some(Next::Problem(index));
                }
            }
        });

        let task_cue = VoiceCue::Indexed("sorting.task", self.problem as u8);
        voice.guide(match outcome {
            None => task_cue,
            Some(None) => VoiceCue::Clear,
            Some(_) if self.problem == ORDER_PROBLEM => VoiceCue::Guide("sorting.order"),
            Some(_) => VoiceCue::Guide("sorting.miss"),
        });
        ui.horizontal(|ui| {
            voice_button(ui, voice, task_cue, "▶ きく");
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("{}. {}", self.problem + 1, problem.title))
                        .size(20.0)
                        .strong()
                        .color(HARBOR),
                );
                ui.add(egui::Label::new(RichText::new(problem.task).size(16.0)).wrap());
            });
        });
        ui.add_space(6.0);

        match outcome {
            None => self.reported = false,
            Some(Some(_)) => {}
            Some(None) if self.reported => {}
            Some(None) => {
                self.reported = true;
                let clear = self.record_clear();
                ui.ctx().request_repaint();
                self.stage(ui, art, &board, outcome, &mut next);
                return (Some(clear), false);
            }
        }
        self.stage(ui, art, &board, outcome, &mut next);
        match next {
            Some(Next::Problem(index)) => {
                self.open(index);
                ui.ctx().request_repaint();
                (None, false)
            }
            Some(Next::Make) => (None, true),
            None => (None, false),
        }
    }

    fn stage(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        board: &Board,
        outcome: Option<Option<usize>>,
        next: &mut Option<Next>,
    ) {
        let problem = self.problem;
        side_by_side(
            ui,
            &mut self.machine,
            |machine, ui| {
                machine.scene(ui, art, board, "この えと おなじに のせたい", true);
                if let Some(mistake) = outcome {
                    let chosen = result(ui, machine, board, problem, mistake);
                    *next = chosen.or(next.take());
                }
            },
            |machine, ui| machine.panel(ui, board, "マシンの ルールを きめる", "▶ スタート"),
        );
    }

    fn record_clear(&mut self) -> WorkshopClear {
        self.cleared[self.problem] = true;
        crate::storage::write(SAVE_KEY, &self.cleared);
        WorkshopClear {
            game: WorkshopGame::Sorting,
            tested_project: false,
            changed_project: false,
            bonus: self
                .cleared
                .iter()
                .all(|cleared| *cleared)
                .then_some(WorkshopBonus::AllSorted),
        }
    }
}

fn result(
    ui: &mut Ui,
    machine: &Machine,
    board: &Board,
    problem: usize,
    mistake: Option<usize>,
) -> Option<Next> {
    let mut next = None;
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        if let Some(index) = mistake {
            machine.explain(ui, board, index);
            ui.label(if problem == ORDER_PROBLEM {
                "マシンは うえの ルールから しらべて、さいしょに あった ふねに のせるよ。じゅんばんを かえると どうなる？"
            } else {
                "ルールを なおして、もういちど スタートしよう。"
            });
            return;
        }
        ui.label(
            RichText::new("ぜんぶ えと おなじに のったよ！")
                .size(20.0)
                .strong()
                .color(CORRECT),
        );
        if problem + 1 < PROBLEMS.len() {
            if pill_button(ui, "つぎの れんしゅうへ ▶", HARBOR).clicked() {
                next = Some(Next::Problem(problem + 1));
            }
        } else {
            ui.label("しくみは ばっちり！ こんどは きみが もんだいを つくる ばんだよ。");
            if pill_button(ui, "じぶんの ゲームを つくる ▶", HARBOR).clicked() {
                next = Some(Next::Make);
            }
        }
    });
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_problem_starts_unsolved_and_can_be_solved() {
        for problem in &PROBLEMS {
            let board = problem.board();
            assert!(board.first_mistake(problem.start).is_some());
            assert!(!board.solutions().is_empty(), "{}", problem.title);
            for place in 0..board.places {
                assert!(problem.parcels.iter().any(|&(_, goal)| goal == place));
            }
        }
    }

    #[test]
    fn the_last_problem_is_only_solved_by_checking_weight_first() {
        let problem = &PROBLEMS[ORDER_PROBLEM];
        let mut swapped = problem.start.to_vec();
        swapped.swap(0, 1);
        assert_eq!(problem.board().solutions(), [swapped]);
    }
}
