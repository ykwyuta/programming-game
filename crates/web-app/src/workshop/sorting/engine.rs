//! ルールで にもつを わける しくみと、その ばめん。れんしゅうと じぶんの ゲームで つかう

use super::art::{Goods, Look, Place, Sky, draw_goods, draw_place, draw_sky, ink_on};
use crate::theme::{INK, MUTED, card_frame, highlight_target, number_badge, pill_button};
use crate::workshop::{Blueprint, HARBOR, WorkshopArt};
use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, RichText, Stroke, StrokeKind, Ui, Vec2,
    vec2,
};
use serde::{Deserialize, Serialize};

const CHECK_SECONDS: f64 = 0.45;
const MOVE_SECONDS: f64 = 0.5;
pub(super) const GOLD: Color32 = Color32::from_rgb(242, 171, 40);
pub(super) const CORRECT: Color32 = Color32::from_rgb(35, 135, 85);
pub(super) const WRONG: Color32 = Color32::from_rgb(196, 52, 52);

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Tint {
    Red,
    Blue,
    Yellow,
    Green,
}

impl Tint {
    pub const ALL: [Self; 4] = [Self::Red, Self::Blue, Self::Yellow, Self::Green];

    pub fn label(self) -> &'static str {
        match self {
            Self::Red => "あか",
            Self::Blue => "あお",
            Self::Yellow => "きいろ",
            Self::Green => "みどり",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Self::Red => Color32::from_rgb(214, 69, 65),
            Self::Blue => Color32::from_rgb(45, 112, 196),
            Self::Yellow => Color32::from_rgb(245, 197, 66),
            Self::Green => Color32::from_rgb(58, 150, 88),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Parcel {
    pub tint: Tint,
    pub heavy: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Test {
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

/// 「もし test なら ship へ」。test が まだ ないうちは、どの にもつも とおさない
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Rule {
    pub test: Option<Test>,
    pub ship: usize,
}

pub(super) const fn blank(ship: usize) -> Rule {
    Rule { test: None, ship }
}

pub(super) const fn rule(test: Test, ship: usize) -> Rule {
    Rule {
        test: Some(test),
        ship,
    }
}

/// うえから じゅんに しらべ、さいしょに あった ルールの ばんごうを かえす
fn matching_rule(rules: &[Rule], parcel: Parcel) -> Option<usize> {
    rules
        .iter()
        .position(|rule| rule.test.is_some_and(|test| test.passes(parcel)))
}

pub(super) fn destination(rules: &[Rule], parcel: Parcel) -> usize {
    matching_rule(rules, parcel).map_or(rules.len(), |index| rules[index].ship)
}

/// あそぶ ひとに みせる もんだい
pub(super) struct Board {
    /// にもつと、いってほしい ばしょ
    pub parcels: Vec<(Parcel, usize)>,
    pub choices: Vec<Test>,
    pub places: usize,
    pub weighs: bool,
    pub look: Look,
}

impl Board {
    pub fn first_mistake(&self, rules: &[Rule]) -> Option<usize> {
        self.parcels
            .iter()
            .position(|&(parcel, goal)| destination(rules, parcel) != goal)
    }

    /// えらべる じょうけんと じゅんばんを ぜんぶ ためして、とける ルールを あつめる
    pub fn solutions(&self) -> Vec<Vec<Rule>> {
        let mut candidates = Vec::new();
        for &first in &self.choices {
            if self.places == 2 {
                candidates.push(vec![rule(first, 0)]);
                continue;
            }
            for &second in &self.choices {
                candidates.push(vec![rule(first, 0), rule(second, 1)]);
                candidates.push(vec![rule(second, 1), rule(first, 0)]);
            }
        }
        candidates.retain(|rules| self.first_mistake(rules).is_none());
        candidates
    }
}

pub(super) const MIN_PARCELS: usize = 3;
pub(super) const MAX_PARCELS: usize = 6;
pub(super) const MAX_NAME: usize = 16;

/// こどもが つくった ゲーム
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Game {
    pub name: String,
    pub look: Look,
    pub parcels: Vec<Parcel>,
    pub rules: Vec<Rule>,
    /// コードで もらった ゲーム
    #[serde(default)]
    pub received: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            name: String::new(),
            look: Look {
                goods: Goods::Fruit,
                place: Place::Boats,
                sky: Sky::Day,
            },
            parcels: Vec::new(),
            rules: vec![blank(0)],
            received: false,
        }
    }
}

impl Blueprint for Game {
    const KEY: &'static str = "joho-sorting-game-v1";

    fn well_formed(&self) -> bool {
        self.sound() && self.trouble().is_none()
    }
}

impl Game {
    /// つくりかけでも まもる かたち。こわれた ほぞんデータを とりのぞく
    pub fn sound(&self) -> bool {
        let ships: Vec<usize> = self.rules.iter().map(|rule| rule.ship).collect();
        matches!(ships[..], [0] | [0, 1] | [1, 0])
            && self.parcels.len() <= MAX_PARCELS
            && self.name.chars().count() <= MAX_NAME
    }

    pub fn title(&self) -> &str {
        match self.name.trim() {
            "" => "なまえの ない ゲーム",
            name => name,
        }
    }

    pub fn weighs(&self) -> bool {
        self.parcels.iter().any(|parcel| parcel.heavy)
            && self.parcels.iter().any(|parcel| !parcel.heavy)
    }

    pub fn board(&self) -> Board {
        let mut choices: Vec<Test> = Tint::ALL
            .into_iter()
            .filter(|&tint| self.parcels.iter().any(|parcel| parcel.tint == tint))
            .map(Test::Tint)
            .collect();
        if self.weighs() {
            choices.extend([Test::Heavy, Test::Light]);
        }
        Board {
            parcels: self
                .parcels
                .iter()
                .map(|&parcel| (parcel, destination(&self.rules, parcel)))
                .collect(),
            choices,
            places: self.rules.len() + 1,
            weighs: self.weighs(),
            look: self.look,
        }
    }

    pub fn rules_ready(&self) -> bool {
        self.rules.iter().all(|rule| rule.test.is_some())
    }

    /// まだ あそべない りゆう
    pub fn trouble(&self) -> Option<String> {
        if self.parcels.len() < MIN_PARCELS {
            return Some(format!(
                "{}を あと {}こ ならべよう。",
                self.look.goods.label(),
                MIN_PARCELS - self.parcels.len()
            ));
        }
        if !self.rules_ready() {
            return Some("ルールの「？」を きめよう。".to_owned());
        }
        let board = self.board();
        let empty =
            (0..board.places).find(|place| board.parcels.iter().all(|(_, goal)| goal != place))?;
        Some(format!(
            "{}の {}に なにも こないよ。{}か ルールを かえてみよう。",
            empty + 1,
            self.look.place.label(),
            self.look.goods.label()
        ))
    }

    /// じょうけんの くみあわせで かぞえた、こたえの かず
    pub fn answers(&self) -> usize {
        let mut answers: Vec<Vec<Rule>> = Vec::new();
        for mut rules in self.board().solutions() {
            rules.sort_by_key(|rule| rule.ship);
            if !answers.contains(&rules) {
                answers.push(rules);
            }
        }
        answers.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    /// この ばんごうの ルールを しらべている（さいごは「どれも ちがうなら」）
    Check(usize),
    Move(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Frame {
    delivered: usize,
    action: Option<Action>,
}

fn frame_at(board: &Board, rules: &[Rule], mut elapsed: f64) -> Frame {
    for (index, &(parcel, _)) in board.parcels.iter().enumerate() {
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
        delivered: board.parcels.len(),
        action: None,
    }
}

/// ひろい がめんでは よこに、スマホでは たてに ならべる。panel が true なら scene まで もどす
pub(super) fn side_by_side<C>(
    ui: &mut Ui,
    context: &mut C,
    scene: impl FnOnce(&mut C, &mut Ui),
    panel: impl FnOnce(&mut C, &mut Ui) -> bool,
) {
    if ui.available_width() >= 760.0 {
        ui.columns(2, |columns| {
            scene(context, &mut columns[0]);
            panel(context, &mut columns[1]);
        });
    } else {
        let top = ui.cursor().min;
        scene(context, ui);
        if panel(context, ui) {
            let target = Rect::from_min_size(top, vec2(10.0, 10.0));
            ui.scroll_to_rect(target, Some(egui::Align::TOP));
        }
    }
}

/// ルールを くんで うごかす きかい
#[derive(Default)]
pub(super) struct Machine {
    pub rules: Vec<Rule>,
    started_at: Option<f64>,
}

impl Machine {
    pub fn load(&mut self, rules: Vec<Rule>) {
        self.rules = rules;
        self.started_at = None;
    }

    pub fn stop(&mut self) {
        self.started_at = None;
    }

    pub fn frame(&self, ui: &Ui, board: &Board) -> Option<Frame> {
        let elapsed = ui.input(|input| input.time) - self.started_at?;
        let frame = frame_at(board, &self.rules, elapsed);
        if frame.action.is_some() {
            ui.ctx().request_repaint();
        }
        Some(frame)
    }

    /// うごきおわったら Some。なかみは さいしょに まちがえた にもつ
    pub fn outcome(&self, ui: &Ui, board: &Board) -> Option<Option<usize>> {
        self.frame(ui, board)
            .filter(|frame| frame.action.is_none())
            .map(|_| board.first_mistake(&self.rules))
    }

    /// ルールを くむ パネル。スタートが おされたら true
    pub fn panel(&mut self, ui: &mut Ui, board: &Board, title: &str, start: &str) -> bool {
        let frame = self.frame(ui, board);
        let running = frame.is_some_and(|frame| frame.action.is_some());
        let checking = frame.and_then(|frame| match frame.action? {
            Action::Check(row) => Some((row, board.parcels[frame.delivered].0)),
            Action::Move(_) => None,
        });
        let place = format!("の {}", board.look.place.label());
        let place = || RichText::new(&place).size(18.0).strong();
        let mut started = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            heading(ui, title);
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
                        ui.label(place());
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
                            for &test in &board.choices {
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
                    number_badge(ui, board.places, HARBOR);
                    ui.label(place());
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
            let ready =
                !board.parcels.is_empty() && self.rules.iter().all(|rule| rule.test.is_some());
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(ready, |ui| {
                    if pill_button(ui, start, GOLD).clicked() {
                        self.started_at = Some(ui.input(|input| input.time));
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

    /// うえに ならんだ にもつと、いってほしい にもつの えが ある ばしょ
    pub fn scene(
        &self,
        ui: &mut Ui,
        art: &WorkshopArt,
        board: &Board,
        title: &str,
        pictures: bool,
    ) {
        const QUEUE: f32 = 66.0;
        const ROW: f32 = 74.0;
        const SIGN: f32 = 92.0;
        const EDGE: f32 = 6.0;
        let frame = self.frame(ui, board);
        let look = board.look;
        card_frame().show(ui, |ui| {
            let width = ui.available_width();
            ui.set_width(width);
            heading(ui, title);

            let (backdrop, _) = ui.allocate_exact_size(
                vec2(
                    width,
                    QUEUE + (ROW + 6.0) * board.places as f32 + EDGE * 2.0 - 6.0,
                ),
                egui::Sense::hover(),
            );
            let painter = ui.painter_at(backdrop);
            draw_sky(&painter, backdrop, look.sky);
            let area = backdrop.shrink(EDGE);
            let columns = board.parcels.len().max(4) as f32;
            let pitch = ((area.width() - SIGN - 4.0) / columns).min(62.0);
            let size = (pitch - 6.0).min(52.0);
            let column = |index: usize| area.left() + SIGN + pitch * (index as f32 + 0.5);

            let belt = Rect::from_min_size(area.min, vec2(area.width(), QUEUE - 6.0));
            painter.rect_filled(belt, 10.0, Color32::from_rgb(226, 222, 210));
            painter.text(
                belt.left_center() + vec2(10.0, 0.0),
                Align2::LEFT_CENTER,
                look.goods.label(),
                FontId::proportional(16.0),
                INK,
            );
            let row_of = |place: usize| {
                Rect::from_min_size(
                    area.min + vec2(0.0, QUEUE + (ROW + 6.0) * place as f32),
                    vec2(area.width(), ROW),
                )
            };
            let slot_at =
                |place: usize, slot: usize| Pos2::new(column(slot), row_of(place).center().y);

            for place in 0..board.places {
                let row = row_of(place);
                let ground = match look.place {
                    Place::Boats => Color32::from_rgb(206, 232, 235),
                    Place::Houses => Color32::from_rgb(219, 236, 205),
                };
                painter.rect_filled(row, 10.0, ground);
                let sign = Rect::from_center_size(
                    Pos2::new(row.left() + 50.0, row.center().y),
                    vec2(72.0, 56.0),
                );
                draw_place(&painter, sign, look.place, art);
                let badge = row.left_top() + vec2(16.0, 16.0);
                painter.circle_filled(badge, 12.0, HARBOR);
                painter.text(
                    badge,
                    Align2::CENTER_CENTER,
                    place + 1,
                    FontId::proportional(15.0),
                    Color32::WHITE,
                );
            }

            // あっている にもつは えの うえに、ちがう にもつは その みぎに おく
            let mut used = vec![0; board.places];
            let mut take = |place: usize| {
                used[place] += 1;
                slot_at(place, used[place] - 1)
            };
            let goals: Vec<Pos2> = board.parcels.iter().map(|&(_, goal)| take(goal)).collect();
            let draw = |at, parcel, opacity| {
                draw_goods(
                    &painter,
                    at,
                    size,
                    parcel,
                    look.goods,
                    board.weighs,
                    opacity,
                );
            };
            if pictures {
                for (&(parcel, _), &at) in board.parcels.iter().zip(&goals) {
                    draw(at, parcel, 0.38);
                }
            }
            for (index, &(parcel, goal)) in board.parcels.iter().enumerate() {
                let place = destination(&self.rules, parcel);
                let correct = place == goal;
                let end = if correct { goals[index] } else { take(place) };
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
                    let ring = Rect::from_center_size(home, Vec2::splat(size + 6.0));
                    painter.rect_filled(ring, 8.0, GOLD);
                }
                draw(at, parcel, 1.0);
                if delivered {
                    draw_mark(&painter, at + vec2(size * 0.36, -size * 0.36), correct);
                }
            }
        });
    }

    /// どの にもつが ちがったか
    pub fn explain(&self, ui: &mut Ui, board: &Board, mistake: usize) {
        let (parcel, goal) = board.parcels[mistake];
        let weight = match (board.weighs, parcel.heavy) {
            (false, _) => "",
            (true, true) => "おもい ",
            (true, false) => "かるい ",
        };
        let place = board.look.place.label();
        ui.label(
            RichText::new(format!(
                "{}の {weight}{}が {}の {place}に いったよ。いってほしいのは {}の {place}。",
                parcel.tint.label(),
                board.look.goods.label(),
                destination(&self.rules, parcel) + 1,
                goal + 1
            ))
            .size(18.0)
            .strong()
            .color(WRONG),
        );
    }
}

pub(super) fn heading(ui: &mut Ui, title: &str) {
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

fn chip(ui: &mut Ui, test: Option<Test>) {
    let (text, fill) = test.map_or(("？", Color32::WHITE), |test| (test.label(), test.color()));
    let (rect, _) = ui.allocate_exact_size(vec2(74.0, 34.0), egui::Sense::hover());
    ui.painter()
        .rect(rect, 8.0, fill, Stroke::new(2.0, MUTED), StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(18.0),
        ink_on(fill),
    );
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

    const fn parcel(tint: Tint, heavy: bool) -> Parcel {
        Parcel { tint, heavy }
    }

    fn game(parcels: &[Parcel], rules: &[Rule]) -> Game {
        Game {
            parcels: parcels.to_vec(),
            rules: rules.to_vec(),
            ..Game::default()
        }
    }

    const MIXED: [Parcel; 4] = [
        parcel(Tint::Red, false),
        parcel(Tint::Red, true),
        parcel(Tint::Blue, false),
        parcel(Tint::Blue, true),
    ];

    #[test]
    fn the_machine_checks_rules_in_order_and_delivers_every_parcel() {
        let rules = [rule(Test::Tint(Tint::Red), 0), rule(Test::Heavy, 1)];
        let board = game(&MIXED, &rules).board();
        let frame = |elapsed| frame_at(&board, &rules, elapsed);
        // あかは 1つめの ルールで きまる
        assert_eq!(frame(0.1).action, Some(Action::Check(0)));
        assert!(matches!(
            frame(CHECK_SECONDS + 0.1).action,
            Some(Action::Move(_))
        ));
        // あおくて かるい にもつは「どれも ちがうなら」まで しらべる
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
                delivered: 4,
                action: None
            }
        );
    }

    #[test]
    fn a_finished_game_can_be_solved_but_not_by_leaving_the_rules_blank() {
        let made = game(
            &MIXED,
            &[rule(Test::Heavy, 1), rule(Test::Tint(Tint::Red), 0)],
        );
        assert_eq!(made.trouble(), None);
        let board = made.board();
        assert_eq!(board.first_mistake(&made.rules), None);
        assert!(board.first_mistake(&[blank(0), blank(1)]).is_some());
        assert!(board.solutions().contains(&made.rules));
        assert_eq!(made.answers(), 1);
    }

    #[test]
    fn unfinished_games_explain_what_is_missing() {
        let red = rule(Test::Tint(Tint::Red), 0);
        assert!(Game::default().trouble().unwrap().contains("あと 3こ"));
        assert!(game(&MIXED, &[blank(0)]).trouble().unwrap().contains('？'));
        // おなじ ルールを 2かい つかうと、2つめには なにも こない
        let twice = game(&MIXED, &[red, rule(Test::Tint(Tint::Red), 1)]);
        assert!(twice.trouble().unwrap().starts_with("2の"));
        // ぜんぶ 1つめへ いくと、のこりが からに なる
        let all_red = game(&[MIXED[0], MIXED[1], MIXED[0]], &[red]);
        assert!(all_red.trouble().unwrap().starts_with("2の"));
    }

    #[test]
    fn codes_only_carry_playable_games() {
        let mut made = game(&MIXED, &[rule(Test::Heavy, 0)]);
        made.name = "わくわく しわけ".to_owned();
        assert_eq!(Game::from_code(&made.code()), Some(made.clone()));
        assert_eq!(Game::from_code(&Game::default().code()), None);
        made.rules[0].ship = 7;
        assert_eq!(Game::from_code(&made.code()), None);
        assert!(!made.sound());
    }
}
