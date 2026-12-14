use super::{
    Blueprint, HARBOR, Mode, Transfer, WorkshopArt, WorkshopBonus, WorkshopClear, WorkshopGame,
    load_project, play_tabs, project_header, save_project,
};
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{MUTED, card_frame, highlight_target, pill_button, voice_button};
use eframe::egui::{self, Color32, RichText, Ui};
use serde::{Deserialize, Serialize};

const SHIPS: [&str; 3] = ["うみかぜごう", "あさひごう", "わかばごう"];
const TIMES: [&str; 3] = ["あさ", "ひる", "ゆうがた"];
const CHALLENGE_BEST_KEY: &str = "joho-harbor-challenge-best-v1";
const CHALLENGE_ORDERS: [[usize; 6]; 3] =
    [[3, 0, 5, 2, 1, 4], [4, 1, 2, 5, 0, 3], [1, 5, 4, 0, 3, 2]];

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum HarborCourse {
    Colors,
    ColorWeight,
    Challenge,
}
const SHIP_COLORS: [Color32; 3] = [
    HARBOR,
    Color32::from_rgb(144, 75, 21),
    Color32::from_rgb(55, 112, 62),
];

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
enum Tag {
    Blue,
    Yellow,
    Red,
}

impl Tag {
    const ALL: [Self; 3] = [Self::Blue, Self::Yellow, Self::Red];

    fn label(self) -> &'static str {
        match self {
            Self::Blue => "あお",
            Self::Yellow => "きいろ",
            Self::Red => "あか",
        }
    }

    fn color(self) -> Color32 {
        match self {
            Self::Blue => Color32::from_rgb(32, 96, 166),
            Self::Yellow => Color32::from_rgb(140, 103, 16),
            Self::Red => Color32::from_rgb(171, 61, 62),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
enum Weight {
    Light,
    Heavy,
}

impl Weight {
    const ALL: [Self; 2] = [Self::Light, Self::Heavy];

    fn label(self) -> &'static str {
        match self {
            Self::Light => "かるい",
            Self::Heavy => "おもい",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Cargo(Tag, Weight);

const CARGO: [Cargo; 6] = [
    Cargo(Tag::Blue, Weight::Light),
    Cargo(Tag::Blue, Weight::Heavy),
    Cargo(Tag::Yellow, Weight::Light),
    Cargo(Tag::Yellow, Weight::Heavy),
    Cargo(Tag::Red, Weight::Light),
    Cargo(Tag::Red, Weight::Heavy),
];

impl Cargo {
    fn cue(self) -> VoiceCue {
        let index = CARGO
            .iter()
            .position(|cargo| *cargo == self)
            .expect("known cargo");
        VoiceCue::Indexed("harbor.cargo", index as u8)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Rule {
    tag: Option<Tag>,
    weight: Option<Weight>,
}

impl Rule {
    fn matches(self, Cargo(tag, weight): Cargo) -> bool {
        self.tag.is_none_or(|want| want == tag) && self.weight.is_none_or(|want| want == weight)
    }

    fn label(self) -> String {
        match (self.tag, self.weight) {
            (Some(tag), Some(weight)) => format!("{} で {}", tag.label(), weight.label()),
            (Some(tag), None) => format!("{} の にもつ", tag.label()),
            (None, Some(weight)) => format!("{} にもつ", weight.label()),
            (None, None) => "どの にもつでも".to_owned(),
        }
    }

    fn cue(self) -> VoiceCue {
        let tag = self.tag.map(|tag| tag as u8);
        let weight = self.weight.map(|weight| weight as u8);
        VoiceCue::Indexed(
            "harbor.rule",
            match (tag, weight) {
                (None, None) => 0,
                (Some(tag), None) => 1 + tag,
                (None, Some(weight)) => 4 + weight,
                (Some(tag), Some(weight)) => 6 + tag * 2 + weight,
            },
        )
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct HarborPlan {
    name: String,
    rules: [Rule; 2],
    #[serde(default)]
    second_first: bool,
    points: [u8; 3],
    counts: [u8; 6],
    target: u16,
}

impl Default for HarborPlan {
    fn default() -> Self {
        Self {
            name: "じぶんの みなと".to_owned(),
            rules: [
                Rule {
                    tag: Some(Tag::Blue),
                    weight: None,
                },
                Rule {
                    tag: Some(Tag::Yellow),
                    weight: None,
                },
            ],
            second_first: false,
            points: [2, 2, 2],
            counts: [1; 6],
            target: 8,
        }
    }
}

impl Blueprint for HarborPlan {
    const KEY: &'static str = "joho-harbor-v1";

    fn well_formed(&self) -> bool {
        self.name.chars().count() <= 24
            && self.points.iter().all(|point| (1..=5).contains(point))
            && self.counts.iter().all(|&count| count <= 3)
            && (1..=90).contains(&self.target)
    }
}

impl HarborPlan {
    fn design_differs(&self, other: &Self) -> bool {
        self.rules != other.rules
            || self.second_first != other.second_first
            || self.points != other.points
            || self.counts != other.counts
            || self.target != other.target
    }

    fn sample(advanced: bool) -> Self {
        if !advanced {
            return Self::default();
        }
        Self {
            name: "いろと おもさで しわけ".to_owned(),
            rules: [
                Rule {
                    tag: Some(Tag::Blue),
                    weight: Some(Weight::Heavy),
                },
                Rule {
                    tag: None,
                    weight: Some(Weight::Heavy),
                },
            ],
            second_first: false,
            points: [5, 3, 1],
            counts: [2, 2, 1, 2, 1, 2],
            target: 19,
        }
    }

    fn ship_order(&self) -> [usize; 3] {
        if self.second_first {
            [1, 0, 2]
        } else {
            [0, 1, 2]
        }
    }

    fn destination(&self, cargo: Cargo) -> usize {
        self.ship_order()
            .into_iter()
            .find(|&ship| self.rules.get(ship).is_none_or(|rule| rule.matches(cargo)))
            .unwrap_or(2)
    }

    fn rule_label(&self, ship: usize) -> String {
        self.rules.get(ship).map_or_else(
            || "どちらにも あてはまらない".to_owned(),
            |rule| rule.label(),
        )
    }

    fn max_score(&self) -> u16 {
        CARGO
            .iter()
            .zip(self.counts)
            .map(|(&cargo, count)| {
                u16::from(count) * u16::from(self.points[self.destination(cargo)])
            })
            .sum()
    }

    fn deck(&self) -> Vec<Cargo> {
        const ORDER: [usize; 6] = [3, 0, 5, 2, 1, 4];
        let mut deck = Vec::new();
        for layer in 0..3 {
            for index in 0..ORDER.len() {
                let cargo = ORDER[(index + usize::from(layer)) % ORDER.len()];
                if layer < self.counts[cargo] {
                    deck.push(CARGO[cargo]);
                }
            }
        }
        deck
    }
}

#[derive(Clone, Copy)]
struct ResultCard {
    chosen: usize,
    expected: usize,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum HarborGraph {
    #[default]
    Bars,
    Pie,
    Line,
}

struct SortingRun {
    plan: HarborPlan,
    deck: Vec<Cargo>,
    index: usize,
    score: u16,
    by_ship: [u8; 3],
    by_time: [u8; 3],
    answer: Option<ResultCard>,
    first_try: u8,
    challenge: Option<usize>,
    loading_at: Option<f64>,
    show_hint: bool,
    graph: HarborGraph,
}

impl SortingRun {
    fn new(plan: HarborPlan) -> Self {
        Self::with_order(plan, None)
    }

    fn challenge(order: usize) -> Self {
        let mut plan = HarborPlan::sample(true);
        plan.counts = [1; 6];
        plan.target = 10;
        Self::with_order(plan, Some(order))
    }

    fn with_order(plan: HarborPlan, challenge: Option<usize>) -> Self {
        let deck = if let Some(order) = challenge {
            CHALLENGE_ORDERS[order]
                .into_iter()
                .map(|index| CARGO[index])
                .collect()
        } else {
            plan.deck()
        };
        Self {
            plan,
            deck,
            index: 0,
            score: 0,
            by_ship: [0; 3],
            by_time: [0; 3],
            answer: None,
            first_try: 0,
            challenge,
            loading_at: None,
            show_hint: false,
            graph: HarborGraph::default(),
        }
    }

    fn finished(&self) -> bool {
        self.index >= self.deck.len()
    }

    fn flawless(&self) -> bool {
        self.challenge.is_some()
            && self.finished()
            && usize::from(self.first_try) == self.deck.len()
    }

    fn time_window(&self) -> usize {
        3 * self.index / self.deck.len().max(1)
    }

    fn choose(&mut self, ship: usize) -> Option<bool> {
        if self.answer.is_some() {
            return None;
        }
        let expected = self.plan.destination(*self.deck.get(self.index)?);
        let correct = ship == expected;
        if correct {
            if !self.show_hint {
                self.first_try += 1;
            }
            self.by_ship[ship] += 1;
            let time = self.time_window();
            self.by_time[time] += 1;
            self.score += u16::from(self.plan.points[ship]);
        }
        self.answer = Some(ResultCard {
            chosen: ship,
            expected,
        });
        Some(correct)
    }

    fn advance(&mut self) {
        if self.answer.take().is_some() {
            self.index += 1;
            self.show_hint = false;
            self.loading_at = None;
        }
    }

    fn retry(&mut self) {
        if self
            .answer
            .is_some_and(|answer| answer.chosen != answer.expected)
        {
            self.answer = None;
            self.show_hint = true;
        }
    }

    fn correction(&self, result: ResultCard, Cargo(tag, weight): Cargo) -> (String, VoiceCue) {
        let ship = SHIPS[result.expected];
        if self.plan.rules.get(result.expected).is_none() {
            return (
                format!(
                    "{}で {} はこだね。どちらの ルールにも あわないから、さいごの ふねに のせよう。",
                    tag.label(),
                    weight.label()
                ),
                VoiceCue::Indexed("harbor.rule", 12),
            );
        }
        let (text, cue) = match self.plan.rules.get(result.chosen) {
            Some(rule) if rule.tag.is_some_and(|want| want != tag) => (
                format!(
                    "この はこは {}。えらんだ ふねの いろと くらべよう。",
                    tag.label()
                ),
                "harbor.retry.color",
            ),
            Some(rule) if rule.weight.is_some_and(|want| want != weight) => (
                format!(
                    "この はこは {}よ。おもさの ルールを くらべよう。",
                    weight.label()
                ),
                "harbor.retry.weight",
            ),
            Some(_) => (
                format!("ふたつに あてはまるね。さきに みつかるのは {ship}。"),
                "harbor.retry.order",
            ),
            None => (
                format!("あてはまる ルールが あるよ。{ship}を みてね。"),
                "harbor.retry.last",
            ),
        };
        (text, VoiceCue::Guide(cue))
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
        intro: VoiceCue,
    ) -> bool {
        let Some(cargo @ Cargo(tag, weight)) = self.deck.get(self.index).copied() else {
            return self.finish(ui, voice);
        };
        let cue = match self.answer {
            Some(result) if result.chosen == result.expected => VoiceCue::Guide("harbor.loaded"),
            Some(result) => self.correction(result, cargo).1,
            None if self.show_hint => self
                .plan
                .rules
                .get(self.plan.destination(cargo))
                .map_or(VoiceCue::Indexed("harbor.rule", 12), |rule| rule.cue()),
            None if self.index == 0 => intro,
            None => cargo.cue(),
        };
        voice.guide(cue);

        card_frame()
            .inner_margin(egui::Margin::same(9))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!(
                        "{}の にもつ  {} / {}",
                        TIMES[self.time_window()],
                        self.index + 1,
                        self.deck.len()
                    ));
                    let record = if self.challenge.is_some() {
                        format!("いっかいで {} / 6", self.first_try)
                    } else {
                        format!(
                            "{} てん ／ もくひょう {} てん",
                            self.score, self.plan.target
                        )
                    };
                    ui.colored_label(HARBOR, record);
                });
                ui.horizontal(|ui| {
                    let (icon, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(54.0), egui::Sense::hover());
                    if !self
                        .answer
                        .is_some_and(|result| result.chosen == result.expected)
                    {
                        Self::crate_icon(ui.painter(), art, icon, tag);
                    }
                    ui.vertical(|ui| {
                        ui.colored_label(
                            tag.color(),
                            RichText::new(format!("● {}・{}", tag.label(), weight.label()))
                                .size(20.0)
                                .strong(),
                        );
                        ui.label("どの ふねに のせる？");
                    });
                    voice_button(ui, voice, cargo.cue(), "▶ きく");
                });
                ui.colored_label(MUTED, "① → ② → ③ で、さいしょに あう ふねへ。");
            });
        let mut picked = None;
        let order = self.plan.ship_order();
        if self.answer.is_none() {
            let wide = ui.available_width() >= 820.0;
            let mut ship_card = |ui: &mut Ui, rank: usize| {
                let ship = order[rank];
                let color = SHIP_COLORS[ship];
                let rule_cue = self
                    .plan
                    .rules
                    .get(ship)
                    .map_or(VoiceCue::Indexed("harbor.rule", 12), |rule| rule.cue());
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new(&art.boat).fit_to_exact_size(egui::vec2(42.0, 32.0)));
                    let label = format!(
                        "{} {}\n{}",
                        ["①", "②", "③"][rank],
                        SHIPS[ship],
                        self.plan.rule_label(ship)
                    );
                    let response = ui.add(
                        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
                            .wrap()
                            .fill(color)
                            .min_size(egui::vec2((ui.available_width() - 54.0).max(44.0), 44.0)),
                    );
                    if self.show_hint && ship == self.plan.destination(cargo) {
                        highlight_target(ui, &response);
                    }
                    if response.clicked() {
                        picked = Some(ship);
                    }
                    voice_button(ui, voice, rule_cue, "▶");
                });
            };
            if wide {
                ui.columns(3, |columns| {
                    for (ship, column) in columns.iter_mut().enumerate() {
                        ship_card(column, ship);
                    }
                });
            } else {
                for ship in 0..3 {
                    ship_card(ui, ship);
                }
            }
            if let Some(ship) = picked {
                if self.choose(ship) == Some(true) {
                    self.loading_at = Some(ui.input(|input| input.time));
                }
                ui.ctx().request_repaint();
            }
            return false;
        }
        if let Some(result) = self.answer {
            card_frame().show(ui, |ui| {
                let ship = SHIPS[result.expected];
                let matched = self.plan.rule_label(result.expected);
                let rank = order
                    .iter()
                    .position(|&ship| result.expected == ship)
                    .unwrap();
                if result.chosen == result.expected {
                    self.draw_loading(ui, art, tag);
                    ui.colored_label(
                        HARBOR,
                        RichText::new(format!(
                            "{ship}に のったよ！ ＋{}てん",
                            self.plan.points[result.expected]
                        ))
                        .strong(),
                    );
                } else {
                    ui.colored_label(
                        SHIP_COLORS[1],
                        RichText::new(self.correction(result, cargo).0).strong(),
                    );
                }
                ui.label(format!("{}ばんめの ルール「{matched}」だね。", rank + 1));
                let next = if self.index + 1 == self.deck.len() {
                    "けっかを みる"
                } else {
                    "つぎの にもつ ▶"
                };
                ui.horizontal_wrapped(|ui| {
                    if result.chosen != result.expected
                        && pill_button(ui, "おなじ はこで もういちど", HARBOR).clicked()
                    {
                        self.retry();
                        ui.ctx().request_repaint();
                    } else if ui
                        .add(egui::Button::new(next).min_size(egui::vec2(44.0, 44.0)))
                        .clicked()
                    {
                        self.advance();
                        ui.ctx().request_repaint();
                    }
                    voice_button(ui, voice, cue, "▶ きく");
                });
            });
        }
        false
    }

    fn crate_icon(painter: &egui::Painter, art: &WorkshopArt, rect: egui::Rect, tag: Tag) {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        painter.image(art.crate_box.id(), rect, uv, Color32::WHITE);
        let pin = rect.min + rect.size() * egui::vec2(0.68, 0.59);
        let radius = rect.width() * 0.09;
        painter.circle_filled(pin, radius, tag.color());
        painter.circle_stroke(pin, radius, egui::Stroke::new(1.5, Color32::WHITE));
    }

    fn draw_loading(&self, ui: &mut Ui, art: &WorkshopArt, tag: Tag) {
        let (area, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().min(365.0), 102.0),
            egui::Sense::hover(),
        );
        let painter = ui.painter_at(area);
        let water =
            egui::Rect::from_min_max(area.left_top() + egui::vec2(0.0, 50.0), area.right_bottom());
        painter.rect_filled(area, 10.0, Color32::from_rgb(255, 237, 190));
        painter.rect_filled(water, 10.0, Color32::from_rgb(117, 196, 204));
        let boat = area.right_bottom() - egui::vec2(62.0, 45.0);
        let hull = egui::Rect::from_center_size(boat, egui::vec2(113.0, 88.0));
        painter.image(
            art.boat.id(),
            hull,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let phase = self.loading_at.map_or(1.0, |start| {
            ((ui.input(|input| input.time) - start) / 0.54).clamp(0.0, 1.0) as f32
        });
        if phase < 1.0 {
            ui.ctx().request_repaint();
        }
        let start = area.left_top() + egui::vec2(35.0, 55.0);
        let end = boat + egui::vec2(-18.0, 15.0);
        let position =
            start.lerp(end, phase) - egui::vec2(0.0, (phase * std::f32::consts::PI).sin() * 34.0);
        Self::crate_icon(
            &painter,
            art,
            egui::Rect::from_center_size(position, egui::Vec2::splat(44.0 - 16.0 * phase)),
            tag,
        );
    }

    fn finish(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let won = if self.challenge.is_some() {
            self.flawless()
        } else {
            self.score >= self.plan.target
        };
        let cue = if won {
            VoiceCue::Clear
        } else {
            VoiceCue::Guide("harbor.loss")
        };
        voice.guide(cue);
        let mut restart = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(if self.challenge.is_some() && !won {
                "うでだめしの きろく"
            } else if won {
                "しわけ クリア！"
            } else {
                "もくひょうまで あと すこし"
            });
            voice_button(ui, voice, cue, "▶ きく");
            if self.challenge.is_some() {
                ui.strong(format!("いっかいで とどけた はこ　{} / 6", self.first_try));
                if self.flawless() {
                    ui.label("6つ ぜんぶを いっかいで とどけたよ！");
                }
            } else {
                ui.label(format!(
                    "{} てん ／ もくひょう {} てん",
                    self.score, self.plan.target
                ));
            }
            restart = pill_button(ui, "もういちど しわける", HARBOR).clicked();
        });
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("とどけた にもつの きろく");
            ui.horizontal_wrapped(|ui| {
                for (graph, label) in [
                    (HarborGraph::Bars, "ぼうグラフ"),
                    (HarborGraph::Pie, "えんグラフ"),
                    (HarborGraph::Line, "おれせんグラフ"),
                ] {
                    if ui
                        .add(
                            egui::Button::new(label)
                                .selected(self.graph == graph)
                                .min_size(egui::vec2(44.0, 44.0)),
                        )
                        .clicked()
                    {
                        self.graph = graph;
                        voice.play(VoiceCue::Guide(graph.explanation().1));
                    }
                }
            });
            let (title, cue) = self.graph.explanation();
            ui.horizontal_wrapped(|ui| {
                ui.strong(title);
                voice_button(ui, voice, VoiceCue::Guide(cue), "▶ きく");
            });
            match self.graph {
                HarborGraph::Bars => crate::graph_studio::cargo_bars(ui, SHIPS, self.by_ship),
                HarborGraph::Pie => crate::graph_studio::pie(ui, SHIPS, self.by_ship, "こ"),
                HarborGraph::Line => crate::graph_studio::cargo_line(ui, TIMES, self.by_time),
            }
        });
        if restart {
            *self = self
                .challenge
                .map_or_else(|| Self::new(self.plan.clone()), Self::challenge);
            return false;
        }
        won
    }
}

impl HarborGraph {
    fn explanation(self) -> (&'static str, &'static str) {
        match self {
            Self::Bars => ("ふねごとに とどけた はこの かず", "harbor.graph.bar"),
            Self::Pie => (
                "とどけた はこ ぜんぶのうち、ふねごとの わりあい",
                "harbor.graph.pie",
            ),
            Self::Line => ("じかんごとに とどけた はこの かず", "harbor.graph.line"),
        }
    }
}

pub(super) struct HarborDesk {
    plan: HarborPlan,
    mode: Mode,
    sample: HarborCourse,
    order: usize,
    best: [u8; 3],
    run: SortingRun,
    transfer: Transfer,
    was_clear: bool,
    save_failed: bool,
}

impl Default for HarborDesk {
    fn default() -> Self {
        Self {
            plan: load_project(),
            mode: Mode::Sample,
            sample: HarborCourse::Colors,
            order: 0,
            best: crate::storage::read(CHALLENGE_BEST_KEY).unwrap_or_default(),
            run: SortingRun::new(HarborPlan::sample(false)),
            transfer: Transfer::default(),
            was_clear: false,
            save_failed: false,
        }
    }
}

impl HarborDesk {
    pub(super) fn mode(&self) -> Mode {
        self.mode
    }

    pub(super) fn course_id(&self) -> usize {
        self.sample as usize * CHALLENGE_ORDERS.len() + self.run.challenge.unwrap_or(0)
    }

    pub(super) fn open_editor(&mut self) {
        self.mode = Mode::Edit;
        self.was_clear = false;
    }

    pub(super) fn open_sample(&mut self, sample: HarborCourse) {
        self.mode = Mode::Sample;
        self.sample = sample;
        self.run = match sample {
            HarborCourse::Colors => SortingRun::new(HarborPlan::sample(false)),
            HarborCourse::ColorWeight => SortingRun::new(HarborPlan::sample(true)),
            HarborCourse::Challenge => SortingRun::challenge(self.order),
        };
        self.was_clear = false;
    }

    fn record_best(&mut self) {
        if self.run.first_try > self.best[self.order] {
            let saved: [u8; 3] = crate::storage::read(CHALLENGE_BEST_KEY).unwrap_or_default();
            for (ours, other) in self.best.iter_mut().zip(saved) {
                *ours = (*ours).max(other);
            }
            self.best[self.order] = self.best[self.order].max(self.run.first_try);
            crate::storage::write(CHALLENGE_BEST_KEY, &self.best);
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
    ) -> Option<WorkshopClear> {
        if self.mode == Mode::Sample && self.sample == HarborCourse::Challenge {
            ui.heading(RichText::new("みなとの うでだめし").color(HARBOR));
        } else {
            project_header(ui, "みなとの にもつの しわけ", &art.wharf, HARBOR);
        }
        if let Some(mode) = play_tabs(ui, self.mode) {
            self.mode = mode;
            self.was_clear = false;
            if mode == Mode::Sample {
                self.open_sample(self.sample);
            }
        }
        if self.mode == Mode::Edit {
            self.edit(ui, voice);
            return None;
        }
        if self.mode == Mode::Sample {
            ui.horizontal_wrapped(|ui| {
                for (course, label) in [
                    (HarborCourse::Colors, "いろで しわけ"),
                    (HarborCourse::ColorWeight, "いろと おもさ"),
                    (HarborCourse::Challenge, "うでだめし"),
                ] {
                    if ui
                        .add(
                            egui::Button::new(label)
                                .selected(self.sample == course)
                                .min_size(egui::vec2(44.0, 44.0)),
                        )
                        .clicked()
                        && self.sample != course
                    {
                        self.open_sample(course);
                    }
                }
            });
        } else {
            ui.heading(self.plan.name.trim());
        }
        let tested_project = self.mode == Mode::Test;
        let challenge = !tested_project && self.sample == HarborCourse::Challenge;
        if challenge {
            if self.run.finished() {
                self.record_best();
            }
            ui.strong("ヒントを たよらず、6つの はこを いっかいずつで とどけよう。");
            ui.horizontal_wrapped(|ui| {
                for order in 0..CHALLENGE_ORDERS.len() {
                    let label = format!("ならび {}", order + 1);
                    if ui
                        .add(
                            egui::Button::new(label)
                                .selected(order == self.order)
                                .min_size(egui::vec2(44.0, 44.0)),
                        )
                        .clicked()
                        && self.order != order
                    {
                        self.order = order;
                        self.open_sample(HarborCourse::Challenge);
                    }
                }
            });
            if self.best[self.order] != 0 {
                ui.colored_label(
                    HARBOR,
                    format!("この ならびの じこベスト　{} / 6", self.best[self.order]),
                );
            }
            if self.run.finished() && pill_button(ui, "べつの ならびへ ▶", HARBOR).clicked()
            {
                self.order = (self.order + 1) % CHALLENGE_ORDERS.len();
                self.open_sample(HarborCourse::Challenge);
            }
        } else if !tested_project
            && self.run.finished()
            && self.run.score >= self.run.plan.target
            && pill_button(ui, "ヒントなしの うでだめしへ ▶", HARBOR).clicked()
        {
            self.open_sample(HarborCourse::Challenge);
        }
        let intro = VoiceCue::Guide(match self.sample {
            HarborCourse::ColorWeight if !tested_project => "harbor.advanced",
            HarborCourse::Challenge if !tested_project => "harbor.challenge",
            _ => "harbor.play",
        });
        let cleared = self.run.show(ui, art, voice, intro);
        let just_cleared = cleared && !self.was_clear;
        self.was_clear = cleared;
        if cleared
            && self.mode == Mode::Sample
            && pill_button(ui, "ふねの ルールを かえる ▶", HARBOR).clicked()
        {
            self.open_editor();
        }
        let changed_project = tested_project
            && [false, true]
                .into_iter()
                .all(|advanced| self.run.plan.design_differs(&HarborPlan::sample(advanced)));
        just_cleared.then_some(WorkshopClear {
            game: WorkshopGame::Harbor,
            tested_project,
            changed_project,
            bonus: self.run.flawless().then_some(WorkshopBonus::Flawless),
        })
    }

    fn edit(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) {
        let cue = VoiceCue::Guide("harbor.edit");
        voice.guide(cue);
        voice_button(ui, voice, cue, "▶ つくりかたを きく");
        ui.label("ふねの ルールや にもつを かえて、じぶんで クリアしよう！");
        let before = self.plan.clone();
        if ui.available_width() >= 720.0 {
            ui.columns(2, |columns| {
                self.rules(&mut columns[0]);
                self.cargo_list(&mut columns[1]);
            });
        } else {
            self.rules(ui);
            self.cargo_list(ui);
        }
        let max = self.plan.max_score();
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(MUTED, format!("ぜんぶ せいかいで {max} てん"));
            let valid = max >= self.plan.target;
            ui.add_enabled_ui(valid, |ui| {
                if pill_button(ui, "▶ ためしに あそぶ", HARBOR).clicked() {
                    self.run = SortingRun::new(self.plan.clone());
                    self.mode = Mode::Test;
                    self.was_clear = false;
                    ui.ctx().request_repaint();
                }
            });
            if !valid {
                ui.colored_label(
                    SHIP_COLORS[1],
                    "にもつを ふやすか、もくひょうの てんを 下げよう。",
                );
            }
        });
        self.transfer.show(ui, &mut self.plan);
        if self.plan != before {
            self.save_failed = !save_project(&self.plan);
        }
        if self.save_failed {
            ui.colored_label(
                HARBOR,
                "作品を 自動で ほぞんできませんでした。作品コードを コピーできます。",
            );
        }
    }

    fn rules(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("ふねの ルールと てん");
            ui.label("ゲームの なまえ");
            ui.add(egui::TextEdit::singleline(&mut self.plan.name).char_limit(24));
            ui.colored_label(
                MUTED,
                "いろと おもさが どちらも あう にもつを、うえの ふねから しらべるよ。",
            );
            ui.horizontal_wrapped(|ui| {
                ui.label("さきに しらべる ふね");
                ui.selectable_value(&mut self.plan.second_first, false, SHIPS[0]);
                ui.selectable_value(&mut self.plan.second_first, true, SHIPS[1]);
            });
            for (rank, ship) in self.plan.ship_order().into_iter().enumerate() {
                ui.push_id(ship, |ui| {
                    ui.separator();
                    ui.colored_label(
                        SHIP_COLORS[ship],
                        RichText::new(format!("{} {}", rank + 1, SHIPS[ship])).strong(),
                    );
                    ui.horizontal_wrapped(|ui| {
                        if let Some(rule) = self.plan.rules.get_mut(ship) {
                            egui::ComboBox::from_id_salt("color")
                                .selected_text(rule.tag.map_or("いろは なんでも", Tag::label))
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut rule.tag, None, "いろは なんでも");
                                    for tag in Tag::ALL {
                                        ui.selectable_value(&mut rule.tag, Some(tag), tag.label());
                                    }
                                });
                            egui::ComboBox::from_id_salt("weight")
                                .selected_text(
                                    rule.weight.map_or("おもさは なんでも", Weight::label),
                                )
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut rule.weight,
                                        None,
                                        "おもさは なんでも",
                                    );
                                    for weight in Weight::ALL {
                                        ui.selectable_value(
                                            &mut rule.weight,
                                            Some(weight),
                                            weight.label(),
                                        );
                                    }
                                });
                        } else {
                            ui.label("① と ② の どちらにも あわない にもつ");
                        }
                        ui.label("+");
                        ui.add(egui::DragValue::new(&mut self.plan.points[ship]).range(1..=5));
                        ui.label("てん");
                    });
                });
            }
            ui.horizontal_wrapped(|ui| {
                ui.strong("クリアの もくひょう");
                ui.add(egui::DragValue::new(&mut self.plan.target).range(1..=90));
                ui.label("てん");
            });
        });
    }

    fn cargo_list(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("どの にもつを 出す？");
            ui.colored_label(MUTED, "数を かえると、試す にもつが かわるよ。");
            egui::Grid::new("workshop_cargo")
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("にもつ");
                    ui.strong("こすう");
                    ui.strong("とどけ先");
                    ui.end_row();
                    for (i, Cargo(tag, weight)) in CARGO.into_iter().enumerate() {
                        ui.colored_label(
                            tag.color(),
                            format!("● {}・{}", tag.label(), weight.label()),
                        );
                        ui.push_id(i, |ui| {
                            ui.add(egui::DragValue::new(&mut self.plan.counts[i]).range(0..=3));
                        });
                        ui.label(SHIPS[self.plan.destination(CARGO[i])]);
                        ui.end_row();
                    }
                });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_rules_use_the_first_match_and_a_fallback() {
        let mut plan = HarborPlan::sample(true);
        assert_eq!(plan.destination(CARGO[1]), 0);
        assert_eq!(plan.destination(CARGO[3]), 1);
        assert_eq!(plan.destination(CARGO[0]), 2);
        plan.second_first = true;
        assert_eq!(plan.destination(CARGO[1]), 1);
        assert_eq!(HarborPlan::from_code(&plan.code()), Some(plan));
    }

    #[test]
    fn every_crate_scores_at_most_once_and_perfect_play_reaches_the_maximum() {
        for harder in [false, true] {
            let plan = HarborPlan::sample(harder);
            let mut run = SortingRun::new(plan.clone());
            while let Some(&cargo) = run.deck.get(run.index) {
                assert_eq!(run.choose(plan.destination(cargo)), Some(true));
                assert_eq!(run.choose(0), None);
                run.advance();
            }
            assert_eq!(run.score, plan.max_score());
            assert!(run.score >= plan.target);
            assert_eq!(
                run.by_ship
                    .iter()
                    .map(|&count| usize::from(count))
                    .sum::<usize>(),
                run.deck.len()
            );
            assert_eq!(run.by_time, if harder { [4, 3, 3] } else { [2, 2, 2] });
        }
    }

    #[test]
    fn a_wrong_sort_can_be_corrected_without_counting_the_box_twice() {
        let plan = HarborPlan::sample(false);
        let mut run = SortingRun::new(plan.clone());
        let expected = plan.destination(run.deck[0]);
        assert_eq!(run.choose((expected + 1) % SHIPS.len()), Some(false));
        assert_eq!(run.by_time, [0, 0, 0]);
        run.retry();
        assert_eq!(run.choose(expected), Some(true));
        run.retry();
        assert_eq!(run.choose(expected), None);
        assert_eq!(run.by_ship[expected], 1);
        assert_eq!(run.by_time, [1, 0, 0]);
    }

    #[test]
    fn every_challenge_order_has_six_boxes_and_only_first_answers_count() {
        for order in 0..CHALLENGE_ORDERS.len() {
            let mut run = SortingRun::challenge(order);
            assert_eq!(run.deck.len(), 6);
            for cargo in CARGO {
                assert_eq!(run.deck.iter().filter(|&&item| item == cargo).count(), 1);
            }
            while let Some(&cargo) = run.deck.get(run.index) {
                let expected = run.plan.destination(cargo);
                if order == 0 && run.index == 0 {
                    assert_eq!(run.choose((expected + 1) % SHIPS.len()), Some(false));
                    run.retry();
                }
                assert_eq!(run.choose(expected), Some(true));
                run.advance();
            }
            assert_eq!(run.first_try, if order == 0 { 5 } else { 6 });
            assert_eq!(run.flawless(), order != 0);
            assert_eq!(run.score, run.plan.max_score());
        }
    }
}
