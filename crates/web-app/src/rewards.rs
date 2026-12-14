use crate::adventure::{LEVELS, Progress, STEPS, Stage, level_clears};
use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{INK, MUTED, card_frame, pill_button, voice_button};
use crate::workshop::WorkshopRoute;
use curriculum::Domain;
use eframe::egui::{self, Color32, Rect, RichText, TextureHandle, Ui, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const SAVE_KEY: &str = "joho-treasure-album-v1";
const GOLD: Color32 = Color32::from_rgb(248, 219, 147);
const INK_GOLD: Color32 = Color32::from_rgb(135, 78, 26);
const PLACEHOLDER: Color32 = Color32::from_rgb(239, 231, 208);

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub enum Reward {
    Blocks,
    Maze,
    Festival,
    Camera,
    Lighthouse,
    Maker,
    Key,
    Compass,
    Shell,
    Cargo,
    Medal,
    Lantern,
    Shortcut,
    SwiftShip,
    TwinKeys,
    MakerKit,
    ExplorerFlag,
    GrandPrize,
}

impl Reward {
    const ALL: [Self; 18] = [
        Self::Blocks,
        Self::Maze,
        Self::Festival,
        Self::Camera,
        Self::Lighthouse,
        Self::Maker,
        Self::Key,
        Self::Compass,
        Self::Shell,
        Self::Cargo,
        Self::Medal,
        Self::Lantern,
        Self::Shortcut,
        Self::SwiftShip,
        Self::TwinKeys,
        Self::MakerKit,
        Self::ExplorerFlag,
        Self::GrandPrize,
    ];

    fn tab(self) -> AlbumTab {
        if self <= Self::Maker {
            AlbumTab::Cards
        } else if self <= Self::Lantern {
            AlbumTab::Items
        } else {
            AlbumTab::Challenges
        }
    }

    fn description(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Blocks => (
                "ピコの いっぽ",
                "ブロックのしまの おだいを 1つ クリア",
                "ブロックを つなぐと、ピコの みちが できるよ。",
            ),
            Self::Maze => (
                "ひみつの とびら",
                "ひらめきのしまの おだいを 1つ クリア",
                "とびらの むこうから、うみの おとが するよ。",
            ),
            Self::Festival => (
                "ゆうやけの おまつり",
                "つたえるしまの おだいを 1つ クリア",
                "どの いろが いちばん おおいかな？ おまつりの きろくを つけよう。",
            ),
            Self::Camera => (
                "おもいで カメラ",
                "どうぐとデータのしまの おだいを 1つ クリア",
                "きょうの ぼうけんを、しゃしんに のこそう。",
            ),
            Self::Lighthouse => (
                "みまもり とうだい",
                "まもりのしまの おだいを 1つ クリア",
                "うみの くらい みちも、とうだいが てらして くれるよ。",
            ),
            Self::Maker => (
                "ゲームの つくえ",
                "じぶんで つくった コースや しわけを クリア",
                "たからばこを ひとつ うごかすだけで、あたらしい ゲームの できあがり。",
            ),
            Self::Key => (
                "ほしの カギ",
                "はじめての たからばこを あける",
                "ピコと さいしょに みつけた、ほしじるしの カギ。",
            ),
            Self::Compass => (
                "ピコの コンパス",
                "ブロックのしまの おだいを 3つ クリア",
                "はりが さす ほうを みて、ピコに むきを おしえよう。",
            ),
            Self::Shell => (
                "うみいろの かいがら",
                "ゲームを つくる ところの たからさがしを クリア",
                "かいがらの なかに、うみいろの たまが かくれて いたよ。",
            ),
            Self::Cargo => (
                "ふねの たからばこ",
                "みなとの にもつの しわけを クリア",
                "ふねが はこんで きた、みどりの ひもの ついた はこ。なかみは なんだろう？",
            ),
            Self::Medal => (
                "たいようの メダル",
                "ひとつの レベルで 12こ クリア",
                "12の ミッションを クリアした ぼうけんかの しるし。",
            ),
            Self::Lantern => (
                "しまめぐり ランタン",
                "3つの しまの おだいを 1つずつ クリア",
                "みっつの しまを めぐったら、むらさきの いしが ひかりだしたよ。",
            ),
            Self::Shortcut => (
                "3つの みちしるべ",
                "カギの こみちを 3ブロックいないで クリア",
                "おなじ むきを ひとつに まとめたら、ピコの みちが すっきり したね。",
            ),
            Self::SwiftShip => (
                "はやての ふね",
                "みなとの うでだめしで 6つの はこを いっかいずつで とどける",
                "ぜんぶの はこが とどいたら、あおい ふねが おいわいに やってきたよ。",
            ),
            Self::TwinKeys => (
                "ふたつの ひみつの カギ",
                "2つの わかれみちを おなじ めいれいで クリア",
                "みどりと あかの カギは、ちがう みちに かくれて いたよ。",
            ),
            Self::MakerKit => (
                "ひらめきの どうぐばこ",
                "ゲームの みちや ルールを かえて、じぶんで クリア",
                "つぎは どんな みちや ルールに する？ どうぐは ばっちり そろっているよ。",
            ),
            Self::ExplorerFlag => (
                "しまの ぼうけんばた",
                "どこかの しまで レベル3か4を 12こ クリア",
                "むずかしい おだいを 12こ クリア！ しまの ぼうけんばたを かざろう。",
            ),
            Self::GrandPrize => (
                "ぼうけんの ほし",
                "ほかの 17この たからものを あつめる",
                "たからずかんが かんせい！ きみと ピコの ぼうけんを、ほしが ずっと おぼえているよ。",
            ),
        }
    }

    fn voice(self) -> VoiceCue {
        VoiceCue::Indexed("rewards.item", self as u8)
    }

    fn progress_rewards(progress: &Progress) -> Vec<Self> {
        let mut earned = Vec::new();
        for (domain, card) in ISLAND_CARDS {
            if progress.iter().any(|stage| stage.0 == domain) {
                earned.push(card);
            }
        }
        if earned.len() >= 3 {
            earned.push(Self::Lantern);
        }
        if progress
            .iter()
            .filter(|stage| stage.0 == Domain::ScratchLesson)
            .take(3)
            .count()
            == 3
        {
            earned.push(Self::Compass);
        }
        let completed_levels = Domain::ALL
            .into_iter()
            .flat_map(|domain| (1..=LEVELS).map(move |level| (domain, level)))
            .filter(|&(domain, level)| level_clears(progress, domain, level) == usize::from(STEPS))
            .map(|(_, level)| level)
            .max()
            .unwrap_or(0);
        if completed_levels > 0 {
            earned.push(Self::Medal);
        }
        if completed_levels >= 3 {
            earned.push(Self::ExplorerFlag);
        }
        earned
    }
}

const ISLAND_CARDS: [(Domain, Reward); 5] = [
    (Domain::ScratchLesson, Reward::Blocks),
    (Domain::ComputationalThinking, Reward::Maze),
    (Domain::InfoDesign, Reward::Festival),
    (Domain::DeviceAndData, Reward::Camera),
    (Domain::MoralAndSecurity, Reward::Lighthouse),
];

#[derive(Clone, Copy)]
pub(crate) enum RewardDestination {
    Intro,
    Lesson(Stage),
    Workshop(WorkshopRoute),
}

#[derive(Clone, Copy)]
struct RewardGoal {
    reward: Reward,
    destination: RewardDestination,
    remaining: Option<usize>,
}

impl RewardGoal {
    fn for_reward(reward: Reward, progress: &Progress) -> Option<Self> {
        use Reward::*;
        use RewardDestination::{Intro, Lesson, Workshop};
        use WorkshopRoute as Route;
        let mut remaining = None;
        let destination = match reward {
            Key | Maker => Intro,
            Shell => Workshop(Route::Treasure),
            Cargo => Workshop(Route::Harbor),
            Shortcut => Workshop(Route::ShortTreasure),
            SwiftShip => Workshop(Route::HarborChallenge),
            TwinKeys => Workshop(Route::Forks),
            MakerKit => Workshop(Route::TreasureEditor),
            GrandPrize => return None,
            Compass => {
                let cleared = progress
                    .iter()
                    .filter(|stage| stage.0 == Domain::ScratchLesson)
                    .count();
                remaining = steps_left(3, cleared);
                Lesson(first_uncleared(progress, Domain::ScratchLesson)?)
            }
            Lantern => {
                let mut missing = Domain::ALL
                    .into_iter()
                    .filter(|domain| !progress.iter().any(|stage| stage.0 == *domain));
                let next = missing.next()?;
                let cleared = Domain::ALL.len() - (missing.count() + 1);
                remaining = steps_left(3, cleared);
                Lesson(Stage(next, 1, 1))
            }
            Medal | ExplorerFlag => {
                let first_level = if reward == ExplorerFlag { 3 } else { 1 };
                let (stage, cleared) = closest_unfinished_level(progress, first_level)?;
                remaining = steps_left(usize::from(STEPS), cleared);
                Lesson(stage)
            }
            _ => {
                let (domain, _) = ISLAND_CARDS.into_iter().find(|(_, card)| *card == reward)?;
                Lesson(first_uncleared(progress, domain)?)
            }
        };
        Some(Self {
            reward,
            destination,
            remaining,
        })
    }
}

fn first_uncleared(progress: &Progress, domain: Domain) -> Option<Stage> {
    std::iter::successors(Some(Stage(domain, 1, 1)), |stage| stage.next())
        .find(|stage| !progress.contains(stage))
}

fn steps_left(total: usize, cleared: usize) -> Option<usize> {
    (cleared > 0 && cleared < total).then(|| total - cleared)
}

fn closest_unfinished_level(progress: &Progress, from_level: u8) -> Option<(Stage, usize)> {
    Domain::ALL
        .into_iter()
        .flat_map(|domain| (from_level..=LEVELS).map(move |level| (domain, level)))
        .filter_map(|(domain, level)| {
            let stage = (1..=STEPS)
                .map(|step| Stage(domain, level, step))
                .find(|stage| !progress.contains(stage))?;
            Some((stage, level_clears(progress, domain, level)))
        })
        .min_by_key(|&(_, count)| usize::from(STEPS) - count)
}

struct AlbumArt {
    cards: TextureHandle,
    items: TextureHandle,
    challenges: TextureHandle,
}

impl AlbumArt {
    fn new(ctx: &egui::Context) -> Self {
        Self {
            cards: crate::decode_texture(
                ctx,
                "reward_cards",
                include_bytes!("../../../assets/images/reward_cards.jpg"),
                false,
            ),
            items: crate::decode_texture(
                ctx,
                "reward_items",
                include_bytes!("../../../assets/images/reward_items.png"),
                false,
            ),
            challenges: crate::decode_texture(
                ctx,
                "reward_challenges",
                include_bytes!("../../../assets/images/reward_challenges.png"),
                false,
            ),
        }
    }

    fn image(&self, reward: Reward, size: f32) -> egui::Image<'_> {
        let (texture, index) = match reward.tab() {
            AlbumTab::Cards => (&self.cards, reward as usize),
            AlbumTab::Items => (&self.items, reward as usize - Reward::Key as usize),
            AlbumTab::Challenges => (
                &self.challenges,
                reward as usize - Reward::Shortcut as usize,
            ),
        };
        let cell = vec2(1.0 / 3.0, 1.0 / 2.0);
        let start = pos2((index % 3) as f32 * cell.x, (index / 3) as f32 * cell.y);
        let uv = Rect::from_min_size(start, cell).shrink(0.0015);
        egui::Image::new(texture)
            .uv(uv)
            .fit_to_exact_size(Vec2::splat(size))
            .maintain_aspect_ratio(false)
            .corner_radius(10.0)
    }
}

#[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
enum AlbumTab {
    #[default]
    Cards,
    Items,
    Challenges,
}

impl AlbumTab {
    const ALL: [Self; 3] = [Self::Cards, Self::Items, Self::Challenges];

    fn label(self) -> &'static str {
        match self {
            Self::Cards => "カード",
            Self::Items => "アイテム",
            Self::Challenges => "うでだめし",
        }
    }
}

pub struct TreasureAlbum {
    found: BTreeSet<Reward>,
    latest: Vec<Reward>,
    selected: Option<Reward>,
    tab: AlbumTab,
    art: Option<AlbumArt>,
}

impl TreasureAlbum {
    pub fn load(progress: &Progress, chest_opened: bool, course_made: bool) -> Self {
        let mut album = Self {
            found: crate::storage::read(SAVE_KEY).unwrap_or_default(),
            latest: Vec::new(),
            selected: None,
            tab: AlbumTab::default(),
            art: None,
        };
        album.award_from_progress(progress);
        album.award(
            chest_opened
                .then_some(Reward::Key)
                .into_iter()
                .chain(course_made.then_some(Reward::Maker)),
        );
        album.dismiss();
        album.tab = if album.found.contains(&Reward::Key)
            && !album
                .found
                .iter()
                .any(|reward| reward.tab() == AlbumTab::Cards)
        {
            AlbumTab::Items
        } else {
            AlbumTab::Cards
        };
        album
    }

    pub fn award_from_progress(&mut self, progress: &Progress) {
        self.award(Reward::progress_rewards(progress));
    }

    pub fn award(&mut self, rewards: impl IntoIterator<Item = Reward>) {
        let mut earned = Vec::new();
        if let Some(saved) = crate::storage::read::<BTreeSet<Reward>>(SAVE_KEY) {
            self.found.extend(saved);
        }
        for reward in rewards {
            if self.found.insert(reward) {
                earned.push(reward);
            }
        }
        if Reward::ALL
            .iter()
            .filter(|&&reward| reward != Reward::GrandPrize)
            .all(|reward| self.found.contains(reward))
            && self.found.insert(Reward::GrandPrize)
        {
            earned.push(Reward::GrandPrize);
        }
        if !earned.is_empty() {
            crate::storage::write(SAVE_KEY, &self.found);
            self.latest = earned;
        }
    }

    pub fn map_count(&self) -> String {
        format!("{} / {}", self.found.len(), Reward::ALL.len())
    }

    pub fn dismiss(&mut self) {
        self.latest.clear();
    }

    pub fn open(&mut self, from_award: bool) {
        self.selected = None;
        if from_award && let Some(reward) = self.featured_reward() {
            self.tab = reward.tab();
            if self.latest.len() == 1 || reward == Reward::GrandPrize {
                self.selected = Some(reward);
            }
        }
        self.dismiss();
    }

    fn featured_reward(&self) -> Option<Reward> {
        if self.latest.contains(&Reward::GrandPrize) {
            return Some(Reward::GrandPrize);
        }
        self.latest
            .iter()
            .copied()
            .find(|reward| reward.tab() == AlbumTab::Challenges)
            .or_else(|| self.latest.first().copied())
    }

    fn next_goal(&self, progress: &Progress) -> Option<RewardGoal> {
        let goal = |reward| {
            (!self.found.contains(&reward))
                .then(|| RewardGoal::for_reward(reward, progress))
                .flatten()
        };
        if let Some(nearby) = [
            Reward::Compass,
            Reward::Lantern,
            Reward::Medal,
            Reward::ExplorerFlag,
        ]
        .into_iter()
        .filter_map(goal)
        .filter(|goal| goal.remaining.is_some_and(|count| count <= 2))
        .min_by_key(|goal| goal.remaining)
        {
            return Some(nearby);
        }
        [
            Reward::Key,
            Reward::Blocks,
            Reward::Maker,
            Reward::Cargo,
            Reward::Maze,
            Reward::Festival,
            Reward::Camera,
            Reward::Lighthouse,
            Reward::Shell,
            Reward::Shortcut,
            Reward::SwiftShip,
            Reward::TwinKeys,
            Reward::MakerKit,
            Reward::Compass,
            Reward::Lantern,
            Reward::Medal,
            Reward::ExplorerFlag,
        ]
        .into_iter()
        .find_map(goal)
    }

    pub fn award_banner(&mut self, ui: &mut Ui) -> bool {
        let Some(reward) = self.featured_reward() else {
            return false;
        };
        let art = self.art.get_or_insert_with(|| AlbumArt::new(ui.ctx()));
        let message = if reward == Reward::GrandPrize {
            "たからずかん かんせい！".to_owned()
        } else if self.latest.len() == 1 {
            format!("{}を ゲット！", reward.description().0)
        } else {
            format!("たからものを {}つ ゲット！", self.latest.len())
        };
        ui.add_space(4.0);
        let (opened, dismissed) = ui
            .horizontal(|ui| {
                let button = egui::Button::image_and_text(
                    art.image(reward, 32.0),
                    RichText::new(format!("{message}\nずかんで みる ▶"))
                        .strong()
                        .size(13.0)
                        .color(INK),
                )
                .wrap()
                .fill(GOLD)
                .corner_radius(9.0)
                .min_size(vec2(44.0, 44.0));
                let width = (ui.available_width() - 54.0).clamp(44.0, 350.0);
                let opened = ui.add_sized(vec2(width, 44.0), button).clicked();
                let dismissed = ui
                    .add(egui::Button::new("×").min_size(Vec2::splat(44.0)))
                    .on_hover_text("おしらせを とじる")
                    .clicked();
                (opened, dismissed)
            })
            .inner;
        if dismissed {
            self.dismiss();
        }
        opened
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        voice: &mut VoicePlayer,
        progress: &Progress,
    ) -> Option<RewardDestination> {
        let next = self.next_goal(progress);
        let art = self.art.get_or_insert_with(|| AlbumArt::new(ctx));
        let mut opened = None;
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("treasure_album", self.selected, self.tab))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let width = ui.available_width().min(980.0);
                    ui.vertical_centered(|ui| {
                        ui.allocate_ui_with_layout(
                            vec2(width, 0.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_width(width);
                                if let Some(reward) = self.selected {
                                    if show_detail(ui, art, reward, voice) {
                                        self.selected = None;
                                    }
                                    return;
                                }
                                let cue = VoiceCue::Guide("rewards.album");
                                voice.guide(cue);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new("たからずかん")
                                            .size(32.0)
                                            .strong()
                                            .color(INK_GOLD),
                                    );
                                    voice_button(ui, voice, cue, "▶ きく");
                                });
                                ui.add(
                                    egui::ProgressBar::new(
                                        self.found.len() as f32 / Reward::ALL.len() as f32,
                                    )
                                    .desired_width(ui.available_width().min(360.0))
                                    .desired_height(24.0)
                                    .fill(Color32::from_rgb(227, 171, 75))
                                    .text(format!(
                                        "{} / {} みつけた",
                                        self.found.len(),
                                        Reward::ALL.len()
                                    )),
                                );
                                if let Some(goal) = next {
                                    let name = goal.reward.description().0;
                                    let label = if let Some(count) = goal.remaining {
                                        format!("あと {count}つで「{name}」")
                                    } else {
                                        format!("つぎは「{name}」")
                                    };
                                    card_frame().inner_margin(egui::Margin::same(9)).show(
                                        ui,
                                        |ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new(label).strong().color(INK_GOLD),
                                                );
                                                if pill_button(ui, "みつけに いく ▶", GOLD)
                                                    .clicked()
                                                {
                                                    opened = Some(goal.destination);
                                                }
                                            });
                                        },
                                    );
                                } else if self.found.contains(&Reward::GrandPrize) {
                                    ui.label(
                                        RichText::new("たからずかん かんせい！")
                                            .strong()
                                            .color(INK_GOLD),
                                    );
                                }
                                ui.horizontal_wrapped(|ui| {
                                    for tab in AlbumTab::ALL {
                                        let count = self
                                            .found
                                            .iter()
                                            .filter(|reward| reward.tab() == tab)
                                            .count();
                                        if ui
                                            .add(
                                                egui::Button::new(format!(
                                                    "{}  {count} / 6",
                                                    tab.label()
                                                ))
                                                .selected(self.tab == tab)
                                                .min_size(Vec2::splat(44.0)),
                                            )
                                            .clicked()
                                        {
                                            self.tab = tab;
                                        }
                                    }
                                });
                                let columns = if width >= 580.0 {
                                    3
                                } else if width >= 265.0 {
                                    2
                                } else {
                                    1
                                };
                                let start = self.tab as usize * 6;
                                for row in Reward::ALL[start..start + 6].chunks(columns) {
                                    ui.columns(columns, |cols| {
                                        for (&reward, col) in row.iter().zip(cols) {
                                            let found = self.found.contains(&reward);
                                            let tile_goal = if found {
                                                None
                                            } else {
                                                RewardGoal::for_reward(reward, progress)
                                            };
                                            if album_tile(
                                                col,
                                                art,
                                                reward,
                                                found,
                                                tile_goal.is_some(),
                                            ) {
                                                if found {
                                                    self.selected = Some(reward);
                                                } else if let Some(goal) = tile_goal {
                                                    opened = Some(goal.destination);
                                                }
                                            }
                                        }
                                    });
                                }
                            },
                        );
                    });
                });
        });
        opened
    }
}

fn album_tile(ui: &mut Ui, art: &AlbumArt, reward: Reward, found: bool, linked: bool) -> bool {
    let width = ui.available_width();
    let (name, hint, _) = reward.description();
    card_frame()
        .inner_margin(egui::Margin::same(9))
        .show(ui, |ui| {
            ui.set_min_width((width - 20.0).max(0.0));
            let size = ui.available_width().min(220.0);
            ui.vertical_centered(|ui| {
                if found {
                    let pressed = ui
                        .add(art.image(reward, size).sense(egui::Sense::click()))
                        .on_hover_text(name)
                        .clicked();
                    let named = ui
                        .add(
                            egui::Button::new(RichText::new(name).strong().color(INK_GOLD))
                                .wrap()
                                .min_size(vec2(44.0, 44.0)),
                        )
                        .clicked();
                    pressed || named
                } else {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 10.0, PLACEHOLDER);
                    ui.painter().circle_filled(rect.center(), size * 0.24, GOLD);
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "？",
                        egui::FontId::proportional(size * 0.34),
                        INK_GOLD,
                    );
                    ui.add(egui::Label::new(RichText::new(hint).color(MUTED)).wrap());
                    linked
                        && ui
                            .add(egui::Button::new("あそびに いく ▶").min_size(vec2(44.0, 44.0)))
                            .clicked()
                }
            })
            .inner
        })
        .inner
}

fn show_detail(ui: &mut Ui, art: &AlbumArt, reward: Reward, voice: &mut VoicePlayer) -> bool {
    let back = ui
        .add(egui::Button::new("← ずかんの いちらん").min_size(Vec2::splat(44.0)))
        .clicked();
    let (name, hint, story) = reward.description();
    let cue = reward.voice();
    voice.guide(cue);
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.heading(RichText::new(name).color(INK_GOLD).size(29.0).strong());
            let size = ui.available_width().min(330.0);
            egui::Frame::new()
                .fill(PLACEHOLDER)
                .corner_radius(12.0)
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.add(art.image(reward, size - 12.0));
                });
            ui.label(RichText::new(story).size(17.0).strong());
            voice_button(ui, voice, cue, "▶ おはなしを きく");
            ui.colored_label(MUTED, format!("みつけた きっかけ　{hint}"));
        });
    });
    back
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adventure::Stage;

    #[test]
    fn a_goal_one_short_of_a_reward_opens_the_missing_mission() {
        let progress = [
            Stage(Domain::ScratchLesson, 1, 1),
            Stage(Domain::ScratchLesson, 1, 2),
        ]
        .into_iter()
        .collect();
        let album = TreasureAlbum {
            found: [Reward::Key, Reward::Blocks].into_iter().collect(),
            latest: Vec::new(),
            selected: None,
            tab: AlbumTab::default(),
            art: None,
        };
        let goal = album
            .next_goal(&progress)
            .expect("compass is one challenge away");
        assert_eq!(goal.reward, Reward::Compass);
        assert_eq!(goal.remaining, Some(1));
        assert!(matches!(
            goal.destination,
            RewardDestination::Lesson(Stage(Domain::ScratchLesson, 1, 3))
        ));
    }

    #[test]
    fn rewards_use_distinct_islands_and_a_complete_level() {
        let mut progress = (1..=3)
            .map(|step| Stage(Domain::ScratchLesson, 1, step))
            .collect::<Progress>();
        assert_eq!(
            Reward::progress_rewards(&progress),
            [Reward::Blocks, Reward::Compass]
        );
        progress.extend([
            Stage(Domain::InfoDesign, 3, 2),
            Stage(Domain::MoralAndSecurity, 1, 1),
        ]);
        let rewards = Reward::progress_rewards(&progress);
        assert!(rewards.contains(&Reward::Lantern));
        assert!(!rewards.contains(&Reward::Medal));
        progress.extend((4..=12).map(|step| Stage(Domain::ScratchLesson, 1, step)));
        assert!(Reward::progress_rewards(&progress).contains(&Reward::Medal));
    }
}
