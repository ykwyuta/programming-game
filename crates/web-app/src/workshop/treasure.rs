use super::{
    Blueprint, Mode, TREASURE, Transfer, WorkshopArt, WorkshopBonus, WorkshopClear, WorkshopGame,
    load_project, play_tabs, project_header, save_project,
};
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{INK, MUTED, card_frame, pill_button, voice_button};
use crate::thinking::{Board, ThinkingGame, TreasureMarkers};
use eframe::egui::{self, Color32, Ui};
use serde::{Deserialize, Serialize};

const SIDE: usize = 7;
const SHORT_LIMIT: usize = 3;
const BEST_KEY: &str = "joho-treasure-best-v1";

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum TreasureCourse {
    KeyPath,
    Short,
    Forks,
}

impl TreasureCourse {
    fn game(self) -> ThinkingGame {
        let mut plan = TreasurePlan::sample(self == Self::Forks);
        if self == Self::Short {
            plan.budget = SHORT_LIMIT as u8;
        }
        plan.game().expect("valid sample")
    }

    fn best_index(self) -> usize {
        usize::from(self == Self::Forks)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
enum Tile {
    Floor,
    Wall,
    Start,
    Key,
    Chest,
}

impl Tile {
    const PALETTE: [Self; 5] = [Self::Floor, Self::Wall, Self::Start, Self::Key, Self::Chest];

    fn label(self) -> &'static str {
        match self {
            Self::Floor => "みち",
            Self::Wall => "かべ",
            Self::Start => "スタート",
            Self::Key => "カギ",
            Self::Chest => "たからばこ",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Layout([[Tile; SIDE]; SIDE]);

impl Layout {
    fn example(rows: [&str; SIDE]) -> Self {
        Self(rows.map(|row| {
            std::array::from_fn(|x| match row.as_bytes()[x] {
                b'#' => Tile::Wall,
                b'S' => Tile::Start,
                b'K' => Tile::Key,
                b'T' => Tile::Chest,
                _ => Tile::Floor,
            })
        }))
    }

    fn board(&self) -> Option<Board> {
        let mut path = Vec::new();
        let mut start = None;
        let mut key = None;
        let mut chest = None;
        for (y, row) in self.0.iter().enumerate() {
            for (x, &tile) in row.iter().enumerate() {
                if tile == Tile::Wall {
                    continue;
                }
                path.push((x, y));
                let marker = match tile {
                    Tile::Start => &mut start,
                    Tile::Key => &mut key,
                    Tile::Chest => &mut chest,
                    _ => continue,
                };
                if marker.replace((x, y)).is_some() {
                    return None;
                }
            }
        }
        Some(Board::custom(SIDE, path, start?, chest?, key))
    }

    fn paint(&mut self, x: usize, y: usize, tool: Tile) -> bool {
        let previous = self.0[y][x];
        if previous == tool {
            return true;
        }
        if matches!(previous, Tile::Start | Tile::Chest)
            || (previous == Tile::Key && matches!(tool, Tile::Start | Tile::Chest))
        {
            return false;
        }
        if matches!(tool, Tile::Start | Tile::Key | Tile::Chest) {
            self.0
                .iter_mut()
                .flatten()
                .filter(|tile| **tile == tool)
                .for_each(|tile| *tile = Tile::Floor);
        }
        self.0[y][x] = tool;
        true
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct TreasurePlan {
    name: String,
    layouts: [Layout; 2],
    two_courses: bool,
    repeats: bool,
    branches: bool,
    budget: u8,
}

impl Default for TreasurePlan {
    fn default() -> Self {
        let first = Layout::example([
            "#######", "#S.K###", "###.###", "###..T#", "####.##", "#######", "#######",
        ]);
        Self {
            name: "じぶんの たからさがし".to_owned(),
            layouts: [first.clone(), first],
            two_courses: false,
            repeats: true,
            branches: false,
            budget: 6,
        }
    }
}

impl Blueprint for TreasurePlan {
    const KEY: &'static str = "joho-treasure-v1";

    fn well_formed(&self) -> bool {
        self.name.chars().count() <= 24
            && (1..=24).contains(&self.budget)
            && self.layouts.iter().all(|layout| layout.board().is_some())
    }
}

impl TreasurePlan {
    fn design_differs(&self, other: &Self) -> bool {
        self.two_courses != other.two_courses
            || self.repeats != other.repeats
            || self.branches != other.branches
            || self.budget != other.budget
            || self.layouts[0] != other.layouts[0]
            || (self.two_courses && self.layouts[1] != other.layouts[1])
    }

    fn sample(challenge: bool) -> Self {
        if !challenge {
            return Self::default();
        }
        Self {
            name: "2つの わかれみち".to_owned(),
            layouts: [
                Layout::example([
                    "#######", "#######", "##.K.##", "S..#..T", "#######", "#######", "#######",
                ]),
                Layout::example([
                    "#######", "#######", "#######", "S..#..T", "##.K.##", "#######", "#######",
                ]),
            ],
            two_courses: true,
            repeats: true,
            branches: true,
            budget: 5,
        }
    }

    fn game(&self) -> Option<ThinkingGame> {
        let count = usize::from(self.two_courses) + 1;
        let boards = self.layouts[..count]
            .iter()
            .map(Layout::board)
            .collect::<Option<Vec<_>>>()?;
        Some(ThinkingGame::for_workshop(
            boards,
            usize::from(self.budget),
            self.repeats,
            self.branches,
        ))
    }
}

pub(super) struct TreasureDesk {
    plan: TreasurePlan,
    mode: Mode,
    sample: TreasureCourse,
    best: [Option<usize>; 2],
    game: ThinkingGame,
    tool: Tile,
    course: usize,
    warning: &'static str,
    transfer: Transfer,
    was_clear: bool,
    save_failed: bool,
}

impl Default for TreasureDesk {
    fn default() -> Self {
        Self {
            plan: load_project(),
            mode: Mode::Sample,
            sample: TreasureCourse::KeyPath,
            best: crate::storage::read(BEST_KEY).unwrap_or_default(),
            game: TreasureCourse::KeyPath.game(),
            tool: Tile::Wall,
            course: 0,
            warning: "",
            transfer: Transfer::default(),
            was_clear: false,
            save_failed: false,
        }
    }
}

impl TreasureDesk {
    pub(super) fn mode(&self) -> Mode {
        self.mode
    }

    pub(super) fn course_id(&self) -> usize {
        self.sample as usize
    }

    pub(super) fn open_editor(&mut self) {
        self.mode = Mode::Edit;
        self.tool = Tile::Chest;
        self.was_clear = false;
    }

    pub(super) fn open_sample(&mut self, sample: TreasureCourse) {
        self.mode = Mode::Sample;
        self.sample = sample;
        self.game = sample.game();
        self.was_clear = false;
    }

    fn record_best(&mut self, count: usize) {
        let saved: [Option<usize>; 2] = crate::storage::read(BEST_KEY).unwrap_or_default();
        for (best, other) in self.best.iter_mut().zip(saved) {
            *best = best.iter().copied().chain(other).min();
        }
        let best = &mut self.best[self.sample.best_index()];
        if best.is_none_or(|previous| count < previous) {
            *best = Some(count);
            crate::storage::write(BEST_KEY, &self.best);
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
    ) -> Option<WorkshopClear> {
        project_header(ui, "ピコの たからさがし", &art.cove, TREASURE);
        if let Some(mode) = play_tabs(ui, self.mode) {
            self.mode = mode;
            self.was_clear = false;
            if mode == Mode::Sample {
                self.open_sample(self.sample);
            }
        }
        if self.mode == Mode::Edit {
            self.edit(ui, art, voice);
            return None;
        }
        if self.mode == Mode::Sample {
            ui.horizontal_wrapped(|ui| {
                for (course, label) in [
                    (TreasureCourse::KeyPath, "カギの こみち"),
                    (TreasureCourse::Short, "3ブロックで"),
                    (TreasureCourse::Forks, "2つの わかれみち"),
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
            if let Some(best) = self.best[self.sample.best_index()] {
                ui.colored_label(TREASURE, format!("じこベスト　{best} ブロック"));
            }
        } else {
            ui.heading(self.plan.name.trim());
        }
        let markers = TreasureMarkers {
            key: &art.key,
            chest: &art.chest,
        };
        let short = self.mode == Mode::Sample && self.sample == TreasureCourse::Short;
        let cleared = self.game.show(ui, voice, Some(markers), short);
        let just_cleared = cleared && !self.was_clear;
        self.was_clear = cleared;
        let mut bonus = None;
        let tested_project = self.mode == Mode::Test;
        if let Some(count) = self
            .game
            .cleared_command_count()
            .filter(|_| !tested_project)
        {
            if just_cleared {
                self.record_best(count);
            }
            bonus = match self.sample {
                TreasureCourse::Forks => Some(WorkshopBonus::Forks),
                _ if count <= SHORT_LIMIT => Some(WorkshopBonus::Shortcut),
                _ => None,
            };
            ui.strong(format!("こんかいは {count} ブロック！"));
            ui.horizontal_wrapped(|ui| {
                if count > SHORT_LIMIT && self.sample == TreasureCourse::KeyPath {
                    if pill_button(ui, "3ブロックで ちょうせん ▶", TREASURE).clicked() {
                        self.open_sample(TreasureCourse::Short);
                    }
                } else if self.sample != TreasureCourse::Forks
                    && pill_button(ui, "2つの わかれみちへ ▶", TREASURE).clicked()
                {
                    self.open_sample(TreasureCourse::Forks);
                }
                if ui.button("たからばこの ばしょを かえる").clicked() {
                    self.open_editor();
                }
            });
        }
        let changed_project = tested_project
            && [false, true]
                .into_iter()
                .all(|advanced| self.plan.design_differs(&TreasurePlan::sample(advanced)));
        just_cleared.then_some(WorkshopClear {
            game: WorkshopGame::Treasure,
            tested_project,
            changed_project,
            bonus,
        })
    }

    fn edit(&mut self, ui: &mut Ui, art: &WorkshopArt, voice: &mut VoicePlayer) {
        let cue = VoiceCue::Guide("treasure.edit");
        voice.guide(cue);
        voice_button(ui, voice, cue, "▶ つくりかたを きく");
        ui.label("みちや たからばこの ばしょを かえて、じぶんで クリアしよう！");
        let before = self.plan.clone();
        if ui.available_width() >= 710.0 {
            ui.columns(2, |columns| {
                self.rules(&mut columns[0]);
                self.board_editor(&mut columns[1], art);
            });
        } else {
            self.rules(ui);
            self.board_editor(ui, art);
        }
        ui.horizontal_wrapped(|ui| {
            if pill_button(ui, "▶ ためしに あそぶ", TREASURE).clicked() {
                if let Some(game) = self.plan.game().filter(ThinkingGame::can_clear) {
                    self.game = game;
                    self.mode = Mode::Test;
                    self.warning = "";
                    self.was_clear = false;
                    ui.ctx().request_repaint();
                } else {
                    self.warning = "カギや たからばこまで いけるかな？ みちと、つかえる ブロックの かずを たしかめよう。";
                    voice.play(VoiceCue::Guide("treasure.invalid"));
                }
            }
            if !self.warning.is_empty() {
                ui.colored_label(TREASURE, self.warning);
            }
        });
        if self.transfer.show(ui, &mut self.plan) {
            self.course = 0;
            self.warning = "";
        }
        if self.plan != before {
            self.save_failed = !save_project(&self.plan);
        }
        if self.save_failed {
            ui.colored_label(
                TREASURE,
                "作品を 自動で ほぞんできませんでした。作品コードを コピーできます。",
            );
        }
    }

    fn rules(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("コースの ルール");
            ui.label("ゲームの なまえ");
            ui.add(egui::TextEdit::singleline(&mut self.plan.name).char_limit(24));
            ui.horizontal_wrapped(|ui| {
                ui.label("つかえる ブロック");
                ui.add(egui::DragValue::new(&mut self.plan.budget).range(1..=24));
                ui.label("こ まで");
            });
            ui.checkbox(&mut self.plan.repeats, "いどうを くりかえす");
            ui.checkbox(&mut self.plan.branches, "「もし」で かべを 調べる");
            if ui
                .checkbox(
                    &mut self.plan.two_courses,
                    "おなじ めいれいで 2つの コースを すすむ",
                )
                .changed()
                && !self.plan.two_courses
            {
                self.course = 0;
            }
            ui.colored_label(
                MUTED,
                "カギを おいた コースでは、カギを とると たからばこが あくよ。",
            );
        });
    }

    fn board_editor(&mut self, ui: &mut Ui, art: &WorkshopArt) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("マスを えらんで コースを つくる");
            if self.plan.two_courses {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.course, 0, "コース A");
                    ui.selectable_value(&mut self.course, 1, "コース B");
                });
            }
            ui.horizontal_wrapped(|ui| {
                for tool in Tile::PALETTE {
                    ui.selectable_value(&mut self.tool, tool, tool.label());
                }
            });
            let cell = (ui.available_width() / SIDE as f32).min(50.0);
            let size = egui::Vec2::splat(cell * SIDE as f32);
            let (grid, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let layout = &mut self.plan.layouts[self.course];
            for y in 0..SIDE {
                for x in 0..SIDE {
                    let rect = egui::Rect::from_min_size(
                        grid.min + egui::vec2(x as f32, y as f32) * cell,
                        egui::Vec2::splat(cell - 3.0),
                    );
                    let tile = layout.0[y][x];
                    let response = ui
                        .interact(
                            rect,
                            ui.make_persistent_id(("tile", self.course, x, y)),
                            egui::Sense::click(),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            true,
                            format!("{}だん {}れつ {}", y + 1, x + 1, tile.label()),
                        )
                    });
                    let fill = match tile {
                        Tile::Wall => Color32::from_rgb(83, 103, 87),
                        Tile::Start => Color32::from_rgb(171, 224, 233),
                        _ => Color32::from_rgb(238, 231, 195),
                    };
                    ui.painter().rect_filled(rect, 5.0, fill);
                    if response.hovered() || response.has_focus() {
                        ui.painter().rect_stroke(
                            rect,
                            5.0,
                            egui::Stroke::new(2.0, TREASURE),
                            egui::StrokeKind::Inside,
                        );
                    }
                    match tile {
                        Tile::Key => egui::Image::new(&art.key).paint_at(ui, rect.shrink(3.0)),
                        Tile::Chest => egui::Image::new(&art.chest).paint_at(ui, rect.shrink(2.0)),
                        Tile::Start => {
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "S",
                                egui::FontId::proportional(cell * 0.48),
                                INK,
                            );
                        }
                        _ => {}
                    }
                    if response.clicked() {
                        self.warning = if layout.paint(x, y, self.tool) {
                            ""
                        } else {
                            "そこには 目じるしが あるよ。べつの マスを えらぼう。"
                        };
                    }
                }
            }
            ui.colored_label(
                MUTED,
                "カギを けすときは「みち」を えらんで、カギの マスを おしてね。",
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_samples_are_solvable_and_round_trip_through_project_code() {
        for harder in [false, true] {
            let plan = TreasurePlan::sample(harder);
            assert_eq!(TreasurePlan::from_code(&plan.code()), Some(plan.clone()));
            assert!(plan.game().unwrap().can_clear());
        }
    }

    #[test]
    fn the_short_course_needs_exactly_three_blocks() {
        assert!(TreasureCourse::Short.game().can_clear());
        let plan = TreasurePlan {
            budget: 2,
            ..TreasurePlan::default()
        };
        assert!(!plan.game().unwrap().can_clear());
    }

    #[test]
    fn editor_preserves_unique_markers_and_solver_rejects_an_isolated_chest() {
        let mut plan = TreasurePlan::default();
        let course = &mut plan.layouts[0];
        assert!(!course.paint(1, 1, Tile::Wall));
        assert!(!course.paint(3, 1, Tile::Start));
        assert!(course.paint(2, 1, Tile::Start));
        assert_eq!(course.0[1][1], Tile::Floor);
        assert!(course.paint(4, 3, Tile::Wall));
        assert!(plan.game().is_some_and(|game| !game.can_clear()));
    }
}
