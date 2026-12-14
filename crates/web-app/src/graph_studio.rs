use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{INK, MUTED, PicoMood, card_frame, draw_pico_guide, pill_button, spoken_choice};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Ui};

const BLUE: Color32 = Color32::from_rgb(37, 108, 153);
const GOLD: Color32 = Color32::from_rgb(180, 109, 40);
const GREEN: Color32 = Color32::from_rgb(52, 125, 94);
const COLORS: [Color32; 3] = [BLUE, GOLD, GREEN];
const DAYS: [&str; 5] = ["月", "火", "水", "木", "金"];
const PORT_HOURS: [&str; 5] = ["8じ", "10じ", "12じ", "14じ", "16じ"];

#[derive(Clone, Copy)]
struct Trend {
    title: &'static str,
    unit: &'static str,
    values: [u8; 5],
}

const TRENDS: [Trend; 12] = [
    Trend {
        title: "図書室で かりられた 本",
        unit: "さつ",
        values: [2, 5, 4, 8, 7],
    },
    Trend {
        title: "みなとに はいった ふねの かず",
        unit: "せき",
        values: [3, 7, 6, 8, 5],
    },
    Trend {
        title: "朝に 見つけた 小鳥",
        unit: "わ",
        values: [7, 5, 7, 6, 9],
    },
    Trend {
        title: "食堂で 売れた おにぎり",
        unit: "こ",
        values: [1, 4, 8, 6, 9],
    },
    Trend {
        title: "花だんで さいた 花",
        unit: "りん",
        values: [1, 2, 3, 7, 9],
    },
    Trend {
        title: "観測小屋に とどいた 雨の量",
        unit: "mm",
        values: [6, 2, 0, 3, 9],
    },
    Trend {
        title: "工房で 直した おもちゃ",
        unit: "こ",
        values: [4, 5, 2, 7, 6],
    },
    Trend {
        title: "朝の 水そうの 温度",
        unit: "℃",
        values: [5, 6, 8, 7, 4],
    },
    Trend {
        title: "池で 見かけた カエル",
        unit: "ひき",
        values: [0, 2, 5, 2, 8],
    },
    Trend {
        title: "工作コーナーに 来た 人",
        unit: "人",
        values: [9, 7, 8, 2, 5],
    },
    Trend {
        title: "夕方に 光った ホタル",
        unit: "ひき",
        values: [2, 2, 7, 3, 6],
    },
    Trend {
        title: "しまの 風車が 1分で 回った回数",
        unit: "回",
        values: [6, 2, 3, 8, 1],
    },
];

#[derive(Clone, Copy)]
enum Report {
    Pie {
        title: &'static str,
        labels: [&'static str; 3],
        counts: [u8; 3],
        unit: &'static str,
    },
    Strips {
        title: &'static str,
        groups: [&'static str; 2],
        choice: &'static str,
        counts: [(u8, u8); 2],
    },
    Scatter {
        title: &'static str,
        x: &'static str,
        y: &'static str,
        pairs: [(u8, u8); 5],
    },
}

const REPORTS: [Report; 12] = [
    Report::Pie {
        title: "1人1票！ おまつりで したいこと",
        labels: ["工作", "音楽", "ゲーム"],
        counts: [10, 6, 4],
        unit: "票",
    },
    Report::Pie {
        title: "1つの 箱に 入った ビーズ",
        labels: ["あか", "あお", "しろ"],
        counts: [4, 14, 8],
        unit: "こ",
    },
    Report::Pie {
        title: "1日に 借りられた 本の うちわけ",
        labels: ["ずかん", "物語", "まんが"],
        counts: [5, 3, 4],
        unit: "さつ",
    },
    Report::Pie {
        title: "1つの 石だたみに 使った タイル",
        labels: ["まる", "さんかく", "しかく"],
        counts: [8, 12, 4],
        unit: "まい",
    },
    Report::Strips {
        title: "港ごとに、帆を つけた 船の 割合",
        groups: ["北の港", "南の港"],
        choice: "帆のある船",
        counts: [(8, 20), (6, 10)],
    },
    Report::Strips {
        title: "芽が 出た たねの 割合",
        groups: ["日なた", "日かげ"],
        choice: "芽が出た",
        counts: [(9, 15), (14, 35)],
    },
    Report::Strips {
        title: "アンケートで 工作を 選んだ 人の 割合",
        groups: ["午前", "午後"],
        choice: "工作をえらんだ",
        counts: [(12, 30), (8, 16)],
    },
    Report::Strips {
        title: "目標まで 読んだ 人の 割合",
        groups: ["1班", "2班"],
        choice: "目標まで読んだ",
        counts: [(4, 5), (7, 10)],
    },
    Report::Scatter {
        title: "練習と シュートの 記録（1点＝1人）",
        x: "練習した 時間（分）",
        y: "入った シュート（回）",
        pairs: [(2, 1), (4, 4), (6, 3), (8, 6), (10, 8)],
    },
    Report::Scatter {
        title: "光の強さと ランプの 記録（1点＝1回）",
        x: "ランプからの 距離（10cm）",
        y: "光の強さ（目もり）",
        pairs: [(2, 9), (4, 8), (6, 4), (8, 5), (10, 2)],
    },
    Report::Scatter {
        title: "貝がらの 大きさ（1点＝1まい）",
        x: "貝の はば（cm）",
        y: "貝の 長さ（cm）",
        pairs: [(2, 3), (3, 5), (5, 4), (6, 7), (8, 9)],
    },
    Report::Scatter {
        title: "じゃんけん大会の きろく（1点＝1人）",
        x: "会場まで 歩いた 時間（分）",
        y: "じゃんけんで 勝った 回数",
        pairs: [(2, 5), (4, 2), (6, 8), (8, 2), (10, 5)],
    },
];

#[derive(Clone, Copy)]
enum Case {
    Line(Trend),
    Report(Report),
}

pub struct GraphStudio {
    case: Case,
    stage: u8,
    placed: usize,
    phase: usize,
    feedback: &'static str,
    wrong: bool,
}

impl GraphStudio {
    pub fn new(level: u8, stage: u8) -> Self {
        let index = usize::from(stage - 1);
        let (case, feedback) = if level == 3 {
            (
                Case::Line(TRENDS[index]),
                "じゅんばんに きろくを 点にして、かずの かわりかたを みよう。",
            )
        } else {
            (
                Case::Report(REPORTS[index]),
                "何を つたえたいかを 読んで、きろくに 合う グラフを 選ぼう。",
            )
        };
        Self {
            case,
            stage,
            placed: 0,
            phase: 0,
            feedback,
            wrong: false,
        }
    }

    fn phases(&self) -> usize {
        match self.case {
            Case::Line(_) if self.stage <= 4 => 1,
            Case::Line(_) => 2,
            Case::Report(Report::Pie { .. }) => 2,
            Case::Report(_) => 3,
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let cleared = self.phase == self.phases();
        let mood = if cleared {
            PicoMood::Happy
        } else if self.wrong {
            PicoMood::Surprised
        } else {
            PicoMood::Normal
        };
        let cue = if cleared {
            VoiceCue::Clear
        } else if self.wrong {
            VoiceCue::Guide("graph.retry")
        } else {
            match (self.case, self.phase) {
                (Case::Line(_), _) if self.placed < DAYS.len() => {
                    VoiceCue::Indexed("graph.line", self.stage)
                }
                (Case::Line(_), 0) if self.stage == 2 => VoiceCue::Guide("graph.port.peak"),
                (Case::Line(_), 0) => VoiceCue::Guide("graph.line.peak"),
                (Case::Line(_), _) => VoiceCue::Guide("graph.line.rise"),
                (Case::Report(Report::Pie { .. }), 0) => VoiceCue::Guide("graph.select.pie"),
                (Case::Report(Report::Pie { .. }), _) => VoiceCue::Guide("graph.read.pie"),
                (Case::Report(Report::Strips { .. }), 0) => VoiceCue::Guide("graph.select.strips"),
                (Case::Report(Report::Strips { .. }), 1) => VoiceCue::Guide("graph.read.strips"),
                (Case::Report(Report::Strips { .. }), _) => VoiceCue::Guide("graph.reason.strips"),
                (Case::Report(Report::Scatter { .. }), 0) => {
                    VoiceCue::Guide("graph.select.scatter")
                }
                (Case::Report(Report::Scatter { .. }), 1) => VoiceCue::Guide("graph.read.scatter"),
                (Case::Report(Report::Scatter { .. }), _) => {
                    VoiceCue::Guide("graph.reason.scatter")
                }
            }
        };
        draw_pico_guide(ui, mood, self.feedback, voice, cue);
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            match self.case {
                Case::Line(trend) => self.line(ui, trend),
                Case::Report(report) => self.report(ui, voice, report),
            }
            if cleared && ui.button("もういちど あそぶ").clicked() {
                *self = Self::new(
                    if matches!(self.case, Case::Line(_)) {
                        3
                    } else {
                        4
                    },
                    self.stage,
                );
            }
        });
        self.phase == self.phases()
    }

    fn answer(&mut self, ui: &mut Ui, prompt: &str, mut choices: [String; 3], note: &'static str) {
        ui.strong(prompt);
        let correct = (usize::from(self.stage) + self.phase) % choices.len();
        choices.rotate_right(correct);
        ui.horizontal_wrapped(|ui| {
            for (index, choice) in choices.into_iter().enumerate() {
                if pill_button(ui, &choice, BLUE).clicked() {
                    self.choose(index == correct, note);
                }
            }
        });
    }

    fn choose(&mut self, correct: bool, note: &'static str) {
        self.wrong = !correct;
        if correct {
            self.phase += 1;
            self.feedback = note;
        } else {
            self.feedback = "もういちど、きろくや グラフと くらべてみよう。";
        }
    }

    fn line(&mut self, ui: &mut Ui, trend: Trend) {
        ui.heading(trend.title);
        let is_port = self.stage == 2;
        let labels = if is_port { PORT_HOURS } else { DAYS };
        let full_labels = labels.map(|label| {
            if is_port {
                label.to_owned()
            } else {
                format!("{label}ようび")
            }
        });
        ui.label(if is_port {
            "2じかんごとに はいった ふねを かぞえたよ。"
        } else {
            "毎日 同じ じかんに しらべた きろく"
        });
        ui.horizontal_wrapped(|ui| {
            for (day, value) in labels.iter().zip(trend.values) {
                ui.label(format!("{day}：{value} {}", trend.unit));
            }
        });
        let plot = graph_area(
            ui,
            if is_port { "じかん" } else { "曜日" },
            trend.unit,
            4,
            10,
        );
        let point = |day, count| point_at(plot.bounds, day as f32 / 4.0, f32::from(count) / 10.0);
        for (day, name) in labels.iter().enumerate() {
            plot.painter.text(
                point(day, 0) + egui::vec2(0.0, 4.0),
                egui::Align2::CENTER_TOP,
                name,
                egui::FontId::proportional(13.0),
                INK,
            );
        }
        for index in 0..self.placed {
            let p = point(index, trend.values[index]);
            if index > 0 {
                plot.painter.line_segment(
                    [point(index - 1, trend.values[index - 1]), p],
                    Stroke::new(3.0, BLUE),
                );
            }
            plot.painter.circle_filled(p, 5.0, BLUE);
        }
        if self.placed < DAYS.len() {
            let day = self.placed;
            let x = point(day, 0).x;
            plot.painter
                .vline(x, plot.bounds.y_range(), Stroke::new(2.0, GOLD));
            ui.strong(format!(
                "{}の 点を おこう。いくつ？（点 {} / 5）",
                full_labels[day], day
            ));
            ui.horizontal_wrapped(|ui| {
                for value in 0..=9 {
                    if ui
                        .add(egui::Button::new(value.to_string()).min_size(egui::vec2(44.0, 44.0)))
                        .clicked()
                    {
                        if value == trend.values[day] {
                            self.placed += 1;
                            self.wrong = false;
                            self.feedback =
                                "点を おけたよ。じゅんばんに つなぐと、かわりかたが みえるね。";
                        } else {
                            self.wrong = true;
                            self.feedback = "いまの きろくを、グラフの うえで たしかめよう。";
                        }
                    }
                }
            });
        } else if self.phase == 0 {
            let peak = (0..DAYS.len()).max_by_key(|&i| trend.values[i]).unwrap();
            self.answer(
                ui,
                if is_port {
                    "ふねが いちばん おおく きたのは なんじ？"
                } else {
                    "きろくが いちばん おおきいのは なんようび？"
                },
                [peak, (peak + 1) % 5, (peak + 3) % 5].map(|index| full_labels[index].clone()),
                "いちばん うえの 点で、かずが いちばん おおいと わかるよ。",
            );
        } else if self.phase == 1 && self.phases() > 1 {
            let rises: [i16; 4] = std::array::from_fn(|i| {
                i16::from(trend.values[i + 1]) - i16::from(trend.values[i])
            });
            let best = (0..4).max_by_key(|&i| rises[i]).unwrap();
            let label = |i: usize| format!("{} → {}", DAYS[i], DAYS[i + 1]);
            self.answer(
                ui,
                "いちばん 大きく ふえたのは、どの 曜日と 曜日の あいだ？",
                [label(best), label((best + 1) % 4), label((best + 2) % 4)],
                "となり合う 点の 高さの 差を くらべると、どこで 大きく ふえたか わかるよ。",
            );
        }
    }

    fn report(&mut self, ui: &mut Ui, voice: &mut VoicePlayer, report: Report) {
        let title = match report {
            Report::Pie { title, .. }
            | Report::Strips { title, .. }
            | Report::Scatter { title, .. } => title,
        };
        ui.heading(title);
        if self.phase == 0 {
            ui.horizontal_wrapped(|ui| match report {
                Report::Pie {
                    labels,
                    counts,
                    unit,
                    ..
                } => {
                    for (label, count) in labels.into_iter().zip(counts) {
                        ui.label(format!("{label} {count}{unit}"));
                    }
                }
                Report::Strips { groups, counts, .. } => {
                    for (group, (count, total)) in groups.into_iter().zip(counts) {
                        ui.label(format!("{group} {total}の うち {count}"));
                    }
                }
                Report::Scatter { x, y, pairs, .. } => {
                    ui.label(format!("{x}、{y}"));
                    for (first, second) in pairs {
                        ui.label(format!("({first}, {second})"));
                    }
                }
            });
            let (task, choices) = match report {
                Report::Pie { .. } => (
                    "1つの 全体に しめる それぞれの 割合を 見せたい。",
                    [
                        ("えんグラフ", "graph.name.pie"),
                        ("ぼうグラフ", "graph.name.bar"),
                        ("おれせんグラフ", "graph.name.line"),
                    ],
                ),
                Report::Strips { .. } => (
                    "全体の 大きさが ちがう 2組を、同じ 長さで 割合だけ くらべたい。",
                    [
                        ("おびグラフ", "graph.name.strip"),
                        ("ぼうグラフ", "graph.name.bar"),
                        ("さんぷず", "graph.name.scatter"),
                    ],
                ),
                Report::Scatter { .. } => (
                    "同じ 対象から とった 2つの 数字に、関係が あるか 見たい。",
                    [
                        ("さんぷず", "graph.name.scatter"),
                        ("えんグラフ", "graph.name.pie"),
                        ("おれせんグラフ", "graph.name.line"),
                    ],
                ),
            };
            ui.label(task);
            ui.strong("どの グラフで つたえる？");
            let correct = usize::from(self.stage) % choices.len();
            let mut choices = choices;
            choices.rotate_right(correct);
            for (index, (label, cue)) in choices.into_iter().enumerate() {
                if spoken_choice(ui, voice, VoiceCue::Guide(cue), label, BLUE) {
                    self.choose(
                        index == correct,
                        "グラフが できたよ。みえた ことを つたえよう。",
                    );
                }
            }
            return;
        }
        ui.strong(match report {
            Report::Pie { .. } => "えんグラフ（円グラフ）",
            Report::Strips { .. } => "おびグラフ（帯グラフ）",
            Report::Scatter { .. } => "さんぷず（散布図）",
        });
        match report {
            Report::Pie {
                labels,
                counts,
                unit,
                ..
            } => {
                pie(ui, labels, counts, unit);
                if self.phase == 1 {
                    let most = (0..3).max_by_key(|&i| counts[i]).unwrap();
                    let total: u8 = counts.iter().sum();
                    let choices = match (counts[most] * 2).cmp(&total) {
                        std::cmp::Ordering::Equal => {
                            ["ちょうど 半分", "半分より 少ない", "半分より 多い"]
                        }
                        std::cmp::Ordering::Greater => {
                            ["半分より 多い", "ちょうど 半分", "半分より 少ない"]
                        }
                        std::cmp::Ordering::Less => {
                            ["半分より 少ない", "半分より 多い", "ちょうど 半分"]
                        }
                    };
                    self.answer(ui, &format!("いちばん 広い『{}』は、全体の 半分と くらべて どう？", labels[most]), choices.map(str::to_owned),
                        "円ぜんたいが 100%。半円と くらべると、いちばん 広い 部分が 半分か どうか わかるね。");
                }
            }
            Report::Strips {
                groups,
                choice,
                counts,
                ..
            } => {
                strips(ui, groups, choice, counts);
                let [(a, total_a), (b, total_b)] = counts;
                let winner = usize::from(
                    u16::from(b) * u16::from(total_a) > u16::from(a) * u16::from(total_b),
                );
                if self.phase == 1 {
                    self.answer(ui, &format!("『{choice}』の 割合が 大きいのは どっち？"),
                        [groups[winner].to_owned(), groups[1 - winner].to_owned(), "同じ 割合".to_owned()],
                        "おなじ 長さの 帯で くらべると、全体の 数が ちがっても 割合を くらべられるよ。");
                } else if self.phase == 2 {
                    self.answer(
                        ui,
                        "全体の 数が ちがうときに、割合を くらべるには？",
                        [
                            "それぞれの 全体の 数で わる",
                            "えらんだ 数だけを くらべる",
                            "2組の 全体を 足す",
                        ]
                        .map(str::to_owned),
                        "その 数を それぞれの 全体の 数で わると、全体の どれだけか が わかるね。",
                    );
                }
            }
            Report::Scatter { x, y, pairs, .. } => {
                scatter(ui, x, y, pairs);
                if self.phase == 1 {
                    let relation = relation(pairs);
                    let options = [
                        "右に いくほど 上がる けいこう",
                        "右に いくほど 下がる けいこう",
                        "はっきりした けいこうは ない",
                    ];
                    self.answer(
                        ui,
                        "点の あつまりを 見ると、どんな けいこうが ある？",
                        [
                            options[relation],
                            options[(relation + 1) % 3],
                            options[(relation + 2) % 3],
                        ]
                        .map(str::to_owned),
                        "点を 一本の 線で つながず、全体の 広がりを みると 関係が わかるよ。",
                    );
                } else if self.phase == 2 {
                    self.answer(ui, "この グラフだけで、一方が もう一方の 原因だと いえる？",
                        ["いえない。ほかの 条件も しらべる", "いつも いえる", "点が 5つ あれば いえる"].map(str::to_owned),
                        "一緒に 変わる けいこうが あっても、原因を 知るには ほかの 条件も しらべよう。");
                }
            }
        }
    }
}

struct Plot {
    bounds: Rect,
    painter: egui::Painter,
}

fn graph_area(ui: &mut Ui, x: &str, y: &str, horizontal_divisions: usize, y_max: u8) -> Plot {
    ui.colored_label(MUTED, format!("たて：{y}　 よこ：{x}"));
    let (area, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().min(610.0), 220.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 9.0, Color32::from_rgb(239, 244, 234));
    let bounds = Rect::from_min_max(
        area.min + egui::vec2(35.0, 16.0),
        area.max - egui::vec2(23.0, 28.0),
    );
    let grid = Stroke::new(1.0, Color32::from_rgb(203, 218, 204));
    for tick in 0..=usize::from(y_max) {
        let ordinate = point_at(bounds, 0.0, tick as f32 / f32::from(y_max)).y;
        painter.hline(bounds.x_range(), ordinate, grid);
        if tick % 2 == 0 || tick == usize::from(y_max) {
            painter.text(
                egui::pos2(bounds.left() - 6.0, ordinate),
                egui::Align2::RIGHT_CENTER,
                tick,
                egui::FontId::proportional(12.0),
                MUTED,
            );
        }
    }
    for tick in 0..=horizontal_divisions {
        let abscissa = point_at(bounds, tick as f32 / horizontal_divisions as f32, 0.0).x;
        painter.vline(abscissa, bounds.y_range(), grid);
    }
    Plot { bounds, painter }
}

fn point_at(plot: Rect, x: f32, y: f32) -> Pos2 {
    egui::pos2(
        plot.left() + plot.width() * x,
        plot.bottom() - plot.height() * y,
    )
}

pub(crate) fn pie(ui: &mut Ui, labels: [&str; 3], counts: [u8; 3], unit: &str) {
    let total: u8 = counts.iter().sum();
    if total == 0 {
        ui.label("とどけた にもつが 0こ なので、わりあいは まだ ないよ。");
        return;
    }
    let size = ui.available_width().min(214.0);
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = size * 0.45;
    let mut start = -std::f32::consts::FRAC_PI_2;
    for (index, count) in counts.into_iter().enumerate() {
        if count == 0 {
            continue;
        }
        let angle = std::f32::consts::TAU * f32::from(count) / f32::from(total);
        let vertex = |r: f32, t: f32| center + egui::vec2(t.cos(), t.sin()) * r;
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(center, COLORS[index]);
        for i in 0..=48 {
            mesh.colored_vertex(
                vertex(radius, start + angle * i as f32 / 48.0),
                COLORS[index],
            );
            if i > 0 {
                mesh.add_triangle(0, i, i + 1);
            }
        }
        painter.add(egui::Shape::mesh(mesh));
        painter.text(
            vertex(radius * 0.64, start + angle / 2.0),
            egui::Align2::CENTER_CENTER,
            count,
            egui::FontId::proportional(18.0),
            Color32::WHITE,
        );
        start += angle;
    }
    ui.horizontal_wrapped(|ui| {
        for (i, label) in labels.into_iter().enumerate() {
            ui.colored_label(COLORS[i], format!("● {label} {}{unit}", counts[i]));
        }
        ui.label(format!("ぜんぶで {total}{unit}"));
    });
}

pub(crate) fn cargo_bars(ui: &mut Ui, labels: [&str; 3], counts: [u8; 3]) {
    let max = f32::from(counts.into_iter().max().unwrap_or(0).max(1));
    for ((label, count), color) in labels.into_iter().zip(counts).zip(COLORS) {
        ui.label(format!("{label}　{count}こ"));
        let (bar, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().min(420.0), 17.0),
            egui::Sense::hover(),
        );
        ui.painter()
            .rect_filled(bar, 4.0, Color32::from_rgb(229, 238, 233));
        if count != 0 {
            ui.painter().rect_filled(
                Rect::from_min_size(
                    bar.min,
                    egui::vec2(bar.width() * f32::from(count) / max, bar.height()),
                ),
                4.0,
                color,
            );
        }
    }
}

pub(crate) fn cargo_line(ui: &mut Ui, labels: [&str; 3], values: [u8; 3]) {
    let max = values.into_iter().max().unwrap_or(0).max(2);
    let plot = graph_area(ui, "じかん", "にもつ（こ）", 4, max);
    let points: [Pos2; 3] = std::array::from_fn(|i| {
        point_at(
            plot.bounds,
            (i + 1) as f32 / 4.0,
            f32::from(values[i]) / f32::from(max),
        )
    });
    plot.painter
        .add(egui::Shape::line(points.to_vec(), Stroke::new(3.0, BLUE)));
    for ((point, label), value) in points.into_iter().zip(labels).zip(values) {
        plot.painter.circle_filled(point, 5.0, BLUE);
        let (offset, align) = if point.y < plot.bounds.top() + 12.0 {
            (9.0, egui::Align2::CENTER_TOP)
        } else {
            (-9.0, egui::Align2::CENTER_BOTTOM)
        };
        plot.painter.text(
            point + egui::vec2(0.0, offset),
            align,
            value,
            egui::FontId::proportional(15.0),
            INK,
        );
        plot.painter.text(
            egui::pos2(point.x, plot.bounds.bottom() + 4.0),
            egui::Align2::CENTER_TOP,
            label,
            egui::FontId::proportional(14.0),
            INK,
        );
    }
}

fn strips(ui: &mut Ui, groups: [&str; 2], choice: &str, counts: [(u8, u8); 2]) {
    ui.colored_label(BLUE, format!("■ {choice}　　□ そのほか"));
    for (group, (part, total)) in groups.into_iter().zip(counts) {
        ui.label(format!("{group}　全体 {total} のうち {part}"));
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().min(610.0), 31.0),
            egui::Sense::hover(),
        );
        let painter = ui.painter_at(rect);
        let part_width = rect.width() * f32::from(part) / f32::from(total);
        painter.rect_filled(rect, 4.0, Color32::from_rgb(222, 234, 223));
        painter.rect_filled(
            Rect::from_min_size(rect.min, egui::vec2(part_width, rect.height())),
            4.0,
            BLUE,
        );
        painter.vline(rect.center().x, rect.y_range(), Stroke::new(1.5, GOLD));
    }
    ui.colored_label(MUTED, "帯 1本が 100%。まんなかの 線は 50%。");
}

fn scatter(ui: &mut Ui, x: &str, y: &str, pairs: [(u8, u8); 5]) {
    let plot = graph_area(ui, x, y, 5, 10);
    for tick in 0..=5 {
        let position = point_at(plot.bounds, tick as f32 / 5.0, 0.0);
        plot.painter.text(
            position + egui::vec2(0.0, 4.0),
            egui::Align2::CENTER_TOP,
            tick * 2,
            egui::FontId::proportional(12.0),
            MUTED,
        );
    }
    for (x, y) in pairs {
        plot.painter.circle_filled(
            point_at(plot.bounds, f32::from(x) / 10.0, f32::from(y) / 10.0),
            6.0,
            BLUE,
        );
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("きろく（よこ, たて）");
        for (x, y) in pairs {
            ui.colored_label(MUTED, format!("({x}, {y})"));
        }
    });
}

fn relation(pairs: [(u8, u8); 5]) -> usize {
    let sum_x: i32 = pairs.iter().map(|&(x, _)| i32::from(x)).sum();
    let sum_y: i32 = pairs.iter().map(|&(_, y)| i32::from(y)).sum();
    let products: i32 = pairs
        .iter()
        .map(|&(x, y)| i32::from(x) * i32::from(y))
        .sum();
    match products * 5 - sum_x * sum_y {
        v if v > 0 => 0,
        v if v < 0 => 1,
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trend_questions_have_unique_peaks_and_increases() {
        for (index, trend) in TRENDS.iter().enumerate() {
            let largest = trend.values.iter().max().unwrap();
            assert_eq!(
                trend
                    .values
                    .iter()
                    .filter(|value| *value == largest)
                    .count(),
                1,
                "stage {}",
                index + 1
            );
            let differences: Vec<_> = trend
                .values
                .windows(2)
                .map(|pair| i16::from(pair[1]) - i16::from(pair[0]))
                .collect();
            let rise = differences.iter().max().unwrap();
            assert_eq!(
                differences.iter().filter(|value| *value == rise).count(),
                1,
                "stage {}",
                index + 1
            );
        }
    }

    #[test]
    fn comparison_examples_distinguish_counts_from_proportions() {
        for report in &REPORTS[4..8] {
            let Report::Strips {
                counts: [(a, total_a), (b, total_b)],
                ..
            } = *report
            else {
                panic!("expected strips")
            };
            assert_ne!(total_a, total_b);
            assert_ne!(
                a > b,
                u16::from(a) * u16::from(total_b) > u16::from(b) * u16::from(total_a)
            );
        }
    }
}
