//! しわけマシン: ふねの ルールを くむと、マシンが はこを じどうで はこぶ（条件分岐の遊び）

use super::{HARBOR, WorkshopArt, WorkshopBonus, WorkshopClear, WorkshopGame, project_header};
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{
    INK, MUTED, card_frame, highlight_target, number_badge, pill_button, voice_button,
};
use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, RichText, Stroke, Ui, vec2,
};

const SAVE_KEY: &str = "joho-sorting-machine-v1";
const CHECK_SECONDS: f64 = 0.45;
const MOVE_SECONDS: f64 = 0.5;
const GOLD: Color32 = Color32::from_rgb(242, 171, 40);
const CORRECT: Color32 = Color32::from_rgb(35, 135, 85);
const WRONG: Color32 = Color32::from_rgb(196, 52, 52);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Tint {
    Red,
    Blue,
    Yellow,
    Green,
}

impl Tint {
    fn label(self) -> &'static str {
        match self {
            Self::Red => "あか",
            Self::Blue => "あお",
            Self::Yellow => "きいろ",
            Self::Green => "みどり",
        }
    }

    fn color(self) -> Color32 {
        match self {
            Self::Red => Color32::from_rgb(214, 69, 65),
            Self::Blue => Color32::from_rgb(45, 112, 196),
            Self::Yellow => Color32::from_rgb(245, 197, 66),
            Self::Green => Color32::from_rgb(58, 150, 88),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Parcel {
    tint: Tint,
    heavy: bool,
}

const fn light(tint: Tint) -> Parcel {
    Parcel { tint, heavy: false }
}

const fn heavy(tint: Tint) -> Parcel {
    Parcel { tint, heavy: true }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Test {
    Tint(Tint),
    Heavy,
    Light,
}

impl Test {
    fn passes(self, parcel: Parcel) -> bool {
        match self {
            Self::Tint(tint) => parcel.tint == tint,
            Self::Heavy => parcel.heavy,
            Self::Light => !parcel.heavy,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Tint(tint) => tint.label(),
            Self::Heavy => "おもい",
            Self::Light => "かるい",
        }
    }

    fn color(self) -> Color32 {
        match self {
            Self::Tint(tint) => tint.color(),
            Self::Heavy => Color32::from_rgb(92, 78, 70),
            Self::Light => Color32::from_rgb(205, 196, 180),
        }
    }
}

/// 「もし test なら ship へ」。test が まだ ないうちは、どの はこも とおさない
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Rule {
    test: Option<Test>,
    ship: usize,
}

const fn blank(ship: usize) -> Rule {
    Rule { test: None, ship }
}

const fn rule(test: Test, ship: usize) -> Rule {
    Rule {
        test: Some(test),
        ship,
    }
}

struct Problem {
    title: &'static str,
    task: &'static str,
    /// はこと、のせたい ふね
    parcels: &'static [(Parcel, usize)],
    choices: &'static [Test],
    start: &'static [Rule],
    weighs: bool,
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
    fn ships(&self) -> usize {
        self.start.len() + 1
    }
}

/// うえから じゅんに しらべ、さいしょに あった ルールの ばんごうを かえす
fn matching_rule(rules: &[Rule], parcel: Parcel) -> Option<usize> {
    rules
        .iter()
        .position(|rule| rule.test.is_some_and(|test| test.passes(parcel)))
}

fn destination(rules: &[Rule], parcel: Parcel) -> usize {
    matching_rule(rules, parcel).map_or(rules.len(), |index| rules[index].ship)
}

fn first_mistake(problem: &Problem, rules: &[Rule]) -> Option<usize> {
    problem
        .parcels
        .iter()
        .position(|&(parcel, goal)| destination(rules, parcel) != goal)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    /// この ばんごうの ルールを しらべている（さいごは「どれも ちがうなら」）
    Check(usize),
    Move(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    delivered: usize,
    action: Option<Action>,
}

fn frame_at(problem: &Problem, rules: &[Rule], mut elapsed: f64) -> Frame {
    for (index, &(parcel, _)) in problem.parcels.iter().enumerate() {
        let checks = matching_rule(rules, parcel).unwrap_or(rules.len()) + 1;
        let checking = checks as f64 * CHECK_SECONDS;
        if elapsed < checking {
            let row = ((elapsed / CHECK_SECONDS) as usize).min(checks - 1);
            return Frame {
                delivered: index,
                action: Some(Action::Check(row)),
            };
        }
        elapsed -= checking;
        if elapsed < MOVE_SECONDS {
            return Frame {
                delivered: index,
                action: Some(Action::Move((elapsed / MOVE_SECONDS) as f32)),
            };
        }
        elapsed -= MOVE_SECONDS;
    }
    Frame {
        delivered: problem.parcels.len(),
        action: None,
    }
}

pub(super) struct SortingMachine {
    problem: usize,
    rules: Vec<Rule>,
    started_at: Option<f64>,
    reported: bool,
    cleared: [bool; PROBLEMS.len()],
}

impl Default for SortingMachine {
    fn default() -> Self {
        Self {
            problem: 0,
            rules: PROBLEMS[0].start.to_vec(),
            started_at: None,
            reported: false,
            cleared: crate::storage::read(SAVE_KEY).unwrap_or_default(),
        }
    }
}

impl SortingMachine {
    pub(super) fn problem(&self) -> usize {
        self.problem
    }

    /// まだ クリアしていない おだいから はじめる
    pub(super) fn open_next(&mut self) {
        let next = self.cleared.iter().position(|cleared| !cleared);
        self.open(next.unwrap_or(0));
    }

    fn open(&mut self, problem: usize) {
        self.problem = problem;
        self.rules = PROBLEMS[problem].start.to_vec();
        self.stop();
    }

    fn stop(&mut self) {
        self.started_at = None;
        self.reported = false;
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
    ) -> Option<WorkshopClear> {
        let problem = &PROBLEMS[self.problem];
        let now = ui.input(|input| input.time);
        let frame = self
            .started_at
            .map(|start| frame_at(problem, &self.rules, now - start));
        let finished = frame.is_some_and(|frame| frame.action.is_none());
        let running = frame.is_some() && !finished;
        let mistake = first_mistake(problem, &self.rules);
        if running {
            ui.ctx().request_repaint();
        }

        project_header(ui, "しわけマシン", &art.wharf, HARBOR);
        let mut opened = None;
        ui.horizontal_wrapped(|ui| {
            for (index, cleared) in self.cleared.into_iter().enumerate() {
                let star = if cleared { " ★" } else { "" };
                let tab = egui::Button::new(format!("{}{star}", index + 1))
                    .selected(index == self.problem)
                    .min_size(vec2(52.0, 44.0));
                if ui.add(tab).clicked() {
                    opened = Some(index);
                }
            }
        });

        let task_cue = VoiceCue::Indexed("sorting.task", self.problem as u8);
        voice.guide(match (finished, mistake) {
            (false, _) => task_cue,
            (true, None) => VoiceCue::Clear,
            (true, Some(_)) if self.problem == ORDER_PROBLEM => VoiceCue::Guide("sorting.order"),
            (true, Some(_)) => VoiceCue::Guide("sorting.miss"),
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

        let mut clear = None;
        if finished && mistake.is_none() && !self.reported {
            self.reported = true;
            clear = Some(self.record_clear());
        }
        let outcome = finished.then_some(mistake);
        let next = if ui.available_width() >= 760.0 {
            ui.columns(2, |columns| {
                self.scene(&mut columns[0], art, frame);
                let next = outcome.is_some_and(|mistake| self.result(&mut columns[0], mistake));
                self.machine(&mut columns[1], frame, running);
                next
            })
        } else {
            let top = ui.cursor().min;
            self.scene(ui, art, frame);
            let next = outcome.is_some_and(|mistake| self.result(ui, mistake));
            // スマホでは、スタートしたら ふねが みえる ところまで もどす
            if self.machine(ui, frame, running) {
                let target = Rect::from_min_size(top, vec2(10.0, 10.0));
                ui.scroll_to_rect(target, Some(egui::Align::TOP));
            }
            next
        };
        if next {
            opened = Some((self.problem + 1) % PROBLEMS.len());
        }
        if let Some(index) = opened {
            self.open(index);
            ui.ctx().request_repaint();
        }
        clear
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

    /// うえに ならんだ はこと、のせたい はこが かいてある ふね
    fn scene(&self, ui: &mut Ui, art: &WorkshopArt, frame: Option<Frame>) {
        const QUEUE: f32 = 66.0;
        const ROW: f32 = 74.0;
        const BOAT: f32 = 92.0;
        let problem = &PROBLEMS[self.problem];
        card_frame().show(ui, |ui| {
            let width = ui.available_width();
            ui.set_width(width);
            heading(ui, "この えと おなじに のせたい");

            let (area, _) = ui.allocate_exact_size(
                vec2(width, QUEUE + (ROW + 6.0) * problem.ships() as f32),
                egui::Sense::hover(),
            );
            let painter = ui.painter_at(area);
            let pitch = ((width - BOAT - 4.0) / problem.parcels.len() as f32).min(62.0);
            let size = (pitch - 6.0).min(52.0);
            let column = |index: usize| area.left() + BOAT + pitch * (index as f32 + 0.5);

            let belt = Rect::from_min_size(area.min, vec2(width, QUEUE - 6.0));
            painter.rect_filled(belt, 10.0, Color32::from_rgb(226, 222, 210));
            painter.text(
                belt.left_center() + vec2(10.0, 0.0),
                Align2::LEFT_CENTER,
                "はこぶ はこ",
                FontId::proportional(14.0),
                INK,
            );
            let ship_row = |ship: usize| {
                Rect::from_min_size(
                    area.min + vec2(0.0, QUEUE + (ROW + 6.0) * ship as f32),
                    vec2(width, ROW),
                )
            };
            let slot_at =
                |ship: usize, slot: usize| Pos2::new(column(slot), ship_row(ship).center().y);

            for ship in 0..problem.ships() {
                let row = ship_row(ship);
                painter.rect_filled(row, 10.0, Color32::from_rgb(206, 232, 235));
                painter.image(
                    art.boat.id(),
                    Rect::from_center_size(
                        Pos2::new(row.left() + 50.0, row.center().y),
                        vec2(72.0, 56.0),
                    ),
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                let badge = row.left_top() + vec2(16.0, 16.0);
                painter.circle_filled(badge, 12.0, HARBOR);
                painter.text(
                    badge,
                    Align2::CENTER_CENTER,
                    ship + 1,
                    FontId::proportional(15.0),
                    Color32::WHITE,
                );
            }

            // あっている はこは えの うえに、ちがう はこは その みぎに つむ
            let mut used = vec![0; problem.ships()];
            let mut take = |ship: usize| {
                used[ship] += 1;
                slot_at(ship, used[ship] - 1)
            };
            let wanted: Vec<Pos2> = problem
                .parcels
                .iter()
                .map(|&(_, goal)| take(goal))
                .collect();
            for (&(parcel, _), &at) in problem.parcels.iter().zip(&wanted) {
                draw_parcel(&painter, at, size, parcel, problem.weighs, 0.38);
            }
            for (index, &(parcel, goal)) in problem.parcels.iter().enumerate() {
                let ship = destination(&self.rules, parcel);
                let correct = ship == goal;
                let end = if correct { wanted[index] } else { take(ship) };
                let home = Pos2::new(column(index), belt.center().y);
                let action = frame
                    .filter(|frame| frame.delivered == index)
                    .and_then(|frame| frame.action);
                let delivered = frame.is_some_and(|frame| index < frame.delivered);
                let at = match action {
                    _ if delivered => end,
                    Some(Action::Move(phase)) => {
                        home.lerp(end, phase * phase * (3.0 - 2.0 * phase))
                    }
                    _ => home,
                };
                if matches!(action, Some(Action::Check(_))) {
                    let ring = Rect::from_center_size(home, egui::Vec2::splat(size + 6.0));
                    painter.rect_filled(ring, 8.0, GOLD);
                }
                draw_parcel(&painter, at, size, parcel, problem.weighs, 1.0);
                if delivered {
                    draw_mark(&painter, at + vec2(size * 0.36, -size * 0.36), correct);
                }
            }
        });
    }

    /// ルールを くむ パネル。スタートが おされたら true
    fn machine(&mut self, ui: &mut Ui, frame: Option<Frame>, running: bool) -> bool {
        let problem = &PROBLEMS[self.problem];
        let checking = frame.and_then(|frame| match frame.action? {
            Action::Check(row) => Some((row, problem.parcels[frame.delivered].0)),
            Action::Move(_) => None,
        });
        let mut started = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            heading(ui, "マシンの ルールを きめる");
            let mut edited = false;
            let mut swap = false;
            for (index, rule) in self.rules.iter_mut().enumerate() {
                let checked = checking
                    .filter(|&(row, _)| row == index)
                    .map(|(_, parcel)| parcel);
                rule_frame(checked.is_some()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("もし").size(18.0).strong());
                        chip(ui, rule.test);
                        ui.label(RichText::new("なら").size(18.0).strong());
                        number_badge(ui, rule.ship + 1, HARBOR);
                        ui.label(RichText::new("の ふね").size(18.0).strong());
                        if let Some(parcel) = checked {
                            let hit = rule.test.is_some_and(|test| test.passes(parcel));
                            let (text, color) = if hit {
                                ("あった！", CORRECT)
                            } else {
                                ("ちがう", WRONG)
                            };
                            ui.label(RichText::new(text).size(17.0).strong().color(color));
                        }
                    });
                    ui.add_enabled_ui(!running, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for &test in problem.choices {
                                let response = pill_button(ui, test.label(), test.color());
                                if rule.test == Some(test) {
                                    highlight_target(ui, &response);
                                } else if response.clicked() {
                                    rule.test = Some(test);
                                    edited = true;
                                }
                            }
                        });
                        if index > 0 {
                            let button = egui::Button::new("▲ この ルールを さきに しらべる")
                                .min_size(vec2(44.0, 44.0));
                            swap |= ui.add(button).clicked();
                        }
                    });
                });
            }
            if swap {
                self.rules.swap(0, 1);
                edited = true;
            }
            let fallback = checking.is_some_and(|(row, _)| row == self.rules.len());
            rule_frame(fallback).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("どれも ちがうなら").size(18.0).strong());
                    number_badge(ui, problem.ships(), HARBOR);
                    ui.label(RichText::new("の ふね").size(18.0).strong());
                });
            });
            if edited {
                self.stop();
                ui.ctx().request_repaint();
            }
            ui.add_space(4.0);
            if running {
                if pill_button(ui, "■ とめる", MUTED).clicked() {
                    self.stop();
                }
                return;
            }
            let ready = self.rules.iter().all(|rule| rule.test.is_some());
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(ready, |ui| {
                    if pill_button(ui, "▶ スタート", GOLD).clicked() {
                        self.started_at = Some(ui.input(|input| input.time));
                        self.reported = false;
                        started = true;
                        ui.ctx().request_repaint();
                    }
                });
                if !ready {
                    ui.colored_label(MUTED, "「？」に いれる ものを えらんでね。");
                }
            });
        });
        started
    }

    /// けっか。つぎの おだいへ すすむなら true
    fn result(&self, ui: &mut Ui, mistake: Option<usize>) -> bool {
        let problem = &PROBLEMS[self.problem];
        let mut next = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let Some(index) = mistake else {
                ui.label(
                    RichText::new("ぜんぶ えと おなじに のったよ！")
                        .size(20.0)
                        .strong()
                        .color(CORRECT),
                );
                let label = if self.problem + 1 < PROBLEMS.len() {
                    "つぎの おだいへ ▶"
                } else {
                    "さいしょの おだいへ ▶"
                };
                next = pill_button(ui, label, HARBOR).clicked();
                return;
            };
            let (parcel, goal) = problem.parcels[index];
            let weight = match (problem.weighs, parcel.heavy) {
                (false, _) => "",
                (true, true) => "おもい ",
                (true, false) => "かるい ",
            };
            ui.label(
                RichText::new(format!(
                    "{}の {weight}はこが {}の ふねに のったよ。のせたいのは {}の ふね。",
                    parcel.tint.label(),
                    destination(&self.rules, parcel) + 1,
                    goal + 1
                ))
                .size(18.0)
                .strong()
                .color(WRONG),
            );
            ui.label(if self.problem == ORDER_PROBLEM {
                "マシンは うえの ルールから しらべて、さいしょに あった ふねに のせるよ。じゅんばんを かえると どうなる？"
            } else {
                "ルールを なおして、もういちど スタートしよう。"
            });
        });
        next
    }
}

fn heading(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(18.0).strong().color(INK));
}

fn rule_frame(active: bool) -> egui::Frame {
    let (fill, border) = if active {
        (Color32::from_rgb(255, 243, 207), GOLD)
    } else {
        (Color32::from_rgb(238, 245, 244), Color32::TRANSPARENT)
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(3.0, border))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::same(8))
}

fn ink_on(fill: Color32) -> Color32 {
    if fill.r() > 190 && fill.g() > 170 {
        INK
    } else {
        Color32::WHITE
    }
}

fn chip(ui: &mut Ui, test: Option<Test>) {
    let (text, fill) = test.map_or(("？", Color32::WHITE), |test| (test.label(), test.color()));
    let (rect, _) = ui.allocate_exact_size(vec2(74.0, 34.0), egui::Sense::hover());
    ui.painter().rect(
        rect,
        8.0,
        fill,
        Stroke::new(2.0, MUTED),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(18.0),
        ink_on(fill),
    );
}

/// おもい はこは おおきく、かるい はこは ちいさく かく
fn draw_parcel(
    painter: &Painter,
    center: Pos2,
    size: f32,
    parcel: Parcel,
    weighs: bool,
    opacity: f32,
) {
    let side = if weighs && !parcel.heavy {
        size * 0.76
    } else {
        size
    };
    let rect = Rect::from_center_size(center, egui::Vec2::splat(side));
    let fill = parcel.tint.color();
    painter.rect(
        rect,
        side * 0.14,
        fill.gamma_multiply(opacity),
        Stroke::new(2.0, INK.gamma_multiply(opacity)),
        egui::StrokeKind::Inside,
    );
    let tape = Rect::from_min_size(
        rect.left_top() + vec2(side * 0.42, 2.0),
        vec2(side * 0.16, side * 0.24),
    );
    painter.rect_filled(tape, 1.0, Color32::WHITE.gamma_multiply(opacity * 0.7));
    if weighs {
        painter.text(
            rect.center() + vec2(0.0, side * 0.14),
            Align2::CENTER_CENTER,
            if parcel.heavy {
                "おもい"
            } else {
                "かるい"
            },
            FontId::proportional((side * 0.29).max(9.0)),
            if opacity < 1.0 { INK } else { ink_on(fill) },
        );
    }
}

fn draw_mark(painter: &Painter, center: Pos2, correct: bool) {
    let points: &[[(f32, f32); 2]] = if correct {
        &[[(-4.0, 0.0), (-1.0, 3.5)], [(-1.0, 3.5), (4.5, -3.5)]]
    } else {
        &[[(-3.5, -3.5), (3.5, 3.5)], [(3.5, -3.5), (-3.5, 3.5)]]
    };
    painter.circle_filled(center, 9.0, if correct { CORRECT } else { WRONG });
    for line in points {
        painter.line_segment(
            line.map(|(x, y)| center + vec2(x, y)),
            Stroke::new(2.5, Color32::WHITE),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// えらべる じょうけんと ルールの じゅんばんを ぜんぶ ためす
    fn solutions(problem: &Problem) -> Vec<Vec<Rule>> {
        let mut candidates = Vec::new();
        for &first in problem.choices {
            if problem.start.len() == 1 {
                candidates.push(vec![rule(first, 0)]);
                continue;
            }
            for &second in problem.choices {
                candidates.push(vec![rule(first, 0), rule(second, 1)]);
                candidates.push(vec![rule(second, 1), rule(first, 0)]);
            }
        }
        candidates.retain(|rules| first_mistake(problem, rules).is_none());
        candidates
    }

    #[test]
    fn every_problem_starts_unsolved_and_can_be_solved() {
        for problem in &PROBLEMS {
            assert!(first_mistake(problem, problem.start).is_some());
            assert!(!solutions(problem).is_empty(), "{}", problem.title);
            for ship in 0..problem.ships() {
                assert!(problem.parcels.iter().any(|&(_, goal)| goal == ship));
            }
        }
    }

    #[test]
    fn the_last_problem_is_only_solved_by_checking_weight_first() {
        let problem = &PROBLEMS[ORDER_PROBLEM];
        let mut swapped = problem.start.to_vec();
        swapped.swap(0, 1);
        assert_eq!(solutions(problem), [swapped]);
    }

    #[test]
    fn the_machine_checks_rules_in_order_and_delivers_every_parcel() {
        let problem = &PROBLEMS[ORDER_PROBLEM];
        let frame = |elapsed| frame_at(problem, problem.start, elapsed);
        // あかい はこは 1つめの ルールで きまる
        assert_eq!(frame(0.1).action, Some(Action::Check(0)));
        assert!(matches!(
            frame(CHECK_SECONDS + 0.1).action,
            Some(Action::Move(_))
        ));
        // あおくて かるい はこは「どれも ちがうなら」まで しらべる
        let blue = 2.0 * (CHECK_SECONDS + MOVE_SECONDS);
        assert_eq!(
            frame(blue + 2.5 * CHECK_SECONDS),
            Frame {
                delivered: 2,
                action: Some(Action::Check(2))
            }
        );
        assert_eq!(
            frame(60.0),
            Frame {
                delivered: problem.parcels.len(),
                action: None
            }
        );
    }
}
