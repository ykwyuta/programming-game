//! じぶんの しわけゲームを つくって、だれかに あててもらう

use super::art::{Goods, Look, Place, Sky, draw_cover, draw_goods, draw_place, draw_sky};
use super::engine::{
    CORRECT, GOLD, Game, MAX_NAME, MAX_PARCELS, Machine, Parcel, Tint, WRONG, blank, heading,
    side_by_side,
};
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{INK, MUTED, card_frame, pill_button, voice_button};
use crate::workshop::{Blueprint, HARBOR, WorkshopArt, WorkshopClear, WorkshopGame};
use eframe::egui::{self, Align2, Color32, FontId, Painter, Rect, RichText, Stroke, Ui, vec2};

const SHELF_KEY: &str = "joho-sorting-shelf-v1";
const MAX_GAMES: usize = 8;
const STEPS: [&str; 4] = ["え", "にもつ", "ルール", "なまえ"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum View {
    Shelf,
    Edit(usize, usize),
    Title(usize),
    Play(usize),
}

pub(super) struct Maker {
    games: Vec<Game>,
    view: View,
    machine: Machine,
    reported: bool,
    code: String,
    notice: &'static str,
    deleting: Option<usize>,
    names: usize,
    save_failed: bool,
}

impl Default for Maker {
    fn default() -> Self {
        let mut games: Vec<Game> = crate::storage::read(SHELF_KEY).unwrap_or_default();
        games.retain(Game::sound);
        games.truncate(MAX_GAMES);
        Self {
            games,
            view: View::Shelf,
            machine: Machine::default(),
            reported: false,
            code: String::new(),
            notice: "",
            deleting: None,
            names: 0,
            save_failed: false,
        }
    }
}

impl Maker {
    /// がめんが かわったら スクロールを もどすための ばんごう
    pub fn view_id(&self) -> usize {
        match self.view {
            View::Shelf => 0,
            View::Title(_) => 1,
            View::Play(_) => 2,
            View::Edit(_, step) => 3 + step,
        }
    }

    pub fn on_shelf(&self) -> bool {
        self.view == View::Shelf
    }

    pub fn open_shelf(&mut self) {
        self.go(View::Shelf);
    }

    fn go(&mut self, view: View) {
        self.view = view;
        self.notice = "";
        self.deleting = None;
        self.reported = false;
        self.machine.load(match view {
            // あそぶ ひとには、ルールを かくす
            View::Play(index) => (0..self.games[index].rules.len()).map(blank).collect(),
            View::Edit(index, _) => self.games[index].rules.clone(),
            View::Shelf | View::Title(_) => Vec::new(),
        });
    }

    fn save(&mut self) {
        self.save_failed = !crate::storage::write(SHELF_KEY, &self.games);
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
    ) -> Option<WorkshopClear> {
        let before = self.view;
        let mut clear = None;
        match self.view {
            View::Shelf => self.shelf(ui, art, voice),
            View::Edit(index, step) => self.edit(ui, art, voice, index, step),
            View::Title(index) => self.title(ui, art, voice, index),
            View::Play(index) => clear = self.play(ui, art, voice, index),
        }
        if self.save_failed {
            ui.colored_label(WRONG, "この きかいには ほぞんできなかったよ。");
        }
        if self.view != before {
            ui.ctx().request_repaint();
        }
        clear
    }

    fn shelf(&mut self, ui: &mut Ui, art: &WorkshopArt, voice: &mut VoicePlayer) {
        guide(
            ui,
            voice,
            VoiceCue::Guide("sorting.shelf"),
            "じぶんの ゲームの たな",
            "えと ルールを きめて、きみだけの もんだいを つくろう。できたら だれかに あててもらおう！",
        );
        if self.games.len() < MAX_GAMES {
            if pill_button(ui, "＋ あたらしい ゲームを つくる", GOLD).clicked() {
                // さいしょから 2つ おいて、えらんだ えが すぐ みえるように する
                let mut game = Game {
                    parcels: [Tint::Red, Tint::Blue]
                        .map(|tint| Parcel { tint, heavy: true })
                        .to_vec(),
                    ..Game::default()
                };
                game.name = self.suggest_name(game.look.goods);
                self.games.push(game);
                self.save();
                self.go(View::Edit(self.games.len() - 1, 0));
                return;
            }
        } else {
            ui.colored_label(
                MUTED,
                "たなが いっぱいだよ。いらない ゲームを けすと、また つくれるよ。",
            );
        }
        ui.add_space(8.0);

        let columns = if ui.available_width() >= 900.0 {
            3
        } else if ui.available_width() >= 560.0 {
            2
        } else {
            1
        };
        let mut next = None;
        let mut delete = None;
        let deleting = &mut self.deleting;
        for (row, games) in self.games.chunks(columns).enumerate() {
            ui.columns(columns, |cells| {
                for (column, (game, ui)) in games.iter().zip(cells).enumerate() {
                    let index = row * columns + column;
                    card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let size = vec2(ui.available_width(), 150.0);
                        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                        draw_cover(ui.painter(), rect, game, art, None);
                        if game.received {
                            ui.colored_label(MUTED, "もらった ゲーム");
                        }
                        if *deleting == Some(index) {
                            ui.label("ほんとうに けす？ もう もどせないよ。");
                            ui.horizontal_wrapped(|ui| {
                                if small_button(ui, "やめる") {
                                    *deleting = None;
                                }
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("けす").color(Color32::WHITE),
                                        )
                                        .fill(WRONG)
                                        .min_size(vec2(64.0, 44.0)),
                                    )
                                    .clicked()
                                {
                                    delete = Some(index);
                                }
                            });
                            return;
                        }
                        ui.horizontal_wrapped(|ui| {
                            if game.trouble().is_none() {
                                if small_button(ui, "▶ ひらく") {
                                    next = Some(View::Title(index));
                                }
                                if !game.received && small_button(ui, "なおす") {
                                    next = Some(View::Edit(index, 0));
                                }
                            } else if small_button(ui, "つづきを つくる ▶") {
                                next = Some(View::Edit(index, 0));
                            }
                            if small_button(ui, "けす") {
                                *deleting = Some(index);
                            }
                        });
                    });
                }
            });
        }
        if let Some(index) = delete {
            self.games.remove(index);
            self.deleting = None;
            self.save();
            ui.ctx().request_repaint();
        }
        if let Some(view) = next {
            self.go(view);
            return;
        }
        ui.add_space(8.0);
        ui.collapsing("もらった コードで あそぶ", |ui| {
            let field = egui::TextEdit::singleline(&mut self.code)
                .char_limit(12_000)
                .hint_text("ここに コードを はりつける")
                .desired_width(ui.available_width().min(420.0));
            if ui.add(field).changed() {
                self.notice = "";
            }
            let ready = !self.code.trim().is_empty() && self.games.len() < MAX_GAMES;
            ui.add_enabled_ui(ready, |ui| {
                if !small_button(ui, "たなに いれる") {
                    return;
                }
                if let Some(mut game) = Game::from_code(&self.code) {
                    game.received = true;
                    self.games.push(game);
                    self.code.clear();
                    self.save();
                    self.notice = "たなに はいったよ！";
                } else {
                    self.notice = "しわけゲームの コードか、たしかめてね。";
                }
            });
            if !self.notice.is_empty() {
                ui.label(self.notice);
            }
        });
    }

    fn suggest_name(&mut self, goods: Goods) -> String {
        let turn = self.names + self.games.len();
        self.names += 1;
        suggested_name(turn, goods)
    }

    fn edit(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
        index: usize,
        step: usize,
    ) {
        let mut target = None;
        ui.horizontal_wrapped(|ui| {
            if small_button(ui, "← たなへ") {
                target = Some(View::Shelf);
            }
            for (number, name) in STEPS.into_iter().enumerate() {
                let tab = egui::Button::new(format!("{} {name}", number + 1))
                    .selected(number == step)
                    .min_size(vec2(64.0, 44.0));
                if ui.add(tab).clicked() {
                    target = Some(View::Edit(index, number));
                }
            }
        });
        let (title, text) = [
            ("えを えらぼう", "なにを、どこへ はこぶ ゲームに する？"),
            (
                "にもつを ならべよう",
                "すきな ものを おすと、ならぶよ。ならべた ものを おすと、かたづけられるよ。",
            ),
            (
                "ひみつの ルールを きめよう",
                "きみの ルールで わけた けっかが、そのまま もんだいの えに なるよ。",
            ),
            (
                "なまえを つけよう",
                "あそびたくなる なまえを つけて、かんせいさせよう！",
            ),
        ][step];
        guide(
            ui,
            voice,
            VoiceCue::Indexed("sorting.make", step as u8),
            title,
            text,
        );

        let before = self.games[index].clone();
        let mut game = before.clone();
        let board = game.board();
        let mut rename = false;
        side_by_side(
            ui,
            &mut self.machine,
            |machine, ui| {
                if step == 3 {
                    card_frame().show(ui, |ui| {
                        let width = ui.available_width();
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(width, 240.0), egui::Sense::hover());
                        draw_cover(ui.painter(), rect, &before, art, None);
                    });
                } else {
                    machine.scene(
                        ui,
                        art,
                        &board,
                        "いま つくっている ゲーム",
                        before.rules_ready(),
                    );
                }
            },
            |machine, ui| {
                let started = match step {
                    0 => {
                        pick_look(ui, art, &mut game.look);
                        false
                    }
                    1 => {
                        pick_parcels(ui, &mut game);
                        false
                    }
                    2 => {
                        let started = pick_rules(ui, machine, &board);
                        game.rules.clone_from(&machine.rules);
                        started
                    }
                    _ => {
                        rename = pick_name(ui, &mut game);
                        false
                    }
                };
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if step > 0 && small_button(ui, "◀ もどる") {
                        target = Some(View::Edit(index, step - 1));
                    }
                    if step + 1 < STEPS.len() {
                        if pill_button(ui, "つぎへ ▶", HARBOR).clicked() {
                            target = Some(View::Edit(index, step + 1));
                        }
                        return;
                    }
                    ui.add_enabled_ui(game.trouble().is_none(), |ui| {
                        if pill_button(ui, "★ かんせい！", GOLD).clicked() {
                            target = Some(View::Title(index));
                        }
                    });
                });
                started
            },
        );
        if rename {
            let goods = game.look.goods;
            game.name = self.suggest_name(goods);
        }
        if game.look.goods != before.look.goods {
            // おまかせの なまえなら、はこぶ ものに あわせて かえる
            if let Some(turn) =
                (0..NAMES).find(|&turn| suggested_name(turn, before.look.goods) == before.name)
            {
                game.name = suggested_name(turn, game.look.goods);
            }
        }
        if game != before {
            if game.parcels != before.parcels {
                self.machine.stop();
            }
            self.games[index] = game;
            self.save();
            ui.ctx().request_repaint();
        }
        if let Some(view) = target {
            self.go(view);
        }
    }

    fn title(&mut self, ui: &mut Ui, art: &WorkshopArt, voice: &mut VoicePlayer, index: usize) {
        let game = &self.games[index];
        // もらった ゲームでは、つくった ひとではなく あてる ひとに はなす
        let (cue, invite) = if game.received {
            (
                "sorting.play",
                "ルールは「？」に かくれているよ。あてられるかな？",
            )
        } else {
            (
                "sorting.title",
                "ルールは「？」に かくれているよ。だれかに あててもらおう！",
            )
        };
        voice.guide(VoiceCue::Guide(cue));
        let width = ui.available_width();
        let size = vec2(width, (width * 0.5).clamp(220.0, 400.0));
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let time = ui.input(|input| input.time);
        draw_cover(ui.painter(), rect, game, art, Some(time));
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
        ui.add_space(8.0);
        let mut next = None;
        ui.horizontal_wrapped(|ui| {
            if pill_button(ui, "▶ あそぶ", GOLD).clicked() {
                next = Some(View::Play(index));
            }
            if !game.received && small_button(ui, "なおす") {
                next = Some(View::Edit(index, 0));
            }
            if small_button(ui, "← たなへ") {
                next = Some(View::Shelf);
            }
        });
        ui.label(RichText::new(invite).size(16.0).color(INK));
        if !game.received {
            ui.horizontal_wrapped(|ui| {
                if small_button(ui, "ともだちに わたす コードを コピー") {
                    ui.ctx().copy_text(game.code());
                    self.notice =
                        "コピーしたよ。もらった ひとは、たなの「もらった コードで あそぶ」に はりつけてね。";
                }
            });
        }
        if !self.notice.is_empty() {
            ui.colored_label(MUTED, self.notice);
        }
        if let Some(view) = next {
            self.go(view);
        }
    }

    fn play(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
        index: usize,
    ) -> Option<WorkshopClear> {
        let game = &self.games[index];
        let board = game.board();
        let outcome = self.machine.outcome(ui, &board);
        let mut next = small_button(ui, "← タイトル").then_some(View::Title(index));
        voice.guide(match outcome {
            None => VoiceCue::Guide("sorting.play"),
            Some(None) => VoiceCue::Clear,
            Some(Some(_)) => VoiceCue::Guide("sorting.miss"),
        });
        ui.label(
            RichText::new(game.title())
                .size(26.0)
                .strong()
                .color(HARBOR),
        );
        ui.add(
            egui::Label::new(
                RichText::new("えと おなじに わけるには、どんな ルールかな？ 「？」を あててね。")
                    .size(16.0),
            )
            .wrap(),
        );
        side_by_side(
            ui,
            &mut self.machine,
            |machine, ui| {
                machine.scene(ui, art, &board, "この えと おなじに しよう", true);
                let Some(mistake) = outcome else { return };
                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(index) = mistake {
                        machine.explain(ui, &board, index);
                        ui.label("ルールを なおして、もういちど スタートしよう。");
                        return;
                    }
                    ui.label(
                        RichText::new(format!("「{}」を といたよ！", game.title()))
                            .size(20.0)
                            .strong()
                            .color(CORRECT),
                    );
                    ui.horizontal_wrapped(|ui| {
                        if small_button(ui, "もういちど") {
                            next = Some(View::Play(index));
                        }
                        if small_button(ui, "たなへ もどる") {
                            next = Some(View::Shelf);
                        }
                    });
                });
            },
            |machine, ui| machine.panel(ui, &board, "ルールを あてよう", "▶ スタート"),
        );
        let solved = outcome == Some(None);
        let own = !game.received;
        let just_solved = solved && !self.reported;
        self.reported = solved;
        if let Some(view) = next {
            self.go(view);
            ui.ctx().request_repaint();
        }
        (just_solved && own).then_some(WorkshopClear {
            game: WorkshopGame::Sorting,
            tested_project: true,
            changed_project: true,
            bonus: None,
        })
    }
}

const NAMES: usize = 15;

fn suggested_name(turn: usize, goods: Goods) -> String {
    const FRONT: [&str; 5] = ["わくわく", "ひみつの", "びっくり", "にじいろ", "ドキドキ"];
    const BACK: [&str; 3] = ["パズル", "おとどけ", "クイズ"];
    format!(
        "{} {}{}",
        FRONT[turn % FRONT.len()],
        goods.label(),
        BACK[turn % BACK.len()]
    )
}

fn guide(ui: &mut Ui, voice: &mut VoicePlayer, cue: VoiceCue, title: &str, text: &str) {
    voice.guide(cue);
    ui.horizontal(|ui| {
        voice_button(ui, voice, cue, "▶ きく");
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(20.0).strong().color(HARBOR));
            ui.add(egui::Label::new(RichText::new(text).size(16.0)).wrap());
        });
    });
    ui.add_space(6.0);
}

fn small_button(ui: &mut Ui, label: &str) -> bool {
    ui.add(egui::Button::new(label).min_size(vec2(64.0, 44.0)))
        .clicked()
}

/// えの ついた おおきな ボタン
fn picture_button(
    ui: &mut Ui,
    label: &str,
    selected: bool,
    size: egui::Vec2,
    draw: impl FnOnce(&Painter, Rect),
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, label)
    });
    let border = if selected {
        Stroke::new(3.0, GOLD)
    } else if response.hovered() || response.has_focus() {
        Stroke::new(2.0, HARBOR)
    } else {
        Stroke::new(1.0, Color32::from_rgb(200, 210, 205))
    };
    let painter = ui.painter_at(rect.expand(2.0));
    painter.rect(
        rect,
        10.0,
        Color32::from_rgb(250, 251, 247),
        border,
        egui::StrokeKind::Inside,
    );
    let picture = Rect::from_min_max(rect.min + vec2(6.0, 6.0), rect.max - vec2(6.0, 24.0));
    draw(&painter, picture);
    painter.text(
        rect.center_bottom() - vec2(0.0, 6.0),
        Align2::CENTER_BOTTOM,
        label,
        FontId::proportional(14.0),
        INK,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn pick_look(ui: &mut Ui, art: &WorkshopArt, look: &mut Look) {
    const CARD: egui::Vec2 = vec2(92.0, 82.0);
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        heading(ui, "はこぶ もの");
        ui.horizontal_wrapped(|ui| {
            for (goods, tint) in Goods::ALL.into_iter().zip(Tint::ALL) {
                let parcel = Parcel { tint, heavy: true };
                if picture_button(
                    ui,
                    goods.label(),
                    look.goods == goods,
                    CARD,
                    |painter, rect| {
                        draw_goods(painter, rect.center(), 46.0, parcel, goods, false, 1.0);
                    },
                ) {
                    look.goods = goods;
                }
            }
        });
        heading(ui, "いきさき");
        ui.horizontal_wrapped(|ui| {
            for place in Place::ALL {
                if picture_button(
                    ui,
                    place.label(),
                    look.place == place,
                    CARD,
                    |painter, rect| {
                        let picture = Rect::from_center_size(rect.center(), vec2(66.0, 50.0));
                        draw_place(painter, picture, place, art);
                    },
                ) {
                    look.place = place;
                }
            }
        });
        heading(ui, "そら");
        ui.horizontal_wrapped(|ui| {
            for sky in Sky::ALL {
                if picture_button(ui, sky.label(), look.sky == sky, CARD, |painter, rect| {
                    draw_sky(painter, rect, sky);
                }) {
                    look.sky = sky;
                }
            }
        });
    });
}

fn pick_parcels(ui: &mut Ui, game: &mut Game) {
    const CARD: egui::Vec2 = vec2(66.0, 78.0);
    let goods = game.look.goods;
    let name = |parcel: Parcel| parcel.tint.label();
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        heading(ui, "おすと ならぶよ");
        ui.add_enabled_ui(game.parcels.len() < MAX_PARCELS, |ui| {
            for heavy in [true, false] {
                ui.horizontal_wrapped(|ui| {
                    for tint in Tint::ALL {
                        let parcel = Parcel { tint, heavy };
                        if picture_button(ui, name(parcel), false, CARD, |painter, rect| {
                            draw_goods(painter, rect.center(), 46.0, parcel, goods, true, 1.0);
                        }) {
                            game.parcels.push(parcel);
                        }
                    }
                });
            }
        });
        ui.separator();
        heading(
            ui,
            &format!("ならべた もの　{} / {MAX_PARCELS}", game.parcels.len()),
        );
        if game.parcels.is_empty() {
            ui.colored_label(MUTED, "まだ なにも ないよ。うえから えらんでね。");
        }
        let mut remove = None;
        ui.horizontal_wrapped(|ui| {
            for (index, &parcel) in game.parcels.iter().enumerate() {
                ui.push_id(index, |ui| {
                    if picture_button(ui, "× はずす", false, CARD, |painter, rect| {
                        draw_goods(painter, rect.center(), 46.0, parcel, goods, true, 1.0);
                    }) {
                        remove = Some(index);
                    }
                });
            }
        });
        if let Some(index) = remove {
            game.parcels.remove(index);
        }
    });
}

fn pick_rules(ui: &mut Ui, machine: &mut Machine, board: &super::engine::Board) -> bool {
    if board.parcels.is_empty() {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label("さきに「2 にもつ」で、にもつを ならべてね。");
        });
        return false;
    }
    ui.horizontal_wrapped(|ui| {
        for count in [1, 2] {
            let button = egui::Button::new(format!("ルール {count}つ"))
                .selected(machine.rules.len() == count)
                .min_size(vec2(84.0, 44.0));
            if ui.add(button).clicked() && machine.rules.len() != count {
                let mut rules = machine.rules.clone();
                if count == 2 {
                    rules.push(blank(1));
                } else {
                    rules.retain(|rule| rule.ship == 0);
                }
                machine.load(rules);
                ui.ctx().request_repaint();
            }
        }
    });
    if machine.rules.len() + 1 != board.places {
        return false;
    }
    machine.panel(ui, board, "ひみつの ルール", "▶ うごかしてみる")
}

/// なまえを おまかせに するなら true
fn pick_name(ui: &mut Ui, game: &mut Game) -> bool {
    let mut suggest = false;
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        heading(ui, "ゲームの なまえ");
        ui.add(
            egui::TextEdit::singleline(&mut game.name)
                .char_limit(MAX_NAME)
                .font(FontId::proportional(20.0))
                .desired_width(ui.available_width().min(360.0)),
        );
        suggest = small_button(ui, "なまえを おまかせ");
        ui.separator();
        if let Some(trouble) = game.trouble() {
            ui.label(RichText::new("かんせいまで あと すこし").strong());
            ui.colored_label(WRONG, trouble);
            return;
        }
        ui.colored_label(CORRECT, RichText::new("あそべるように なったよ！").strong());
        match game.answers() {
            1 => ui.label("こたえは 1つだけ。しっかり かんがえる もんだいだね。"),
            count => ui.label(format!(
                "こたえは {count}つ あるよ。にもつを ふやすと、1つに できるかも。"
            )),
        };
    });
    suggest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggested_names_fit_and_do_not_repeat() {
        for goods in Goods::ALL {
            let mut names: Vec<_> = (0..NAMES).map(|turn| suggested_name(turn, goods)).collect();
            assert!(names.iter().all(|name| name.chars().count() <= MAX_NAME));
            names.sort();
            names.dedup();
            assert_eq!(names.len(), NAMES);
        }
    }
}
