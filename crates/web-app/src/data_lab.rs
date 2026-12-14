use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{INK, MUTED, PicoMood, card_frame, draw_pico_guide, pill_button};
use eframe::egui::{self, Color32, Ui};

const LAB: Color32 = Color32::from_rgb(103, 70, 157);

struct Sample {
    title: &'static str,
    unit: &'static str,
    values: [u8; 7],
}

const SAMPLES: [Sample; 12] = [
    Sample {
        title: "7人が 1分で はこんだ ボール",
        unit: "こ",
        values: [8, 3, 9, 11, 8, 14, 18],
    },
    Sample {
        title: "7日間に 来た 配達の 車",
        unit: "台",
        values: [4, 7, 12, 7, 13, 7, 16],
    },
    Sample {
        title: "7人が 借りた 本の 数",
        unit: "さつ",
        values: [2, 5, 2, 8, 12, 2, 7],
    },
    Sample {
        title: "7つの 畑で とれた トマト",
        unit: "こ",
        values: [12, 14, 9, 12, 6, 12, 17],
    },
    Sample {
        title: "7つの 水そうに いる メダカ",
        unit: "ひき",
        values: [4, 12, 6, 3, 9, 16, 5],
    },
    Sample {
        title: "7回 風車が 1分で 回った 数",
        unit: "回",
        values: [11, 6, 0, 18, 12, 8, 13],
    },
    Sample {
        title: "7人が 工房で つくった コマ",
        unit: "こ",
        values: [7, 4, 3, 5, 8, 6, 9],
    },
    Sample {
        title: "7つの 花だんで さいた 花",
        unit: "りん",
        values: [8, 6, 7, 5, 12, 4, 7],
    },
    Sample {
        title: "7せきの 船の 長さ",
        unit: "m",
        values: [7, 8, 3, 6, 15, 5, 5],
    },
    Sample {
        title: "7回の かけっこに かかった 時間",
        unit: "秒",
        values: [4, 7, 8, 7, 6, 10, 7],
    },
    Sample {
        title: "7つの 木で 見つけた どんぐり",
        unit: "こ",
        values: [5, 12, 16, 12, 8, 11, 13],
    },
    Sample {
        title: "7回の 観察で 見えた 野鳥",
        unit: "わ",
        values: [10, 5, 7, 12, 11, 9, 9],
    },
];

struct Comparison {
    title: &'static str,
    strata: [&'static str; 2],
    // 順に A と B。各組に (該当した数, 調べた数) を入れる。
    samples: [[(u8, u8); 2]; 2],
}

const COMPARISONS: [Comparison; 12] = [
    Comparison {
        title: "まいた たねの うち 芽が 出た 数",
        strata: ["日なた", "日かげ"],
        samples: [[(8, 10), (2, 10)], [(3, 5), (6, 10)]],
    },
    Comparison {
        title: "いれもの A・Bの 水が のこった 回数",
        strata: ["朝", "昼"],
        samples: [[(3, 6), (9, 10)], [(4, 10), (4, 5)]],
    },
    Comparison {
        title: "案内 A・Bを 見て 入口を 見つけた 人",
        strata: ["広場", "駅"],
        samples: [[(8, 10), (5, 10)], [(3, 5), (4, 5)]],
    },
    Comparison {
        title: "こま A・Bが 10秒より 長く 回った 回数",
        strata: ["木の床", "石の床"],
        samples: [[(6, 10), (9, 10)], [(8, 10), (2, 5)]],
    },
    Comparison {
        title: "育て方 A・Bで 開いた 花の 数",
        strata: ["温室", "庭"],
        samples: [[(8, 10), (9, 30)], [(21, 30), (2, 10)]],
    },
    Comparison {
        title: "掲示 A・Bから 案内を 読んだ 人",
        strata: ["午前", "午後"],
        samples: [[(3, 15), (8, 10)], [(1, 10), (10, 15)]],
    },
    Comparison {
        title: "紙 A・Bで おった ふねが 浮いた 回数",
        strata: ["水そう", "プール"],
        samples: [[(18, 20), (4, 10)], [(4, 5), (3, 10)]],
    },
    Comparison {
        title: "伝え方 A・Bで 予定を おぼえた 人",
        strata: ["1班", "2班"],
        samples: [[(8, 10), (3, 10)], [(6, 10), (2, 5)]],
    },
    Comparison {
        title: "行き方 A・Bで 10分までに 着いた 人",
        strata: ["雨の 日", "はれの 日"],
        samples: [[(6, 20), (9, 10)], [(4, 10), (16, 20)]],
    },
    Comparison {
        title: "立て方 A・Bの タワーが のこった 回数",
        strata: ["弱い風", "強い風"],
        samples: [[(7, 10), (4, 20)], [(12, 20), (1, 10)]],
    },
    Comparison {
        title: "おさそい A・Bから 参加した 人",
        strata: ["低学年", "高学年"],
        samples: [[(6, 10), (6, 15)], [(9, 15), (3, 10)]],
    },
    Comparison {
        title: "くらべ方 A・Bで 表を 正しく 読んだ 人",
        strata: ["初めて", "練習ずみ"],
        samples: [[(3, 10), (18, 20)], [(8, 20), (8, 10)]],
    },
];

pub struct DataLab {
    level: u8,
    step: u8,
    phase: usize,
    feedback: String,
    wrong: bool,
}

impl DataLab {
    pub fn new(level: u8, step: u8) -> Self {
        Self {
            level,
            step,
            phase: 0,
            wrong: false,
            feedback: if level == 3 {
                "ばらばらな 数を まとめて、記録の とくちょうを みつけよう。"
            } else {
                "2つの グループを 同じ 条件で くらべよう。全体の 数も 大事だよ。"
            }
            .to_owned(),
        }
    }

    fn target(&self) -> usize {
        if self.level == 3 { 2 } else { 3 }
    }

    pub fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let cleared = self.phase == self.target();
        let cue = if cleared {
            VoiceCue::Clear
        } else if self.wrong {
            VoiceCue::Guide("data.retry")
        } else {
            VoiceCue::Guide(match (self.level, self.phase, self.step) {
                (3, 0, _) => "data.histogram",
                (3, _, 1..=4) => "data.mode",
                (3, _, 5..=8) => "data.median",
                (3, _, _) => "data.mean",
                (_, 0, _) => "data.table",
                (_, 1, _) => "data.ratio",
                _ => "data.reason",
            })
        };
        draw_pico_guide(
            ui,
            if cleared {
                PicoMood::Happy
            } else if self.wrong {
                PicoMood::Surprised
            } else {
                PicoMood::Normal
            },
            &self.feedback,
            voice,
            cue,
        );
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(format!("調査メモ  {} / {}", self.phase, self.target()));
            if self.level == 3 {
                self.sample(ui);
            } else {
                self.comparison(ui);
            }
            if cleared && ui.button("もういちど 調べる").clicked() {
                *self = Self::new(self.level, self.step);
            }
        });
        self.phase == self.target()
    }

    fn quiz(&mut self, ui: &mut Ui, prompt: &str, mut choices: [String; 3], note: String) {
        ui.strong(prompt);
        let correct = (usize::from(self.step) + self.phase) % choices.len();
        choices.rotate_right(correct);
        ui.horizontal_wrapped(|ui| {
            for (index, choice) in choices.iter().enumerate() {
                if pill_button(ui, choice, LAB).clicked() {
                    self.wrong = index != correct;
                    if self.wrong {
                        self.feedback =
                            "数と 単位を もういちど たしかめよう。途中の 数を メモしても いいよ。"
                                .to_owned();
                    } else {
                        self.phase += 1;
                        self.feedback = note.clone();
                    }
                }
            }
        });
    }

    fn sample(&mut self, ui: &mut Ui) {
        let sample = &SAMPLES[usize::from(self.step - 1)];
        ui.heading(sample.title);
        ui.horizontal_wrapped(|ui| {
            for (index, value) in sample.values.iter().enumerate() {
                ui.label(format!("{}番目：{value} {}", index + 1, sample.unit));
            }
        });
        let mut frequency = [0u8; 4];
        for value in sample.values {
            frequency[usize::from(value / 5)] += 1;
        }
        let bin = usize::from((self.step - 1) % 4);
        if self.phase > 0 {
            histogram(ui, frequency, sample.unit);
        }
        if self.phase == 0 {
            let answer = frequency[bin];
            self.quiz(
                ui,
                &format!(
                    "{}〜{} {} の きろくは 何件？",
                    bin * 5,
                    bin * 5 + 4,
                    sample.unit
                ),
                number_choices(answer, "件"),
                "同じ はんいに 入る きろくを 数えたね。まとめると、数が どこに 集まるか 見えるよ。"
                    .to_owned(),
            );
        } else if self.phase == 1 {
            let mut sorted = sample.values;
            sorted.sort();
            let (question, answer, note) = match self.step {
                1..=4 => {
                    let mode = *sorted
                        .iter()
                        .max_by_key(|&value| sorted.iter().filter(|v| *v == value).count())
                        .unwrap();
                    (
                        "同じ 数が いちばん 多く 出た 値（さいひんち）は？",
                        mode,
                        format!("{mode} が いちばん 多く くりかえし 出ているね。"),
                    )
                }
                5..=8 => {
                    let median = sorted[3];
                    (
                        "小さい 順に ならべた とき、真ん中の 値（ちゅうおうち）は？",
                        median,
                        format!("7件の 真ん中は 小さい方から 4つめ。{median} だね。"),
                    )
                }
                _ => {
                    let sum: u8 = sample.values.iter().sum();
                    (
                        "合計を 7 で わった 値（へいきんち）は？",
                        sum / 7,
                        format!("ぜんぶで {sum}。7件で わると {} だね。", sum / 7),
                    )
                }
            };
            self.quiz(ui, question, number_choices(answer, sample.unit), note);
        }
    }

    fn comparison(&mut self, ui: &mut Ui) {
        let data = &COMPARISONS[usize::from(self.step - 1)];
        ui.heading(data.title);
        ui.label("見つかった 数 / 調べた 全体の 数");
        egui::Grid::new("data_cross_table")
            .striped(true)
            .show(ui, |ui| {
                ui.strong("組");
                for name in data.strata {
                    ui.strong(name);
                }
                ui.end_row();
                for (group, samples) in ["A", "B"].into_iter().zip(data.samples) {
                    ui.strong(group);
                    for (hits, total) in samples {
                        ui.label(format!("{hits} / {total}"));
                    }
                    ui.end_row();
                }
            });
        let target = usize::from((self.step - 1) % 2);
        let [a, b] = data.samples.map(|group| group[target]);
        let label = data.strata[target];
        match self.phase {
            0 => {
                let group = usize::from(self.step % 2);
                let sum = data.samples[group][0].0 + data.samples[group][1].0;
                let name = ["A", "B"][group];
                self.quiz(
                    ui,
                    &format!("{name}で 見つかった 数は 2つの 条件で 合わせて 何件？"),
                    number_choices(sum, "件"),
                    format!("{name}の 2つの 欄の、左側の 数を 足すと {sum}件になるよ。"),
                );
            }
            1 => {
                let relation =
                    (u16::from(a.0) * u16::from(b.1)).cmp(&(u16::from(b.0) * u16::from(a.1)));
                let options = match relation {
                    std::cmp::Ordering::Greater => ["A", "B", "同じ"],
                    std::cmp::Ordering::Less => ["B", "A", "同じ"],
                    std::cmp::Ordering::Equal => ["同じ", "A", "B"],
                };
                self.quiz(
                    ui,
                    &format!("『{label}』だけを 見ると、見つかった 割合が 大きいのは？"),
                    options.map(str::to_owned),
                    format!(
                        "同じ 条件の {}/{} と {}/{} を くらべたね。全体が 違うので 割合で 見よう。",
                        a.0, a.1, b.0, b.1
                    ),
                );
            }
            2 => {
                let choices = if self.step <= 6 {
                    [
                        "同じ 条件ごとに 割合を くらべる",
                        "成功の 数だけを 比べる",
                        "調べた 数を かくす",
                    ]
                } else {
                    [
                        "条件と 調べた 件数も いっしょに 示す",
                        "よい 方の 記録だけを 示す",
                        "割合だけで 原因が わかった と書く",
                    ]
                };
                self.quiz(
                    ui,
                    "この 調査を 安心して 読めるように するには？",
                    choices.map(str::to_owned),
                    "全体の 件数と 条件を そろえて みると、公平に くらべやすいね。".to_owned(),
                );
            }
            _ => {}
        }
    }
}

fn number_choices(value: u8, suffix: &str) -> [String; 3] {
    [value, value + 1, if value > 0 { value - 1 } else { 2 }]
        .map(|choice| format!("{choice} {suffix}"))
}

fn histogram(ui: &mut Ui, bins: [u8; 4], unit: &str) {
    ui.colored_label(
        MUTED,
        format!("ヒストグラム　たて：きろくの 件数　よこ：はんい（{unit}）"),
    );
    let (area, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().min(470.0), 143.0),
        egui::Sense::hover(),
    );
    let plot = egui::Rect::from_min_max(
        area.min + egui::vec2(25.0, 10.0),
        area.max - egui::vec2(6.0, 22.0),
    );
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 8.0, Color32::from_rgb(243, 238, 249));
    let width = plot.width() / 4.0;
    for (bin, count) in bins.into_iter().enumerate() {
        let x = plot.left() + width * bin as f32;
        let height = plot.height() * f32::from(count) / 7.0;
        let bar = egui::Rect::from_min_size(
            egui::pos2(x, plot.bottom() - height),
            egui::vec2(width, height),
        );
        painter.rect_filled(bar, 0.0, LAB);
        painter.text(
            bar.center_top() - egui::vec2(0.0, 2.0),
            egui::Align2::CENTER_BOTTOM,
            count,
            egui::FontId::proportional(13.0),
            INK,
        );
        painter.text(
            egui::pos2(x + width / 2.0, plot.bottom() + 2.0),
            egui::Align2::CENTER_TOP,
            format!("{}–{}", bin * 5, bin * 5 + 4),
            egui::FontId::proportional(12.0),
            MUTED,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_examples_are_exact_and_samples_fit_histograms() {
        assert!(SAMPLES.iter().flat_map(|s| s.values).all(|v| v < 20));
        for sample in &SAMPLES[8..] {
            assert_eq!(sample.values.iter().sum::<u8>() % 7, 0, "{}", sample.title);
        }
    }
}
