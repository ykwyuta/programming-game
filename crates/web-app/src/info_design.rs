use crate::audio::{VoiceCue, VoicePlayer};
use crate::graph_studio::GraphStudio;
use crate::theme::{INK, MUTED, PicoMood, card_frame, draw_pico_guide, pill_button};
use eframe::egui::{self, Color32, RichText, Ui};

struct Survey {
    title: &'static str,
    task: &'static str,
    groups: [&'static str; 3],
    cards: &'static [(&'static str, usize)],
}

const SURVEYS: [Survey; 12] = [
    Survey {
        title: "くだもの いちば",
        task: "くだものを いろごとに わけて、おみせの ひとに かずを つたえよう。",
        groups: ["あか", "きいろ", "みどり"],
        cards: &[
            ("あかい りんご", 0),
            ("バナナ", 1),
            ("いちご", 0),
            ("あおりんご", 2),
            ("レモン", 1),
            ("さくらんぼ", 0),
        ],
    },
    Survey {
        title: "みなとの のりもの",
        task: "みなとで みつけた のりものを、どこを とおるかで わけよう。",
        groups: ["うみ", "みち", "そら"],
        cards: &[
            ("ヨット", 0),
            ("バス", 1),
            ("ヘリコプター", 2),
            ("フェリー", 0),
            ("タクシー", 1),
            ("カヌー", 0),
        ],
    },
    Survey {
        title: "おてんき かんそく",
        task: "そらの きろくを ならべて、どんな てんきの ひが あったか しらべよう。",
        groups: ["はれ", "くもり", "あめ"],
        cards: &[
            ("げつようび・はれ", 0),
            ("かようび・くもり", 1),
            ("すいようび・はれ", 0),
            ("もくようび・あめ", 2),
            ("きんようび・くもり", 1),
            ("どようび・はれ", 0),
            ("にちようび・はれ", 0),
        ],
    },
    Survey {
        title: "はまべの たから",
        task: "はまべの たからものを、しゅるいごとに はこへ いれよう。",
        groups: ["かい", "いし", "き"],
        cards: &[
            ("まるい いし", 1),
            ("ほそい きのえだ", 2),
            ("ピンクの かいがら", 0),
            ("しろい いし", 1),
            ("しましまの いし", 1),
            ("ながい ながれぎ", 2),
        ],
    },
    Survey {
        title: "としょかんの おたより",
        task: "かりられた ほんの しゅるいを しらべて、としょかんの おたよりを つくろう。",
        groups: ["おはなし", "ずかん", "まんが"],
        cards: &[
            ("うみの いきもの ずかん", 1),
            ("ロボットの ぼうけん まんが", 2),
            ("ほしの おはなし", 0),
            ("くさばなの ずかん", 1),
            ("かいぞく まんが", 2),
            ("わらえる まんが", 2),
        ],
    },
    Survey {
        title: "こうぼうの かたち",
        task: "こうぼうに とどいた ざいりょうを、かたちで わけよう。",
        groups: ["まる", "さんかく", "しかく"],
        cards: &[
            ("まるい ボタン", 0),
            ("しかくい タイル", 2),
            ("さんかくの はた", 1),
            ("しかくい ふだ", 2),
            ("まるい おさら", 0),
            ("しかくい はこ", 2),
        ],
    },
    Survey {
        title: "おまつりの にんきもの",
        task: "おまつりで きいた『なにを したい？』の こたえを あつめよう。",
        groups: ["おどる", "うたう", "かく"],
        cards: &[
            ("みんなで おどる", 0),
            ("うみの うたを うたう", 1),
            ("ピコの えを かく", 2),
            ("たいこに あわせて おどる", 0),
            ("ソロで うたう", 1),
            ("すきな うたを うたう", 1),
            ("ともだちと うたう", 1),
        ],
    },
    Survey {
        title: "いきもの たんけん",
        task: "たんけんちゅうに みつけた いきものを、どこで みたかで わけよう。",
        groups: ["き", "くさ", "いけ"],
        cards: &[
            ("きのうえの すずめ", 0),
            ("くさのうえの バッタ", 1),
            ("いけのなかの メダカ", 2),
            ("いけに うかぶ カモ", 2),
            ("くさのうえの チョウ", 1),
            ("いけのなかの フナ", 2),
        ],
    },
    Survey {
        title: "しまの スポーツ",
        task: "みんなが ためしてみたい スポーツを しらべて、たいけんかいの さんこうに しよう。",
        groups: ["サッカー", "テニス", "すいえい"],
        cards: &[
            ("ミナ・テニス", 1),
            ("ルイ・サッカー", 0),
            ("ユウ・サッカー", 0),
            ("ハナ・すいえい", 2),
            ("ソラ・テニス", 1),
            ("ナツ・サッカー", 0),
        ],
    },
    Survey {
        title: "おひるの ちゅうもん",
        task: "おひるごはんの ちゅうもんを まとめて、コックさんに とどけよう。",
        groups: ["パン", "ごはん", "めん"],
        cards: &[
            ("あんパン", 0),
            ("おにぎり", 1),
            ("うどん", 2),
            ("やきそば", 2),
            ("ジャムパン", 0),
            ("パスタ", 2),
            ("そうめん", 2),
        ],
    },
    Survey {
        title: "はなの かんさつ",
        task: "はなだんに さいた はなを いろごとに きろくしよう。",
        groups: ["しろ", "むらさき", "きいろ"],
        cards: &[
            ("むらさきの スミレ", 1),
            ("しろい デイジー", 0),
            ("きいろい チューリップ", 2),
            ("むらさきの パンジー", 1),
            ("むらさきの アヤメ", 1),
            ("しろい ユリ", 0),
        ],
    },
    Survey {
        title: "こうえんで あそぼう",
        task: "こうえんに きた ひとが、なにで あそんでいたかを まとめよう。",
        groups: ["ブランコ", "すなば", "すべりだい"],
        cards: &[
            ("ソラ・すなば", 1),
            ("ユウ・ブランコ", 0),
            ("ミナ・すべりだい", 2),
            ("ハナ・すなば", 1),
            ("ルイ・すなば", 1),
            ("ナツ・すべりだい", 2),
        ],
    },
];

const COLORS: [Color32; 3] = [
    Color32::from_rgb(38, 115, 151),
    Color32::from_rgb(164, 92, 40),
    Color32::from_rgb(71, 115, 66),
];

pub struct InfoDesignGame {
    activity: Activity,
}

enum Activity {
    Sort(SortGame),
    Graph(GraphStudio),
}

impl Default for InfoDesignGame {
    fn default() -> Self {
        Self::for_stage(1, 1)
    }
}

impl InfoDesignGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        let activity = if level < 3 {
            Activity::Sort(SortGame::for_stage(level, step))
        } else {
            Activity::Graph(GraphStudio::new(level, step))
        };
        Self { activity }
    }

    pub fn ui(&mut self, ui: &mut Ui, level: u8, step: u8, voice: &mut VoicePlayer) -> bool {
        match &mut self.activity {
            Activity::Sort(game) => game.ui(ui, level, step, voice),
            Activity::Graph(game) => game.ui(ui, voice),
        }
    }
}

struct SortGame {
    survey: &'static Survey,
    sorted: usize,
    counts: [usize; 3],
    bars: [f32; 3],
    feedback: String,
    mood: PicoMood,
    cleared: bool,
}

impl SortGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        let index = (usize::from(step - 1) + usize::from(level - 1) * 3) % SURVEYS.len();
        let survey = &SURVEYS[index];
        Self {
            survey,
            sorted: 0,
            counts: [0; 3],
            bars: [0.0; 3],
            feedback: survey.task.to_owned(),
            mood: PicoMood::Normal,
            cleared: false,
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, level: u8, step: u8, voice: &mut VoicePlayer) -> bool {
        let dt = ui.input(|i| i.stable_dt).min(0.05);
        for (bar, count) in self.bars.iter_mut().zip(self.counts) {
            let difference = count as f32 - *bar;
            if difference.abs() < 0.02 {
                *bar = count as f32;
            } else {
                *bar += difference * (1.0 - (-12.0 * dt).exp());
                ui.ctx().request_repaint();
            }
        }

        let cue = if self.cleared {
            VoiceCue::Clear
        } else if self.mood == PicoMood::Surprised {
            VoiceCue::Guide("sort.retry")
        } else if self.sorted == self.survey.cards.len() {
            VoiceCue::Guide("sort.quiz")
        } else if level == 2 {
            VoiceCue::Guide("sort.picture")
        } else {
            VoiceCue::Guide("sort.start")
        };
        draw_pico_guide(ui, self.mood, &self.feedback, voice, cue);
        ui.add_space(6.0);
        let restart = if ui.available_width() >= 760.0 {
            ui.columns(2, |columns| {
                let restart = self.challenge(&mut columns[0], level, step);
                self.chart(&mut columns[1], level == 2);
                restart
            })
        } else {
            self.chart(ui, level == 2);
            self.challenge(ui, level, step)
        };
        if restart {
            *self = Self::for_stage(level, step);
        }
        self.cleared
    }

    fn challenge(&mut self, ui: &mut Ui, level: u8, step: u8) -> bool {
        card_frame()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(self.survey.title)
                        .size(21.0)
                        .strong()
                        .color(INK),
                );
                ui.label(
                    RichText::new(format!(
                        "しわけ {} / {}",
                        self.sorted,
                        self.survey.cards.len()
                    ))
                    .color(MUTED),
                );
                ui.add_space(6.0);
                if let Some(&(item, correct)) = self.survey.cards.get(self.sorted) {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(241, 246, 234))
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(item).size(22.0).strong().color(INK));
                        });
                    ui.horizontal_wrapped(|ui| {
                        for (group, label) in self.survey.groups.iter().enumerate() {
                            if pill_button(ui, label, COLORS[group]).clicked() {
                                if group == correct {
                                    self.counts[group] += 1;
                                    self.sorted += 1;
                                    self.mood = PicoMood::Happy;
                                    self.feedback = if self.sorted == self.survey.cards.len() {
                                        "ぜんぶ しわけたよ！ できた グラフを よんでみよう。"
                                            .to_owned()
                                    } else {
                                        format!(
                                            "『{}』が ひとつ ふえたよ。",
                                            self.survey.groups[group]
                                        )
                                    };
                                } else {
                                    self.try_again(
                                        "カードを よくみて、どの なかまに はいるか かんがえよう。",
                                    );
                                }
                            }
                        }
                    });
                } else if self.cleared {
                    return pill_button(ui, "もういちど あそぶ", COLORS[0]).clicked();
                } else {
                    let (question, choices, correct, explanation) = self.question(level, step);
                    ui.label(RichText::new(question).size(18.0).strong());
                    ui.horizontal_wrapped(|ui| {
                        for (index, choice) in choices.iter().enumerate() {
                            if pill_button(ui, choice, COLORS[index]).clicked() {
                                if index == correct {
                                    self.mood = PicoMood::Happy;
                                    self.cleared = true;
                                    self.feedback = explanation.clone();
                                } else {
                                    self.try_again(
                                        "グラフの 上で、なかまごとの かずを みくらべよう。",
                                    );
                                }
                            }
                        }
                    });
                }
                false
            })
            .inner
    }

    fn try_again(&mut self, hint: &str) {
        self.mood = PicoMood::Surprised;
        self.feedback = hint.to_owned();
    }

    fn question(&self, level: u8, step: u8) -> (&'static str, [String; 3], usize, String) {
        let groups = self.survey.groups;
        let [least, _, most] = {
            let mut ranks = [0, 1, 2];
            ranks.sort_by_key(|&index| self.counts[index]);
            ranks
        };
        match (level, step) {
            (1, _) => (
                "いちばん おおい なかまは どれ？",
                groups.map(str::to_owned),
                most,
                format!(
                    "せいかい！ 『{}』は ぼうが いちばん たかいね。",
                    groups[most]
                ),
            ),
            (_, 1..=6) => (
                "いちばん すくない なかまは どれ？",
                groups.map(str::to_owned),
                least,
                format!(
                    "せいかい！ 『{}』は ●の 数が いちばん すくないね。",
                    groups[least]
                ),
            ),
            _ => {
                let high = self.counts[most];
                let low = self.counts[least];
                let difference = high - low;
                let mut choices = [difference, difference + 1, difference - 1];
                choices.rotate_right(usize::from(step % 3));
                (
                    "いちばん おおい なかまと すくない なかまは、いくつ ちがう？",
                    choices.map(|count| format!("{count} つ")),
                    usize::from(step % 3),
                    format!(
                        "せいかい！ {high} から {low} を ひくと、ちがいは {difference} つだよ。"
                    ),
                )
            }
        }
    }

    fn chart(&self, ui: &mut Ui, pictogram: bool) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(if pictogram {
                    "絵グラフ（● 1つで きろく 1まい）"
                } else {
                    "しまの きろく・ぼうグラフ"
                })
                .size(19.0)
                .strong(),
            );
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), 210.0),
                egui::Sense::hover(),
            );
            let plot = egui::Rect::from_min_max(
                rect.min + egui::vec2(25.0, 15.0),
                rect.max - egui::vec2(7.0, 41.0),
            );
            let max = self.survey.cards.len();
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 10.0, Color32::from_rgb(243, 246, 239));
            for tick in 0..=max {
                let y = plot.bottom() - plot.height() * tick as f32 / max as f32;
                painter.hline(
                    plot.x_range(),
                    y,
                    egui::Stroke::new(1.0, Color32::from_rgb(213, 222, 211)),
                );
                painter.text(
                    egui::pos2(plot.left() - 7.0, y),
                    egui::Align2::RIGHT_CENTER,
                    tick,
                    egui::FontId::proportional(12.0),
                    MUTED,
                );
            }
            let spacing = plot.width() / 3.0;
            for (i, &color) in COLORS.iter().enumerate() {
                let center = plot.left() + spacing * (i as f32 + 0.5);
                let height = plot.height() * self.bars[i] / max as f32;
                let size = egui::vec2((spacing * 0.53).min(76.0), height);
                let bar = egui::Rect::from_center_size(
                    egui::pos2(center, plot.bottom() - height / 2.0),
                    size,
                );
                if pictogram {
                    let step = plot.height() / max as f32;
                    for mark in 0..self.counts[i] {
                        let y = plot.bottom() - step * (mark as f32 + 0.5);
                        painter.circle_filled(egui::pos2(center, y), (step * 0.34).min(8.0), color);
                    }
                } else {
                    painter.rect_filled(bar, 5.0, color);
                }
                let label = format!("{}\n{}", self.survey.groups[i], self.counts[i]);
                painter.text(
                    egui::pos2(center, plot.bottom() + 5.0),
                    egui::Align2::CENTER_TOP,
                    label,
                    egui::FontId::proportional(13.0),
                    INK,
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_survey_has_unique_extremes_and_valid_quiz_choices() {
        for level in 1..=2 {
            for step in 1..=12 {
                let mut game = SortGame::for_stage(level, step);
                for &(_, group) in game.survey.cards {
                    game.counts[group] += 1;
                }
                let mut sorted = game.counts;
                sorted.sort();
                assert!(sorted[0] > 0 && sorted[0] < sorted[1] && sorted[1] < sorted[2]);
                let (_, choices, correct, _) = game.question(level, step);
                assert!(correct < choices.len());
                assert!(
                    choices
                        .iter()
                        .filter(|choice| **choice == choices[correct])
                        .count()
                        == 1
                );
            }
        }
    }
}
