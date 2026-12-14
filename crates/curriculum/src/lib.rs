use scratch_vm::ScratchVm;
pub mod scratch_missions;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Domain {
    ScratchLesson,
    ComputationalThinking,
    InfoDesign,
    DeviceAndData,
    MoralAndSecurity,
}

impl Domain {
    pub const ALL: [Domain; 5] = [
        Domain::ScratchLesson,
        Domain::ComputationalThinking,
        Domain::InfoDesign,
        Domain::DeviceAndData,
        Domain::MoralAndSecurity,
    ];

    pub fn island_name(&self, hiragana: bool) -> &'static str {
        match (self, hiragana) {
            (Domain::ScratchLesson, true) => "ブロックのしま",
            (Domain::ScratchLesson, false) => "ブロックの島",
            (Domain::ComputationalThinking, true) => "ひらめきのしま",
            (Domain::ComputationalThinking, false) => "ひらめきの島",
            (Domain::InfoDesign, true) => "つたえるしま",
            (Domain::InfoDesign, false) => "つたえる島",
            (Domain::DeviceAndData, true) => "どうぐとデータのしま",
            (Domain::DeviceAndData, false) => "どうぐとデータの島",
            (Domain::MoralAndSecurity, true) => "まもりのしま",
            (Domain::MoralAndSecurity, false) => "まもりの島",
        }
    }

    pub fn domain_name(&self) -> &'static str {
        match self {
            Domain::ScratchLesson => "プログラミングレッスン【Scratch】",
            Domain::ComputationalThinking => "プログラミング的思考",
            Domain::InfoDesign => "情報デザイン",
            Domain::DeviceAndData => "機器操作・データサイエンス",
            Domain::MoralAndSecurity => "情報モラル・セキュリティ",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LessonMeta {
    pub domain: Domain,
    pub level: u8, // 1..=4
    pub step: u8,  // 1..=12
    pub title: &'static str,
}

impl LessonMeta {
    /// ひらがなモード用のやさしい表記を返す
    pub fn display_title(&self, hiragana: bool) -> String {
        if !hiragana {
            return self.title.to_string();
        }
        to_kid_hiragana(self.title)
    }
}

pub fn to_kid_hiragana(s: &str) -> String {
    let mut out = s.to_string();
    let pairs = [
        ("進行方向の変更", "すすむ むきを かえる"),
        (
            "背景、コスチュームの変更",
            "はいけいと コスチュームを かえる",
        ),
        ("くり返しを使った表現", "くりかえしを つかった ひょうげん"),
        ("指定位置への移動", "きめた ばしょへの いどう"),
        ("クローンの作成", "クローンを つくる"),
        ("条件分岐", "じょうけん ぶんき"),
        ("簡易座標", "かんい ざひょう"),
        ("位置指定", "いちしてい"),
        ("位置移動", "いちいどう"),
        ("画像効果の変更", "がぞうこうかを かえる"),
        ("最前面・最背面へ移動", "いちばん まえ・うしろへ いどう"),
        ("送って待つ", "おくって まつ"),
        ("これまでの復習", "これまでの ふくしゅう"),
        ("総復習", "そうふくしゅう"),
        ("復習と応用", "ふくしゅうと おうよう"),
        ("動きの分解", "うごきの ぶんかい"),
        ("順次処理", "じゅんじ しょり"),
        ("終点まで", "ゴールまで"),
        ("座標で移動する", "ざひょうで いどうする"),
        ("回転で移動する", "かいてんで いどうする"),
        ("同期の合図", "どうきの あいず"),
        ("待機の合図", "たいきの あいず"),
        ("拡大と縮小", "かくだいと しゅくしょう"),
        (
            "観察したことを表現する",
            "かんさつしたことを ひょうげんする",
        ),
        ("比べて分類する", "くらべて ぶんるいする"),
        ("表に整理する", "ひょうに せいりする"),
        ("表を見やすく工夫する", "ひょうを みやすく くふうする"),
        ("棒グラフ", "ぼうグラフ"),
        ("折れ線グラフ", "おれせんグラフ"),
        ("情報の伝え方", "じょうほうの つたえかた"),
        ("新聞", "しんぶん"),
        ("招待状", "しょうたいじょう"),
        ("課題解決", "かだいかいけつ"),
        ("情報の概念の理解", "じょうほうって なに？"),
        ("情報機器使用時のマナー", "きかいを つかうときの マナー"),
        ("時間のルールと健康", "じかんの ルールと けんこう"),
        (
            "利用範囲のルールと危険性",
            "つかう はんいの ルールと きけん",
        ),
        ("手紙での", "てがみでの "),
        ("対策", "たいさく"),
        ("肖像権", "しょうぞうけん"),
        ("写真撮影時の注意点", "しゃしんを とるときの ちゅうい"),
        ("他者の尊重", "ほかのひとを だいじにする"),
        ("著作権の概念の理解", "ちょさくけんって なに？"),
        ("個人情報の概念の理解", "こじんじょうほうって なに？"),
        ("現実場面での", "まいにちの "),
        ("正しい情報の発信", "ただしい じょうほうの はっしん"),
        ("正しい情報の選択", "ただしい じょうほうの えらびかた"),
        ("自己防衛", "じぶんを まもる"),
        ("対応", "たいおう"),
        ("電源の入れ方", "でんげんの いれかた"),
        ("操作", "そうさ"),
        ("写真の上手な撮り方", "しゃしんの じょうずな とりかた"),
        ("写真の撮り方の工夫", "しゃしんの とりかたの くふう"),
        ("図形描画", "おえかき"),
        ("使い方", "つかいかた"),
        ("図形をかく", "かたちを かく"),
        ("変形する", "かたちを かえる"),
        ("図に文字を入れる", "えに もじを いれる"),
        ("作品を完成する", "さくひんを かんせいする"),
        ("変数", "へんすう"),
        ("乱数", "らんすう"),
        ("演算", "けいさん"),
        ("座標", "ざひょう"),
        ("情報", "じょうほう"),
        ("復習", "ふくしゅう"),
        ("応用", "おうよう"),
        ("活用", "かつよう"),
        ("特徴", "とくちょう"),
        ("問題点", "もんだいてん"),
    ];
    for (from, to) in pairs {
        out = out.replace(from, to);
    }
    out
}

/// 5領域 × 4レベル × 12ステップ。
pub fn all_lessons() -> Vec<LessonMeta> {
    let mut lessons = Vec::with_capacity(240);
    for domain in Domain::ALL {
        for level in 1..=4 {
            for step in 1..=12 {
                lessons.push(LessonMeta {
                    domain,
                    level,
                    step,
                    title: lesson_title(domain, level, step),
                });
            }
        }
    }
    lessons
}

fn lesson_title(domain: Domain, level: u8, step: u8) -> &'static str {
    if domain == Domain::ScratchLesson {
        if let Some(title) = scratch_missions::advanced_title(level, step) {
            return title;
        }
    }
    let index = usize::from(step - 1);
    match domain {
        Domain::ScratchLesson => [
            "むきを かえて うごく",
            "はいけいと コスチューム",
            "くりかえして うごく",
            "ざひょうの ゴール",
            "ピコの クローン",
            "あいさつして うごく",
            "ゴールで あいさつ",
            "ペンで 線を かく",
            "まがって 線を かく",
            "森で クローンと あいさつ",
            "くりかえして 長い 線",
            "森の ゴールで あいさつ",
        ][index],
        Domain::ComputationalThinking => [
            [
                "最初の いっぽ",
                "カギを とって ゴール",
                "カギまでの みち",
                "バグを なおす",
                "まがり道を よむ",
                "カギと まがり道",
                "道を つなぐ",
                "かべを よける デバッグ",
                "長い みちじゅん",
                "カギへの 遠まわり",
                "めいれいを ならべかえる",
                "長い みちの デバッグ",
            ],
            [
                "はじめての くりかえし",
                "同じ むきを まとめる",
                "4ブロックで ゴール",
                "まとめ方を ためす",
                "長い コースを 短い 命令に",
                "くりかえしを 組み合わせる",
                "5ブロックで ゴール",
                "余分な 命令を 減らす",
                "折り返しの くりかえし",
                "道の 長さを 数える",
                "6ブロックの めいれい",
                "くりかえしの まとめ",
            ],
            [
                "えだ道の カギ",
                "カギを とって もどる",
                "どの えだ道へ 行く？",
                "とびらの 手前で 確認",
                "ゴールから 道を 考える",
                "えだ道の 往復を まとめる",
                "とびらを 開ける じゅんばん",
                "4ブロックで カギを とる",
                "深い えだ道を 戻る",
                "まぎらわしい 分かれ道",
                "カギと くりかえしの まとめ",
                "とびらの コースを 解く",
            ],
            [
                "はじめての もし",
                "かべを しらべて 曲がる",
                "1つの 命令で 2コース",
                "もしを 2回 つかう",
                "条件を そろえて テスト",
                "別の とびらも 開ける",
                "分かれ道から 合流",
                "同じ 命令を もう一方へ",
                "2つの 長い コース",
                "分かれ道を 見分ける",
                "条件と くりかえし",
                "2コースの 最終テスト",
            ],
        ][usize::from(level - 1)][index],
        Domain::InfoDesign => [
            [
                "くだもの市場の 棒グラフ",
                "港の 乗り物を 分ける",
                "天気を 数える",
                "浜辺の 宝もの",
                "借りられた 本を 比べる",
                "工房の 材料を 分ける",
                "お祭りの アンケート",
                "生き物の すみか",
                "体験したい スポーツ",
                "お昼の 注文を 集計",
                "花の 色を 数える",
                "公園の 遊び方",
            ],
            [
                "1つの 印が 1つの 記録",
                "少ない しゅるいを さがす",
                "絵グラフで くらべる",
                "印の 数を かぞえる",
                "絵グラフを よみとく",
                "なかまの 数を 比べる",
                "2つの なかまの 差",
                "あと いくつで 同じ？",
                "数の 差を つたえる",
                "印を ならべて 差を よむ",
                "絵グラフの くらべ方",
                "絵グラフの まとめ",
            ],
            [
                "図書室の 折れ線",
                "みなとに きた ふね",
                "小鳥の 観察記録",
                "食堂の 数を 線で つなぐ",
                "花だんの 変化",
                "雨の 量の 変化",
                "工房の 折れ線",
                "水そうの 温度",
                "カエルを 見た 数の 変化",
                "来た 人の 数の 変化",
                "ホタルの 変化",
                "風車の 変化",
            ],
            [
                "おまつりの とうひょう",
                "はこに はいった ビーズ",
                "としょしつで かりた 本",
                "いしだたみの タイル",
                "ふたつの みなとの ふね",
                "たねから 芽が 出た",
                "工作の アンケート",
                "どくしょの もくひょう",
                "れんしゅうと シュート",
                "ランプの きょりと 光",
                "貝の はばと 長さ",
                "じゃんけん大会の きろく",
            ],
        ][usize::from(level - 1)][index],
        Domain::DeviceAndData => [
            [
                "パソコンの 電源を 入れる",
                "カメラの つかい方",
                "ピコに カメラを あわせる",
                "カメラを ズームする",
                "ペイント工房の つかい方",
                "線を ひく",
                "色を ぬる",
                "スタンプを つかう",
                "線の 太さを かえる",
                "いろいろな 色で かく",
                "えを なおす",
                "作品を 仕上げる",
            ],
            [
                "ファイルを 分ける",
                "かくちょうしを よむ",
                "フォルダに まとめる",
                "ファイルを 見つけやすく",
                "動画の 場面を ならべる",
                "最初の 場面を えらぶ",
                "まんなかの 場面を つなぐ",
                "さいごまで 再生する",
                "場面の 順を 考える",
                "クリップを つなげる",
                "並べた 動画を 確かめる",
                "動画の まとめ",
            ],
            [
                "測った 数を はんいで 数える",
                "ヒストグラムと 最頻値",
                "よく 出る 数を 見つける",
                "畑の 記録を まとめる",
                "小さい 順に ならべる",
                "真ん中の 記録を さがす",
                "ヒストグラムと 中央値",
                "花だんの 中央値",
                "全体を 足して 平均に",
                "時間の 平均",
                "観測した 数の 平均",
                "ヒストグラムと 平均",
            ],
            [
                "2つの 条件で 集計",
                "組と 場所を 分ける",
                "全体の 数と 割合",
                "同じ 条件で くらべる",
                "全体の 大きさを 確かめる",
                "集計した 割合を よむ",
                "調べた 数が ちがう とき",
                "公平な 比べ方",
                "条件つきの 割合",
                "条件ごとの 集計",
                "根拠を いっしょに 伝える",
                "集計結果を 点検する",
            ],
        ][usize::from(level - 1)][index],
        Domain::MoralAndSecurity => [
            [
                "ともだちの 写真",
                "ゲームの 時間",
                "手紙の ことば",
                "写った 人の 気もち",
                "時間の 約束",
                "ありがとうを 伝える",
                "写真を 見せる 前に",
                "ゲームの 時間と 体",
                "手紙の 言葉を 読みなおす",
                "写真の てがかり",
                "時間を 考える てがかり",
                "気もちを 伝える てがかり",
            ],
            [
                "公開する 情報を えらぶ",
                "見つけた 絵を 使う 前に",
                "動画の ルールを 考える",
                "こじんじょうほうの てがかり",
                "作者の 許可を 確かめる",
                "動画を 見る 条件",
                "名前や 学校を 書く 前に",
                "絵を 使っていい 条件",
                "見る 時間と 場所",
                "公開の 場所で えらぶ",
                "著作権を まもる",
                "タブレットの 使い方を 考える",
            ],
            [
                "あやしい 当選メッセージ",
                "無料アプリの 許可",
                "ネットで 写真を 求められたら",
                "送信元を たしかめる",
                "料金と 許可を たしかめる",
                "個人の 写真を まもる",
                "あやしい リンクへの 対応",
                "アプリを 入れる 前の 相談",
                "こまった ときに 相談する",
                "メッセージの 危険を よむ",
                "アプリの 危険を よむ",
                "写真の 危険を よむ",
            ],
            [
                "公開コメントへの 対応",
                "ウワサの 発信元を 調べる",
                "おすすめの かたより",
                "いじめを 広げない",
                "もとの 発表を たしかめる",
                "異なる 意見を くらべる",
                "SNSの 3つの 場面",
                "投稿する 前の たしかめ方",
                "情報を 広める 前の 判断",
                "相談と 確認の まとめ",
                "情報の 根拠を 見つける",
                "複数の 場面で 安全を まもる",
            ],
        ][usize::from(level - 1)][index],
    }
}

/// Scratchレッスン用ミッション情報（お題・ヒント・クリア判定）
pub struct ScratchMissionStatus {
    pub description: &'static str,
    pub hint: &'static str,
    pub cleared: bool,
}

/// Scratchレッスン用ミッションのクリア判定（レベル1全12ステップ＋レベル2〜4対応）
pub fn check_scratch_mission(level: u8, step: u8, vm: &ScratchVm) -> Option<ScratchMissionStatus> {
    if level > 1 {
        return scratch_missions::status(level, step, vm);
    }
    let sp = vm.sprites.first()?;
    let (description, hint, cleared) = match (level, step) {
        (1, 1) => (
            "ピコの むきを かえて、べつの むきへ うごかそう！",
            "ヒント：「みぎに 90ど まわす」の つぎに「10ぽ うごかす」を つなげてみよう！",
            (sp.direction - 90.0).abs() > 1.0 && (sp.x.abs() + sp.y.abs()) > 5.0,
        ),
        (1, 2) => (
            "はいけい を「もり」にかえて、コスチュームも かえてみよう！",
            "ヒント：「はいけいを『もり』にする」と「つぎの コスチューム」を つなげよう！",
            sp.current_costume != 0 && vm.backdrop == "もり",
        ),
        (1, 3) => (
            "くりかえしを つかって、ピコを 40ぽ いじょう うごかそう！",
            "ヒント：「4かい くりかえす」ブロックを つなげて スタートをおそう！",
            sp.x.hypot(sp.y) >= 39.0 && vm.executed_steps >= 4,
        ),
        (1, 4) => (
            "ピコを x:100, y:50 の ★ゴール へ いどうさせよう！",
            "ヒント：「x:100, y:50 へいく」ブロックを つなげて スタートをおそう！",
            (sp.x - 100.0).abs() < 5.0 && (sp.y - 50.0).abs() < 5.0,
        ),
        (1, 5) => (
            "ピコの クローン（ぶんしん）を つくって 2ひき いじょうに しよう！",
            "ヒント：「じぶんの クローンをつくる」ブロックを つなげて スタートをおそう！",
            vm.clone_count >= 1,
        ),
        (1, 6) => (
            "ピコに「こんにちは！」と あいさつさせてから うごかそう！",
            "ヒント：「『こんにちは！』という」と「10ぽ うごかす」を つなげよう！",
            sp.speech.is_some() && sp.x.hypot(sp.y) >= 5.0,
        ),
        (1, 7) => (
            "x:100, y:50 へ いどうしてから「こんにちは！」と いおう！",
            "ヒント：「x:100, y:50 へいく」と「『こんにちは！』という」を つなげよう！",
            (sp.x - 100.0).abs() < 5.0 && (sp.y - 50.0).abs() < 5.0 && sp.speech.is_some(),
        ),
        (1, 8) => (
            "ペンをおろして、ピコが うごいた あとに せんを かこう！",
            "ヒント：「ペンをおろす」の あとに「10ぽ うごかす」や「4かい くりかえす」を つなげよう！",
            !vm.pen_strokes.is_empty(),
        ),
        (1, 9) => (
            "ペンをおろして、まがりながら Lじ の せんを かこう！",
            "ヒント：「ペンをおろす」→「4かい くりかえす」→「みぎに90ど」→「4かい くりかえす」を つなげよう！",
            vm.pen_strokes.len() >= 2 && (sp.direction - 90.0).abs() > 1.0,
        ),
        (1, 10) => (
            "もりの はいけいで クローンを つくって「こんにちは！」と いおう！",
            "ヒント：「はいけいを『もり』にする」「じぶんの クローンをつくる」「『こんにちは！』という」を つなげよう！",
            vm.backdrop == "もり" && vm.clone_count >= 1 && sp.speech.is_some(),
        ),
        (1, 11) => (
            "ふくしゅう1：ペンをおろして、くりかえしで 40ぽ いじょう せんを かこう！",
            "ヒント：「ペンをおろす」の あとに「4かい くりかえす」を つなげてみよう！",
            !vm.pen_strokes.is_empty() && sp.x.hypot(sp.y) >= 39.0,
        ),
        (1, 12) => (
            "ふくしゅう2：もりの はいけいで x:100, y:50 へ いき、コスチュームをかえて あいさつしよう！",
            "ヒント：「はいけい」「x:100, y:50」「つぎのコスチューム」「『こんにちは！』」の 4つを つなげよう！",
            vm.backdrop == "もり"
                && (sp.x - 100.0).abs() < 5.0
                && (sp.y - 50.0).abs() < 5.0
                && sp.current_costume != 0
                && sp.speech.is_some(),
        ),
        _ => return None,
    };
    Some(ScratchMissionStatus {
        description,
        hint,
        cleared,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use scratch_ast::{Expr, HatBlock, ProjectDef, Script, Stmt, StmtKind};

    #[test]
    fn test_all_240_lessons_present() {
        let lessons = all_lessons();
        assert_eq!(lessons.len(), 240);
        for domain in Domain::ALL {
            let count = lessons.iter().filter(|l| l.domain == domain).count();
            assert_eq!(count, 48, "Domain {:?} should have 48 lessons", domain);
        }
    }

    #[test]
    fn test_hiragana_conversion_for_kids() {
        assert_eq!(to_kid_hiragana("進行方向の変更"), "すすむ むきを かえる");
        assert_eq!(to_kid_hiragana("条件分岐"), "じょうけん ぶんき");
        assert!(to_kid_hiragana("肖像権(写真撮影時の注意点)").contains("しょうぞうけん"));
        assert!(to_kid_hiragana("著作権の概念の理解").contains("ちょさくけん"));
    }

    fn run_script(body: Vec<Stmt>) -> ScratchVm {
        let mut proj = ProjectDef::default();
        proj.sprites[0].scripts.push(Script {
            hat: HatBlock::WhenFlagClicked,
            body,
        });
        let mut vm = ScratchVm::from_project(&proj);
        vm.start_green_flag();
        for _ in 0..30 {
            vm.step_frame(1.0 / 30.0);
        }
        vm
    }

    #[test]
    fn test_scratch_level1_all_12_steps_scenarios() {
        let solutions: Vec<(u8, Vec<Stmt>)> = vec![
            (
                1,
                vec![
                    Stmt::new("1", StmtKind::TurnRight(Expr::num(90.0))),
                    Stmt::new("2", StmtKind::MoveSteps(Expr::num(10.0))),
                ],
            ),
            (
                2,
                vec![
                    Stmt::new("1", StmtKind::SwitchBackdrop(Expr::text("もり"))),
                    Stmt::new("2", StmtKind::NextCostume),
                ],
            ),
            (
                3,
                vec![Stmt::new(
                    "1",
                    StmtKind::Repeat {
                        times: Expr::num(4.0),
                        body: vec![Stmt::new("2", StmtKind::MoveSteps(Expr::num(10.0)))],
                    },
                )],
            ),
            (
                4,
                vec![Stmt::new(
                    "1",
                    StmtKind::GoToXY {
                        x: Expr::num(100.0),
                        y: Expr::num(50.0),
                    },
                )],
            ),
            (5, vec![Stmt::new("1", StmtKind::CreateCloneOfSelf)]),
            (
                6,
                vec![
                    Stmt::new(
                        "1",
                        StmtKind::Say {
                            message: Expr::text("こんにちは！"),
                        },
                    ),
                    Stmt::new("2", StmtKind::MoveSteps(Expr::num(10.0))),
                ],
            ),
            (
                7,
                vec![
                    Stmt::new(
                        "1",
                        StmtKind::GoToXY {
                            x: Expr::num(100.0),
                            y: Expr::num(50.0),
                        },
                    ),
                    Stmt::new(
                        "2",
                        StmtKind::Say {
                            message: Expr::text("こんにちは！"),
                        },
                    ),
                ],
            ),
            (
                8,
                vec![
                    Stmt::new("1", StmtKind::PenDown),
                    Stmt::new("2", StmtKind::MoveSteps(Expr::num(20.0))),
                ],
            ),
            (
                9,
                vec![
                    Stmt::new("1", StmtKind::PenDown),
                    Stmt::new("2", StmtKind::MoveSteps(Expr::num(20.0))),
                    Stmt::new("3", StmtKind::TurnRight(Expr::num(90.0))),
                    Stmt::new("4", StmtKind::MoveSteps(Expr::num(20.0))),
                ],
            ),
            (
                10,
                vec![
                    Stmt::new("1", StmtKind::SwitchBackdrop(Expr::text("もり"))),
                    Stmt::new("2", StmtKind::CreateCloneOfSelf),
                    Stmt::new(
                        "3",
                        StmtKind::Say {
                            message: Expr::text("こんにちは！"),
                        },
                    ),
                ],
            ),
            (
                11,
                vec![
                    Stmt::new("1", StmtKind::PenDown),
                    Stmt::new(
                        "2",
                        StmtKind::Repeat {
                            times: Expr::num(4.0),
                            body: vec![Stmt::new("3", StmtKind::MoveSteps(Expr::num(10.0)))],
                        },
                    ),
                ],
            ),
            (
                12,
                vec![
                    Stmt::new("1", StmtKind::SwitchBackdrop(Expr::text("もり"))),
                    Stmt::new(
                        "2",
                        StmtKind::GoToXY {
                            x: Expr::num(100.0),
                            y: Expr::num(50.0),
                        },
                    ),
                    Stmt::new("3", StmtKind::NextCostume),
                    Stmt::new(
                        "4",
                        StmtKind::Say {
                            message: Expr::text("こんにちは！"),
                        },
                    ),
                ],
            ),
        ];

        for (step, body) in solutions {
            // 初期状態では未クリアであること
            let empty_vm = ScratchVm::from_project(&ProjectDef::default());
            let initial = check_scratch_mission(1, step, &empty_vm).unwrap();
            assert!(
                !initial.cleared,
                "Step {step} should not be cleared initially"
            );

            // 正解スクリプト実行後にクリアすること
            let vm = run_script(body);
            let after = check_scratch_mission(1, step, &vm).unwrap();
            assert!(
                after.cleared,
                "Step {step} should be cleared by solution script"
            );
        }
    }
}
