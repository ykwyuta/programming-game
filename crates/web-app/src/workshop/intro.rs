use super::{TREASURE, WorkshopArt};
use crate::adventure::cover;
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{INK, PicoMood, draw_pico_avatar, highlight_target, pill_button, voice_button};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, Ui, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};

const SAVE_KEY: &str = "joho-first-treasure-v1";
const GOLD: Color32 = Color32::from_rgb(255, 201, 75);
type Cell = (usize, usize);
const CHECKPOINT: Cell = (1, 0);
const FIRST_CHEST: Cell = (1, 1);

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Serialize)]
enum Step {
    #[default]
    Key,
    Chest,
    Place,
    Try(Side),
    Done(Side),
}

#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
enum Side {
    Left,
    Right,
}

impl Side {
    fn cell(self) -> Cell {
        match self {
            Self::Left => (0, 0),
            Self::Right => (2, 0),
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
    step: Step,
    was_completed: bool,
    mistake: bool,
    motion: Option<(Step, f64)>,
}

impl Default for TreasureIntro {
    fn default() -> Self {
        let (step, was_completed) = crate::storage::read(SAVE_KEY).unwrap_or_default();
        Self {
            step,
            was_completed,
            mistake: false,
            motion: None,
        }
    }
}

impl TreasureIntro {
    pub fn started(&self) -> bool {
        self.step != Step::Key
    }

    pub fn completed(&self) -> bool {
        self.was_completed
    }

    pub fn opened_chest(&self) -> bool {
        self.was_completed || matches!(self.step, Step::Place | Step::Try(_) | Step::Done(_))
    }

    pub fn restart(&mut self) {
        self.mistake = false;
        self.motion = None;
        self.advance(Step::Key);
    }

    fn advance(&mut self, step: Step) {
        self.step = step;
        self.was_completed |= matches!(step, Step::Done(_));
        crate::storage::write(SAVE_KEY, &(self.step, self.was_completed));
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
    ) -> IntroAction {
        let now = ui.input(|input| input.time);
        let motion = self
            .motion
            .map(|(from, start)| (from, ((now - start) / 0.36) as f32));
        let mut action = IntroAction::Stay;
        if motion.is_some_and(|(_, t)| t >= 1.0) {
            self.motion = None;
            action = match self.step {
                Step::Place => IntroAction::FoundTreasure,
                Step::Done(_) => IntroAction::CreatedCourse,
                _ => IntroAction::Stay,
            };
        }
        if self.motion.is_some() {
            ui.ctx().request_repaint();
        }
        let shown = motion
            .filter(|(_, t)| *t < 1.0)
            .map_or(self.step, |(from, _)| from);
        let (message, key) = match (shown, self.mistake) {
            (Step::Key, false) => ("みぎへ すすんで、カギを とろう！", "intro.key"),
            (Step::Chest, false) => ("カギを ゲット！ したへ すすもう。", "intro.chest"),
            (Step::Place, _) => (
                "たからばこが あいた！ こんどは すきな マスに おこう。",
                "intro.place",
            ),
            (Step::Try(Side::Left), false) => {
                ("ばしょが かわったね。ひだりへ すすもう！", "intro.try.left")
            }
            (Step::Try(Side::Right), false) => {
                ("ばしょが かわったね。みぎへ すすもう！", "intro.try.right")
            }
            (Step::Done(_), _) => ("じぶんで つくった コースを クリア！", "intro.done"),
            (_, true) => ("ひかっている マスの むきを みてね。", "intro.retry"),
        };
        let cue = VoiceCue::Guide(key);
        voice.guide(cue);

        cover(
            ui,
            &art.cove,
            (ui.available_width() * 0.24).clamp(78.0, 130.0),
            13.0,
        );
        ui.heading(RichText::new("ピコと はじめての たからさがし").color(TREASURE));
        ui.horizontal(|ui| {
            voice_button(ui, voice, cue, "▶ きく");
            ui.add(egui::Label::new(RichText::new(message).strong()).wrap());
        });

        let (animal, chest) = match shown {
            Step::Key => ((0, 0), FIRST_CHEST),
            Step::Chest | Step::Try(_) => (CHECKPOINT, shown.chest()),
            Step::Place | Step::Done(_) => (shown.chest(), shown.chest()),
        };
        let size = (ui.available_width() / 4.0).clamp(55.0, 91.0);
        let (board, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), size * 2.0 + 20.0),
            egui::Sense::hover(),
        );
        let origin = pos2(board.center().x - size * 1.5, board.min.y + 10.0);
        let center = |(x, y): Cell| origin + vec2((x as f32 + 0.5) * size, (y as f32 + 0.5) * size);
        let painter = ui.painter_at(board);
        painter.rect_filled(board, 16.0, Color32::from_rgb(23, 67, 76));
        let target = match shown {
            Step::Key => Some(CHECKPOINT),
            Step::Chest | Step::Try(_) => Some(chest),
            _ => None,
        };
        for y in 0..2 {
            for x in 0..3 {
                let cell = (x, y);
                let active = y == 0 || cell == FIRST_CHEST;
                let rect = Rect::from_center_size(center(cell), Vec2::splat(size - 5.0));
                painter.rect_filled(
                    rect,
                    9.0,
                    if active {
                        Color32::from_rgb(238, 231, 201)
                    } else {
                        Color32::from_rgb(50, 92, 98)
                    },
                );
                if target == Some(cell) {
                    painter.rect_stroke(
                        rect.shrink(2.0),
                        9.0,
                        Stroke::new(4.0, GOLD),
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        let icon = |cell| Rect::from_center_size(center(cell), Vec2::splat(size * 0.69));
        if shown == Step::Key {
            painter.image(art.key.id(), icon(CHECKPOINT), uv, Color32::WHITE);
        }
        let open = matches!(shown, Step::Place | Step::Done(_));
        let rect = icon(chest);
        if open {
            let split = rect.top() + rect.height() * 0.52;
            let lift = rect.height() * 0.17;
            painter.rect_filled(
                Rect::from_center_size(
                    pos2(rect.center().x, split),
                    vec2(rect.width() * 0.84, lift * 2.0),
                ),
                6.0,
                TREASURE,
            );
            painter.image(
                art.chest.id(),
                Rect::from_min_max(pos2(rect.left(), split), rect.max),
                Rect::from_min_max(pos2(0.0, 0.52), uv.max),
                Color32::WHITE,
            );
            painter.image(
                art.chest.id(),
                Rect::from_min_max(rect.min, pos2(rect.right(), split)).translate(vec2(0.0, -lift)),
                Rect::from_min_max(uv.min, pos2(1.0, 0.52)),
                Color32::WHITE,
            );
            painter.text(
                rect.center_top() - vec2(0.0, 3.0),
                egui::Align2::CENTER_CENTER,
                "★",
                egui::FontId::proportional(size * 0.34),
                GOLD,
            );
        } else {
            painter.image(art.chest.id(), rect, uv, Color32::WHITE);
        }
        let pico = if open {
            center(chest) - vec2(size * 0.27, size * 0.03)
        } else {
            center(animal)
        };
        let pico = motion.filter(|(_, t)| *t < 1.0).map_or(pico, |(_, t)| {
            pico.lerp(center(target.unwrap_or(animal)), t.clamp(0.0, 1.0))
        });
        draw_pico_avatar(
            &painter,
            pico + vec2(0.0, size * 0.08),
            size / 74.0,
            if open {
                PicoMood::Happy
            } else {
                PicoMood::Normal
            },
        );

        if self.motion.is_some() {
            return action;
        }
        match self.step {
            Step::Place => {
                for (side, label) in [(Side::Left, "ひだりに おく"), (Side::Right, "みぎに おく")]
                {
                    let rect =
                        Rect::from_center_size(center(side.cell()), Vec2::splat(size - 12.0));
                    let response = ui.put(
                        rect,
                        egui::Button::new(RichText::new("ここ").strong().color(INK)).fill(GOLD),
                    );
                    if response.on_hover_text(label).clicked() {
                        self.advance(Step::Try(side));
                        ui.ctx().request_repaint();
                    }
                }
            }
            Step::Done(_) => {
                ui.horizontal_wrapped(|ui| {
                    if pill_button(ui, "ブロックで あそぶ ▶", TREASURE).clicked() {
                        action = IntroAction::Blocks;
                    }
                    if pill_button(ui, "もっと つくる", Color32::from_rgb(25, 103, 117)).clicked()
                    {
                        action = IntroAction::Workshop;
                    }
                    if ui.button("もういちど おく").clicked() {
                        self.advance(Step::Place);
                    }
                });
            }
            step => {
                let (correct, next) = match step {
                    Step::Key => (0, Step::Chest),
                    Step::Chest => (1, Step::Place),
                    Step::Try(Side::Left) => (2, Step::Done(Side::Left)),
                    Step::Try(Side::Right) => (0, Step::Done(Side::Right)),
                    _ => unreachable!(),
                };
                ui.horizontal_wrapped(|ui| {
                    for (index, label) in ["→ みぎ", "↓ した", "← ひだり"].into_iter().enumerate()
                    {
                        let response = pill_button(
                            ui,
                            label,
                            if index == correct {
                                TREASURE
                            } else {
                                Color32::from_rgb(51, 101, 114)
                            },
                        );
                        if index == correct {
                            highlight_target(ui, &response);
                        }
                        if response.clicked() {
                            self.mistake = index != correct;
                            if !self.mistake {
                                self.motion = Some((step, now));
                                self.advance(next);
                            } else {
                                voice.play(VoiceCue::Guide("intro.retry"));
                            }
                            ui.ctx().request_repaint();
                        }
                    }
                });
            }
        }
        action
    }
}

impl Step {
    fn chest(self) -> Cell {
        match self {
            Self::Try(side) | Self::Done(side) => side.cell(),
            _ => FIRST_CHEST,
        }
    }
}
