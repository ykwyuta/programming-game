use crate::audio::{VoiceCue, VoicePlayer};
use crate::graph_studio::GraphStudio;
use crate::theme::{INK, MUTED, PicoMood, card_frame, draw_pico_guide, pill_button};
use eframe::egui::{self, Color32, RichText, Ui};

/// カードを ぜんぶ見て、なかまごとの数を自分で数える。カードになかまの名前は書かない
struct Survey {
    title: &'static str,
    task: &'static str,
    groups: [&'static str; 3],
    cards: &'static [(&'static str, usize)],
    /// うしろから何まいを ふせておくか。このときは、グラフは できあがっている
    hidden: usize,
}

const SURVEYS: [Survey; 12] = [
    Survey {
        title: "いろいろ いちば",
        task: "ぜんぶ じゅくした ときの いろで わけるよ。それぞれ いくつ あるかな？",
        groups: ["あか", "きいろ", "みどり"],
        cards: &[
            ("いちご", 0),
            ("バナナ", 1),
            ("さくらんぼ", 0),
            ("きゅうり", 2),
            ("レモン", 1),
            ("トマト", 0),
        ],
        hidden: 0,
    },
    Survey {
        title: "みなとの のりもの",
        task: "どこを とおる のりものかな？ ばしょごとに かぞえよう。",
        groups: ["うみ", "みち", "そら"],
        cards: &[
            ("ヨット", 0),
            ("バス", 1),
            ("ヘリコプター", 2),
            ("フェリー", 0),
            ("タクシー", 1),
            ("カヌー", 0),
        ],
        hidden: 0,
    },
    Survey {
        title: "おてんき にっき",
        task: "にっきには てんきが かいてないよ。ぶんを よんで、どんな てんきだったか かんがえよう。",
        groups: ["はれ", "くもり", "あめ"],
        cards: &[
            ("月：ひなたぼっこを した", 0),
            ("火：おひさまが でない。かさは いらない", 1),
            ("水：せんたくものが よく かわいた", 0),
            ("木：ながぐつで みずたまりを ふんだ", 2),
            ("金：そらが はいいろ。じめんは かわいたまま", 1),
            ("土：じぶんの かげが くっきり", 0),
            ("日：まぶしくて ぼうしを かぶった", 0),
        ],
        hidden: 0,
    },
    Survey {
        title: "こうさくの どうぐ",
        task: "なにを する どうぐかな？ つかいかたで わけて かぞえよう。",
        groups: ["きる", "くっつける", "かく"],
        cards: &[
            ("えんぴつ", 2),
            ("のり", 1),
            ("はさみ", 0),
            ("クレヨン", 2),
            ("セロハンテープ", 1),
            ("マーカー", 2),
        ],
        hidden: 0,
    },
    Survey {
        title: "としょかんの おたより",
        task: "だいめいだけで、なんの ほんか わかるかな？ しゅるいごとに かぞえよう。",
        groups: ["いきもの", "のりもの", "たべもの"],
        cards: &[
            ("カブトムシの ひみつ", 0),
            ("しんかんせん だいすき", 1),
            ("パンの つくりかた", 2),
            ("くじらの うた", 0),
            ("ひこうきの しくみ", 1),
            ("ぞうの いちにち", 0),
        ],
        hidden: 0,
    },
    Survey {
        title: "みのまわりの かたち",
        task: "まえから みると、どんな かたち？ おもいだして かぞえよう。",
        groups: ["まる", "さんかく", "しかく"],
        cards: &[
            ("10えんだま", 0),
            ("はがき", 2),
            ("おにぎり", 1),
            ("ハンカチ", 2),
            ("トランプ", 2),
            ("CD", 0),
        ],
        hidden: 0,
    },
    Survey {
        title: "ふせた カードの ひみつ",
        task: "グラフは ぜんぶの カードで できているよ。ふせた 1まいは、どの なかま？",
        groups: ["おどる", "うたう", "かく"],
        cards: &[
            ("たいこに あわせて ステップ", 0),
            ("がっしょう", 1),
            ("ピコの にがおえ", 2),
            ("マイクで ソロ", 1),
            ("ぼんおどり", 0),
            ("カラオケ", 1),
            ("マイクで デュエット", 1),
        ],
        hidden: 1,
    },
    Survey {
        title: "あしの かず たんけん",
        task: "いきものの あしの かずの グラフだよ。ふせた 2まいには、なにぼんあしが いる？",
        groups: ["2ほん", "4ほん", "6ぽん"],
        cards: &[
            ("すずめ", 0),
            ("バッタ", 2),
            ("ねこ", 1),
            ("アリ", 2),
            ("カモ", 0),
            ("チョウ", 2),
        ],
        hidden: 2,
    },
    Survey {
        title: "ボールの ひみつ",
        task: "スポーツを わけたよ。ふせた 2まいの なかまを、グラフから みつけよう。",
        groups: ["あしで ける", "ラケットで うつ", "みずの なか"],
        cards: &[
            ("サッカー", 0),
            ("テニス", 1),
            ("クロール", 2),
            ("フットサル", 0),
            ("たっきゅう", 1),
            ("キックベース", 0),
        ],
        hidden: 2,
    },
    Survey {
        title: "おひるの ちゅうもん",
        task: "ちゅうもんが 3まい ふせて あるよ。コックさんに かずを おしえてあげよう。",
        groups: ["パンの なかま", "おこめの なかま", "めんの なかま"],
        cards: &[
            ("サンドイッチ", 0),
            ("おにぎり", 1),
            ("うどん", 2),
            ("そば", 2),
            ("スパゲッティ", 2),
            ("トースト", 0),
            ("ラーメン", 2),
        ],
        hidden: 3,
    },
    Survey {
        title: "きせつの アルバム",
        task: "しゃしんを きせつで わけたよ。ふせた 3まいは、どの きせつ？",
        groups: ["はる", "なつ", "ふゆ"],
        cards: &[
            ("ゆきだるま", 2),
            ("さくらの おはなみ", 0),
            ("うちあげ はなび", 1),
            ("かきごおり", 1),
            ("にゅうがくしき", 0),
            ("せみとり", 1),
        ],
        hidden: 3,
    },
    Survey {
        title: "こうえんの さいごの なぞ",
        task: "みえて いるのは 3まいだけ。ふせた 4まいを、グラフから ぜんぶ あてよう。",
        groups: ["ゆれる", "ほる", "すべる"],
        cards: &[
            ("ブランコ", 0),
            ("すなばの トンネル", 1),
            ("ローラーの さか", 2),
            ("おおきな あな", 1),
            ("ながい すべりだい", 2),
            ("すなの おしろ", 1),
            ("どろの おしろ", 1),
        ],
        hidden: 4,
    },
];

/// 数は、ぜんぶ もの の数で書く（●の数ではない）
#[derive(Clone, Copy)]
enum Clue {
    Is(usize, usize),
    /// 1つめは 2つめより n おおい
    More(usize, usize, usize),
    /// 1つめは 2つめの 2ばい
    Twice(usize, usize),
    Same(usize, usize),
    Total(usize),
}

impl Clue {
    fn holds(self, counts: [usize; 3]) -> bool {
        match self {
            Self::Is(group, count) => counts[group] == count,
            Self::More(more, less, by) => counts[more] == counts[less] + by,
            Self::Twice(double, single) => counts[double] == counts[single] * 2,
            Self::Same(one, other) => counts[one] == counts[other],
            Self::Total(total) => counts.iter().sum::<usize>() == total,
        }
    }

    fn text(self, groups: [&str; 3]) -> String {
        match self {
            Self::Is(group, count) => format!("{}は {count}。", groups[group]),
            Self::More(more, less, by) => {
                format!("{}は、{}より {by} おおい。", groups[more], groups[less])
            }
            Self::Twice(double, single) => {
                format!("{}は、{}の 2ばい。", groups[double], groups[single])
            }
            Self::Same(one, other) => format!("{}と {}は おなじ。", groups[one], groups[other]),
            Self::Total(total) => format!("ぜんぶ あわせると {total}。"),
        }
    }
}

struct Riddle {
    title: &'static str,
    groups: [&'static str; 3],
    /// ● 1つが いくつぶんか
    each: usize,
    clues: &'static [Clue],
}

use Clue::{Is, More, Same, Total, Twice};

const RIDDLES: [Riddle; 12] = [
    Riddle {
        title: "くだものかごの なぞ",
        groups: ["りんご", "バナナ", "ぶどう"],
        each: 1,
        clues: &[Is(0, 2), More(1, 0, 3), More(0, 2, 1)],
    },
    Riddle {
        title: "さかなつりの なぞ",
        groups: ["アジ", "タイ", "イカ"],
        each: 1,
        clues: &[Same(0, 1), Is(1, 4), Total(9)],
    },
    Riddle {
        title: "ぼうしやさんの なぞ",
        groups: ["あか", "あお", "しろ"],
        each: 1,
        clues: &[Twice(1, 0), Is(0, 3), Total(10)],
    },
    Riddle {
        title: "もりの とりの なぞ",
        groups: ["すずめ", "はと", "カラス"],
        each: 1,
        clues: &[More(0, 1, 1), More(2, 0, 2), Is(2, 5)],
    },
    Riddle {
        title: "ほんだなの なぞ",
        groups: ["ずかん", "まんが", "えほん"],
        each: 1,
        clues: &[Total(9), Is(0, 4), More(1, 2, 1)],
    },
    Riddle {
        title: "おもちゃばこの なぞ",
        groups: ["こま", "けんだま", "つみき"],
        each: 1,
        clues: &[Same(0, 1), Total(8), Twice(2, 0)],
    },
    Riddle {
        title: "かいがらの なぞ",
        groups: ["しろ", "ピンク", "しましま"],
        each: 1,
        clues: &[Total(6), More(0, 1, 1), More(1, 2, 1)],
    },
    Riddle {
        title: "パンやさんの なぞ",
        groups: ["あんパン", "クロワッサン", "メロンパン"],
        each: 1,
        clues: &[Same(1, 2), Total(10), More(0, 1, 4)],
    },
    Riddle {
        title: "ばいばいの なぞ",
        groups: ["ねこ", "いぬ", "うさぎ"],
        each: 1,
        clues: &[Twice(1, 0), Twice(2, 1), Total(7)],
    },
    Riddle {
        title: "おかしの なぞ",
        groups: ["クッキー", "あめ", "ガム"],
        each: 2,
        clues: &[Is(0, 4), Twice(1, 0), Total(14)],
    },
    Riddle {
        title: "ほしぞらの なぞ",
        groups: ["あおい ほし", "あかい ほし", "しろい ほし"],
        each: 2,
        clues: &[Total(12), Same(0, 2), More(1, 0, 6)],
    },
    Riddle {
        title: "さいごの おおなぞ",
        groups: ["ふね", "いかだ", "カヌー"],
        each: 2,
        clues: &[Twice(2, 0), Total(18), More(2, 1, 2)],
    },
];

const COLORS: [Color32; 3] = [
    Color32::from_rgb(38, 115, 151),
    Color32::from_rgb(164, 92, 40),
    Color32::from_rgb(71, 115, 66),
];
const MAX: usize = 6;

pub struct InfoDesignGame {
    activity: Activity,
}

enum Activity {
    Count(CountGame),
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
            Activity::Count(CountGame::for_stage(level, step))
        } else {
            Activity::Graph(GraphStudio::new(level, step))
        };
        Self { activity }
    }

    pub fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        match &mut self.activity {
            Activity::Count(game) => game.ui(ui, voice),
            Activity::Graph(game) => game.ui(ui, voice),
        }
    }
}

#[derive(Clone, Copy)]
enum Sheet {
    Cards(&'static Survey),
    Riddle(&'static Riddle),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Editing,
    Wrong,
    Right,
}

/// −と＋で数を決めて、こたえあわせをする
struct CountGame {
    sheet: Sheet,
    counts: [usize; 3],
    answer: Answer,
}

impl Survey {
    fn shown(&self) -> &'static [(&'static str, usize)] {
        &self.cards[..self.cards.len() - self.hidden]
    }

    fn tally(cards: &[(&str, usize)]) -> [usize; 3] {
        let mut counts = [0; 3];
        for &(_, group) in cards {
            counts[group] += 1;
        }
        counts
    }

    /// 子どもが答える数。ふせたカードがあるときは、その中身だけ
    fn goal(&self) -> [usize; 3] {
        if self.hidden == 0 {
            Self::tally(self.cards)
        } else {
            Self::tally(&self.cards[self.shown().len()..])
        }
    }
}

impl CountGame {
    fn for_stage(level: u8, step: u8) -> Self {
        let index = usize::from(step - 1);
        Self {
            sheet: if level == 1 {
                Sheet::Cards(&SURVEYS[index])
            } else {
                Sheet::Riddle(&RIDDLES[index])
            },
            counts: [0; 3],
            answer: Answer::Editing,
        }
    }

    fn each(&self) -> usize {
        match self.sheet {
            Sheet::Cards(_) => 1,
            Sheet::Riddle(riddle) => riddle.each,
        }
    }

    fn amounts(&self) -> [usize; 3] {
        self.counts.map(|count| count * self.each())
    }

    fn check(&mut self) {
        let right = match self.sheet {
            Sheet::Cards(survey) => self.counts == survey.goal(),
            Sheet::Riddle(riddle) => riddle.clues.iter().all(|clue| clue.holds(self.amounts())),
        };
        self.answer = if right { Answer::Right } else { Answer::Wrong };
    }

    fn ui(&mut self, ui: &mut Ui, voice: &mut VoicePlayer) -> bool {
        let (text, key) = match (self.sheet, self.answer) {
            (Sheet::Cards(survey), Answer::Right) if survey.hidden > 0 => (
                "せいかい！ グラフと みえる カードの ちがいに きがついたね！",
                "",
            ),
            (Sheet::Cards(_), Answer::Right) => {
                ("せいかい！ じぶんで かぞえて、グラフが できたね！", "")
            }
            (Sheet::Riddle(_), Answer::Right) => {
                ("なぞが とけた！ てがかりが ぜんぶ ぴったりだよ！", "")
            }
            (Sheet::Cards(survey), Answer::Wrong) if survey.hidden > 0 => (
                "おしい！ グラフの かずから、みえている カードの かずを ひいてみよう。",
                "sort.hidden_retry",
            ),
            (Sheet::Cards(_), Answer::Wrong) => (
                "どこかの かずが ちがうよ。カードを 1まいずつ ゆびで さして、かぞえなおそう。",
                "sort.count_retry",
            ),
            (Sheet::Riddle(_), Answer::Wrong) => (
                "×の てがかりを みてね。かずを かえたら、ほかの てがかりも たしかめよう。",
                "sort.clues_retry",
            ),
            (Sheet::Cards(survey), _) if survey.hidden > 0 => (
                "ふせた カードが あるよ。グラフを ヒントに、なかみを あてよう！",
                "sort.hidden",
            ),
            (Sheet::Cards(_), _) => (
                "カードを ぜんぶ みて、なかまごとに かぞえよう。＋を おすと、ぼうが のびるよ。",
                "sort.count",
            ),
            (Sheet::Riddle(riddle), _) if riddle.each > 1 => (
                "こんどは ● 1つが 2こぶん！ てがかりが ぜんぶ ○に なる グラフは どれ？",
                "sort.clues_two",
            ),
            (Sheet::Riddle(_), _) => (
                "てがかりが ぜんぶ ○に なるように、グラフを つくろう。どの てがかりから つかう？",
                "sort.clues",
            ),
        };
        let (mood, cue) = match self.answer {
            Answer::Right => (PicoMood::Happy, VoiceCue::Clear),
            Answer::Wrong => (PicoMood::Surprised, VoiceCue::Guide(key)),
            Answer::Editing => (PicoMood::Normal, VoiceCue::Guide(key)),
        };
        draw_pico_guide(ui, mood, text, voice, cue);
        ui.add_space(6.0);
        if ui.available_width() >= 760.0 {
            ui.columns(2, |columns| {
                self.question(&mut columns[0]);
                self.chart(&mut columns[1]);
            });
        } else {
            self.question(ui);
            self.chart(ui);
        }
        self.answer == Answer::Right
    }

    fn question(&self, ui: &mut Ui) {
        let title = match self.sheet {
            Sheet::Cards(survey) => survey.title,
            Sheet::Riddle(riddle) => riddle.title,
        };
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(21.0).strong().color(INK));
            ui.add_space(4.0);
            match self.sheet {
                Sheet::Cards(survey) => {
                    ui.label(survey.task);
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for (index, (name, _)) in survey.cards.iter().enumerate() {
                            let hidden = index >= survey.shown().len();
                            let closed = hidden && self.answer != Answer::Right;
                            let (name, fill) = match (closed, hidden) {
                                (true, _) => ("？", Color32::from_rgb(214, 204, 236)),
                                (_, true) => (*name, Color32::from_rgb(236, 230, 250)),
                                _ => (*name, Color32::from_rgb(241, 246, 234)),
                            };
                            // カードは おせないが、ボタンの形だと 1行のまま 折り返せる
                            let card = egui::Button::new(
                                RichText::new(name).size(17.0).strong().color(INK),
                            )
                            .fill(fill)
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(190, 204, 186)))
                            .wrap_mode(egui::TextWrapMode::Extend)
                            .min_size(egui::vec2(44.0, 40.0));
                            ui.add(card);
                        }
                    });
                }
                Sheet::Riddle(riddle) => {
                    for (index, clue) in riddle.clues.iter().enumerate() {
                        let mark = match self.answer {
                            Answer::Editing => "・",
                            _ if clue.holds(self.amounts()) => "○",
                            _ => "×",
                        };
                        let color = match mark {
                            "○" => Color32::from_rgb(28, 113, 78),
                            "×" => Color32::from_rgb(184, 52, 52),
                            _ => INK,
                        };
                        let text =
                            format!("{mark} てがかり{}：{}", index + 1, clue.text(riddle.groups));
                        ui.label(RichText::new(text).size(17.0).strong().color(color));
                        ui.add_space(4.0);
                    }
                }
            }
        });
    }

    fn chart(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (groups, bars, hidden) = match self.sheet {
                Sheet::Cards(survey) if survey.hidden > 0 => {
                    (survey.groups, Survey::tally(survey.cards), survey.hidden)
                }
                Sheet::Cards(survey) => (survey.groups, self.counts, 0),
                Sheet::Riddle(riddle) => (riddle.groups, self.counts, 0),
            };
            let pictogram = matches!(self.sheet, Sheet::Riddle(_));
            let title = match (pictogram, self.each()) {
                (true, 1) => "絵グラフ（● 1つで 1こ）",
                (true, _) => "絵グラフ（● 1つで 2こ）",
                _ => "ぼうグラフ",
            };
            ui.label(RichText::new(title).size(19.0).strong());
            let size = egui::vec2(ui.available_width(), 190.0);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let plot = egui::Rect::from_min_max(
                rect.min + egui::vec2(25.0, 12.0),
                rect.max - egui::vec2(7.0, 26.0),
            );
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 10.0, Color32::from_rgb(243, 246, 239));
            let height = plot.height() / MAX as f32;
            for tick in 0..=MAX {
                let y = plot.bottom() - height * tick as f32;
                let line = egui::Stroke::new(1.0, Color32::from_rgb(213, 222, 211));
                painter.hline(plot.x_range(), y, line);
                painter.text(
                    egui::pos2(plot.left() - 7.0, y),
                    egui::Align2::RIGHT_CENTER,
                    tick * self.each(),
                    egui::FontId::proportional(12.0),
                    MUTED,
                );
            }
            let spacing = plot.width() / 3.0;
            let center = |group: usize| plot.left() + spacing * (group as f32 + 0.5);
            for (group, &color) in COLORS.iter().enumerate() {
                if pictogram {
                    for mark in 0..bars[group] {
                        let y = plot.bottom() - height * (mark as f32 + 0.5);
                        let place = egui::pos2(center(group), y);
                        painter.circle_filled(place, height * 0.38, color);
                    }
                } else {
                    let bar = egui::Rect::from_min_max(
                        egui::pos2(
                            center(group) - (spacing * 0.27).min(38.0),
                            plot.bottom() - height * bars[group] as f32,
                        ),
                        egui::pos2(center(group) + (spacing * 0.27).min(38.0), plot.bottom()),
                    );
                    painter.rect_filled(bar, 4.0, color);
                }
                painter.text(
                    egui::pos2(center(group), plot.bottom() + 5.0),
                    egui::Align2::CENTER_TOP,
                    groups[group],
                    egui::FontId::proportional(13.0),
                    INK,
                );
            }
            let placed = self.counts.iter().sum::<usize>();
            if hidden > 0 {
                ui.add_space(4.0);
                ui.strong(format!("ふせた カードの かず（{placed} / {hidden} まい）"));
            }
            self.counters(ui, center, spacing, placed, hidden);
            ui.add_space(6.0);
            let ready = self.answer == Answer::Editing
                && if hidden > 0 {
                    placed == hidden
                } else {
                    placed > 0
                };
            let check = ui.add_enabled_ui(ready, |ui| pill_button(ui, "こたえあわせ", COLORS[0]));
            if check.inner.clicked() {
                self.check();
            }
        });
    }

    /// それぞれの ぼうの 真下に − 数 ＋ をならべる
    fn counters(
        &mut self,
        ui: &mut Ui,
        center: impl Fn(usize) -> f32,
        spacing: f32,
        placed: usize,
        hidden: usize,
    ) {
        // せまい 画面では ＋・数・− を たてに ならべる
        let stacked = spacing < 140.0;
        let height = if stacked { 128.0 } else { 48.0 };
        let size = egui::vec2(ui.available_width(), height);
        let (row, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        for group in 0..3 {
            let middle = egui::pos2(center(group), row.center().y);
            let number = self.amounts()[group];
            let full = self.counts[group] == MAX || (hidden > 0 && placed == hidden);
            for (label, side, allowed) in [("−", -1.0, self.counts[group] > 0), ("＋", 1.0, !full)]
            {
                let offset = if stacked {
                    egui::vec2(0.0, -side * 42.0)
                } else {
                    egui::vec2(side * 40.0, 0.0)
                };
                let place = egui::Rect::from_center_size(middle + offset, egui::vec2(44.0, 40.0));
                let allowed = allowed && self.answer != Answer::Right;
                // その場所だけの小さな ui にして、下へ よけいな すきまを つくらない
                let clicked = ui
                    .scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
                        let button = egui::Button::new(label).min_size(place.size());
                        ui.add_enabled(allowed, button)
                    })
                    .inner
                    .clicked();
                if clicked {
                    if side > 0.0 {
                        self.counts[group] += 1;
                    } else {
                        self.counts[group] -= 1;
                    }
                    self.answer = Answer::Editing;
                }
            }
            let font = egui::FontId::proportional(19.0);
            ui.painter()
                .text(middle, egui::Align2::CENTER_CENTER, number, font, INK);
        }
        // ボタンの ui が カーソルを もどすので、行の したへ すすめなおす
        ui.advance_cursor_after_rect(row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_never_name_their_group() {
        for survey in &SURVEYS {
            for (name, _) in survey.shown() {
                for group in survey.groups {
                    assert!(!name.contains(group), "{name} says {group}");
                }
            }
            let mut game = CountGame {
                sheet: Sheet::Cards(survey),
                counts: survey.goal(),
                answer: Answer::Editing,
            };
            game.check();
            assert_eq!(game.answer, Answer::Right);
            game.counts.rotate_left(1);
            game.check();
            assert_eq!(game.answer, Answer::Wrong, "{}", survey.title);
            assert!(
                Survey::tally(survey.cards)
                    .iter()
                    .all(|&count| count <= MAX)
            );
        }
    }

    #[test]
    fn every_riddle_has_exactly_one_answer_and_needs_every_clue() {
        let solutions = |clues: &[Clue], each: usize| {
            let mut found = 0;
            for code in 0..(MAX + 1).pow(3) {
                let digit = |place: u32| code / (MAX + 1).pow(place) % (MAX + 1) * each;
                let counts = [digit(0), digit(1), digit(2)];
                found += usize::from(clues.iter().all(|clue| clue.holds(counts)));
            }
            found
        };
        for riddle in &RIDDLES {
            assert_eq!(solutions(riddle.clues, riddle.each), 1, "{}", riddle.title);
            for skipped in 0..riddle.clues.len() {
                let mut fewer = riddle.clues.to_vec();
                fewer.remove(skipped);
                assert!(solutions(&fewer, riddle.each) > 1, "{}", riddle.title);
            }
        }
    }
}
