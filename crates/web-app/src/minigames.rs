use crate::audio::{VoiceCue, VoicePlayer};
use crate::theme::{card_frame, draw_pico_guide, pill_button, spoken_choice, voice_button, PicoMood};
use eframe::egui;

/// 4. まもりの島（情報モラル・セキュリティ）：物語・会話・結果ストーリー付き対話型アドベンチャー（全12話）
pub struct MoralSecurityGame {
    level: u8,
    step: u8,
    episode_idx: usize,
    selected_choice: Option<usize>,
    cleared_current_ep: bool,
    review: usize,
    review_wrong: bool,
}

impl Default for MoralSecurityGame {
    fn default() -> Self {
        Self::for_stage(1, 1)
    }
}

struct MoralChoice {
    text: &'static str,
    outcome_story: &'static str,
    is_safe: bool,
}

struct MoralEpisode {
    episode_title: &'static str,
    setting_story: &'static str,
    scene_box_title: &'static str,
    scene_box_body: &'static str,
    question: &'static str,
    choices: [MoralChoice; 3],
    lesson_keyword: &'static str,
    lesson_summary: &'static str,
}

fn episodes_for_level(level: u8) -> &'static [MoralEpisode; 3] {
    match level {
        1 => &MORAL_EP_LV1,
        2 => &MORAL_EP_LV2,
        3 => &MORAL_EP_LV3,
        _ => &MORAL_EP_LV4,
    }
}

const MORAL_EP_LV1: [MoralEpisode; 3] = [
    MoralEpisode {
        episode_title: "第1話：えんそくの たのしい しゃしん",
        setting_story: "きょうは まちにまった えんそく！ ともだちの ユウタくんと こうえんで すべりだいの まえで しゃしんを とったよ。すごく いい えがおが とれたから、みんなに みせたくなったんだ。",
        scene_box_title: "📷 とった しゃしん",
        scene_box_body: "「わあ！いい しゃしんだね！ はやく インターネットに のせて みんなに みせたいな！」",
        question: "あなたなら、この しゃしんを どうする？",
        choices: [
            MoralChoice {
                text: "ユウタくんに きかずに、そのまま すぐ のせる",
                outcome_story: "つぎの日、ユウタくんが『ぼくの かお、かってに のせないでよ…』と かなしそうな かおを したよ。しらない ひとにも しゃしんが みられて しまった！",
                is_safe: false,
            },
            MoralChoice {
                text: "ユウタくんと おうちのひとに きいてからにする",
                outcome_story: "ユウタくんが『きいてくれて ありがとう！おうちのひととも そうだんしようね』と にっこり わらったよ！ みんなが あんしんできたね！",
                is_safe: true,
            },
            MoralChoice {
                text: "ユウタくんの なまえと がっこうめいも かいて のせる",
                outcome_story: "しらない ひとに ユウタくんの なまえや がっこうが ばれて しまった！ とても きけんな ことに なりそうだよ…",
                is_safe: false,
            },
        ],
        lesson_keyword: "しょうぞうけん（肖像権）",
        lesson_summary: "じぶんや ともだちの かおが うつった しゃしんを かってに つかわない・のせない たいせつな ルールだよ！",
    },
    MoralEpisode {
        episode_title: "第2話：たのしすぎる ゲームの じかん",
        setting_story: "おうちのひとと『ゲームは 1にち 30ぷん まで』と やくそくしたよ。でも、あと すこしで ボスを たおせそう！ ちょうど タイマーが ピピピッと なったよ。",
        scene_box_title: "⏰ タイマーが なったよ！",
        scene_box_body: "「もう 30ぷん たったよ！ でも、あと ちょっとで クリアできそうなのに…！」",
        question: "あなたなら、このとき どうする？",
        choices: [
            MoralChoice {
                text: "いったん セーブして やくそくどおり ゲームを おわる",
                outcome_story: "めを やすめて ぐっすり ねむれたよ！ つぎの日、げんき いっぱいで ボスも かんたんに たおせたよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "タイマーを とめて、よなかまで こっそり つづける",
                outcome_story: "つぎの あさ、ねぶそくで めが いたく なっちゃった。がっこうの じゅぎょうも ねむくて たいへんだったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "おうちのひとに『まだ 10ぷんしか やってない』と うそをつく",
                outcome_story: "うそが ばれて おうちのひとが かなしんだよ。つぎから ゲームを つかわせてもらいにくく なっちゃった…",
                is_safe: false,
            },
        ],
        lesson_keyword: "じかんの ルールと けんこう",
        lesson_summary: "きめた じかんを まもることで、めや からだの けんこうと、おうちのひととの しんらいを まもれるよ！",
    },
    MoralEpisode {
        episode_title: "第3話：てがみで つたえる ありがとう",
        setting_story: "えんぴつを かしてくれた ハナちゃんに おれいの てがみを かくよ。でも いそいでいて『えんぴつ かえす。』とだけ かいて わたそうと しているんだ。",
        scene_box_title: "✉ かいた てがみ",
        scene_box_body: "「えんぴつ かえす。」（これだけだと、おこっているように みえるかも…？）",
        question: "ハナちゃんが うれしくなるように、どう かきなおす？",
        choices: [
            MoralChoice {
                text: "『えんぴつ かえす。』のまま わたす",
                outcome_story: "ハナちゃんは『あれ？ わたし なにか おこらせちゃったかな…』と しんぱいに なって しまったよ。",
                is_safe: false,
            },
            MoralChoice {
                text: "『かしてくれて ありがとう！ たすかったよ！』と やさしく かく",
                outcome_story: "ハナちゃんが『どういたしまして！ また いつでも いってね！』と とっても うれしそうに わらったよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "なにも かかずに つくえに おいておく",
                outcome_story: "だれが いつ かえしたのか わからなくて、ハナちゃんが こまって しまったよ。",
                is_safe: false,
            },
        ],
        lesson_keyword: "もじの コミュニケーション",
        lesson_summary: "もじだけだと かおや こえが みえないから、あいてが うれしくなる やさしい ことばを えらぼう！",
    },
];

const MORAL_EP_LV2: [MoralEpisode; 3] = [
    MoralEpisode {
        episode_title: "第1話：ゲームの けいじばんで なかまぼしゅう",
        setting_story: "オンラインの ゲームけいじばんで、いっしょに あそぶ なかまを さがしているよ。すると、しらない ひとから『なまえと がっこうと じゅうしょを おしえて！』と かきこみが あったんだ。",
        scene_box_title: "💬 けいじばんの かきこみ",
        scene_box_body: "しらないひと：「なかよく しようよ！ ほんみょうと がっこうめい、おうちの ばしょ おしえて！」",
        question: "あなたなら、どう へんじする？",
        choices: [
            MoralChoice {
                text: "ほんみょう・がっこう・じゅうしょは ぜったいに かかない",
                outcome_story: "じぶんの こじんじょうほうを しっかり まもれたよ！ ニックネームだけで あんぜんに あそべたね！",
                is_safe: true,
            },
            MoralChoice {
                text: "なかよく なりたいから ぜんぶ おしえてあげる",
                outcome_story: "けいじばんは せかいじゅうの ひとが みられるよ！ わるい ひとに いえの ばしょを しられて とても きけん！",
                is_safe: false,
            },
            MoralChoice {
                text: "がっこうめい だけなら いいかなと おもって かく",
                outcome_story: "がっこうめい だけでも、すんでいる まちが わかって しまうよ。こじんじょうほうは すこしも かかないのが あんぜん！",
                is_safe: false,
            },
        ],
        lesson_keyword: "こじんじょうほうの ほご",
        lesson_summary: "なまえ・がっこう・じゅうしょ・でんわばんごう などの『こじんじょうほう』は ネットに ぜったい かかないよ！",
    },
    MoralEpisode {
        episode_title: "第2話：かっこいい イラストを みつけた！",
        setting_story: "がっこうの はっぴょうようの ポスターを つくっているよ。ネットを みていたら、だれかが かいた すごく かっこいい ドラゴンの イラストを みつけたんだ。",
        scene_box_title: "🖼 ネットで みつけた イラスト",
        scene_box_body: "「わあ！ これ そのまま コピーして『じぶんが かいた』って だしたら ほめられるかも！」",
        question: "この イラスト、どう つかうのが ただしい？",
        choices: [
            MoralChoice {
                text: "かってに コピーして じぶんの さくひんとして だす",
                outcome_story: "いっしょうけんめい かいた さくしゃの ひとが かなしむし、『ちょさくけん』の ルールいはんに なってしまうよ！",
                is_safe: false,
            },
            MoralChoice {
                text: "かってに つかわず、じぶんで かくか つかっていい そざいを さがす",
                outcome_story: "じぶんで がんばって かいた ドラゴンを みんなが『すごいね！』と ほめてくれたよ！ ルールも まもれて ばっちり！",
                is_safe: true,
            },
            MoralChoice {
                text: "いろを すこしだけ かえれば じぶんのものに なる",
                outcome_story: "すこし いろを かえた だけでも、もとの さくひんを かってに つかうのは ルールいはん だよ！",
                is_safe: false,
            },
        ],
        lesson_keyword: "ちょさくけん（著作権）",
        lesson_summary: "ひとが つくった え・おんがく・ぶんしょうには『ちょさくけん』があるよ。かってに つかわないのが ルール！",
    },
    MoralEpisode {
        episode_title: "第3話：タブレットで どうがを みるとき",
        setting_story: "よる、へやの でんきを けして ふとんの なかで タブレットの どうがを みていたら、つぎつぎと おすすめどうがが でてきて とまらなくなっちゃった。",
        scene_box_title: "📱 くらい へやの タブレット",
        scene_box_body: "「もう 1ぽんだけ みたいな… でも めが しょぼしょぼ してきたよ…」",
        question: "めと からだを まもるために、どうする？",
        choices: [
            MoralChoice {
                text: "へやを あかるくして きめた じかんで やめ、めを やすめる",
                outcome_story: "めが つかれずに すんだし、あしたも げんきに おきられるよ！ じぶんの からだを だいじに できたね！",
                is_safe: true,
            },
            MoralChoice {
                text: "くらい まま がめんに かおを ちかづけて みつづける",
                outcome_story: "めが どんどん わるく なって、あたまも いたく なって しまったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "おとを さいだいに して あさまで みる",
                outcome_story: "みみも めも つかれて、かぞくも おきて こまって しまったよ…",
                is_safe: false,
            },
        ],
        lesson_keyword: "どうがしちょうの ルールと けんこう",
        lesson_summary: "あかるい へやで、がめんから 30センチ いじょう はなして、きめた じかんだけ たのしもう！",
    },
];

const MORAL_EP_LV3: [MoralEpisode; 3] = [
    MoralEpisode {
        episode_title: "第1話：あやしい 当選（とうせん）メッセージ",
        setting_story: "スマホで ゲームを していたら、とつぜん ぴかぴか ひかる メッセージが とどいたよ！『おめでとう！ さいしんゲームきが あたったよ！ 5ふんいないに ここを おして！』",
        scene_box_title: "📩 とどいた メッセージ",
        scene_box_body: "「【緊急】最新ゲーム機が当たりました！ 今すぐリンクを押して名前と住所を入力してください → http://xxx-fake...」",
        question: "あなたなら、どう こうどうする？",
        choices: [
            MoralChoice {
                text: "5ふんいないに いそいで リンクを おして じゅうしょを いれる",
                outcome_story: "それは『フィッシングさぎ』の にせサイト だった！ こじんじょうほうを ぬすまれて たいへんな ことに！",
                is_safe: false,
            },
            MoralChoice {
                text: "リンクは ぜったいに おさず、すぐ おうちのひとに みせて そうだんする",
                outcome_story: "おうちのひとが『これは さぎメールだね！ おさないで そうだんしてくれて えらい！』と ほめてくれたよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "ともだちにも あたるように みんなに てんそうする",
                outcome_story: "ともだちまで さぎの わなに まきこんで しまうよ！ あやしい メッセージは ぜったいに ひろめないで！",
                is_safe: false,
            },
        ],
        lesson_keyword: "フィッシングさぎ（詐欺）ぼうし",
        lesson_summary: "『あたった！』『いそいで！』と あおる あやしい リンクは おさずに、かならず おとなに そうだんしよう！",
    },
    MoralEpisode {
        episode_title: "第2話：むりょうゲームの わな？",
        setting_story: "あたらしい ゲームアプリを みつけたよ。『むりょう』と かいてあるけど、よくみると『アプリない かきん あり』と かいてあって、よく しらない かいしゃの アプリみたい。",
        scene_box_title: "📲 アプリストアのがめん",
        scene_box_body: "「むりょうって かいてあるから、おうちのひとに だまって いれちゃおうかな？」",
        question: "アプリを いれるとき、どうするのが あんぜん？",
        choices: [
            MoralChoice {
                text: "おうちのひとに そうだんして、あんぜんな アプリか いっしょに たしかめる",
                outcome_story: "あんぜんな こうしきアプリか かくにんできて、かきんトラブルも ふせげたよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "だまって いれて、ほしい アイテムを どんどん かう",
                outcome_story: "あとで なんまんえんも おかねの せいきゅうが きて、かぞく みんなが たいへん こまって しまったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "おうちのひとの パスワードを こっそり みつけて いれる",
                outcome_story: "パスワードを かってに つかうのは ぜったい ダメ！ かならず そうだんしようね。",
                is_safe: false,
            },
        ],
        lesson_keyword: "アプリインストールと かきんトラブル",
        lesson_summary: "あたらしい アプリを いれるときは、かならず おうちのひとと いっしょに あんぜんを かくにんしよう！",
    },
    MoralEpisode {
        episode_title: "第3話：ネットの ともだちからの おねがい",
        setting_story: "ゲームで なかよく なった ネットの ともだちが『きみの じどりしゃしんを おくって！ ぼくも おくるから』と いってきたよ。でも ほんとうは だれなのか わからないんだ。",
        scene_box_title: "💬 チャットのがめん",
        scene_box_body: "ネットのともだち：「なかよしなんだから、かおの しゃしん おくってよ！ だれにも みせないから！」",
        question: "あなたなら、どうする？",
        choices: [
            MoralChoice {
                text: "なかよしだから じぶんの しゃしんを おくる",
                outcome_story: "ネットの むこうは わるい おとな だったかも しれない！ いちど おくった しゃしんは もう けせないよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "ぜったいに おくらず、すぐ おうちのひとに はなす",
                outcome_story: "じぶんを しっかり まもれたよ！『しゃしんを おくって』と いう ひとには かならず けいかい しようね！",
                is_safe: true,
            },
            MoralChoice {
                text: "せいふくや へやが うつった しゃしんだけ おくる",
                outcome_story: "せいふくや まどの けしきから、がっこうや いえが ばれて しまうことが あるよ！",
                is_safe: false,
            },
        ],
        lesson_keyword: "じどりひがい ぼうし（自己防衛）",
        lesson_summary: "ネットの ひとに じぶんの しゃしんは ぜったいに おくらない！ こまったら すぐ おとなに はなそう！",
    },
];

const MORAL_EP_LV4: [MoralEpisode; 3] = [
    MoralEpisode {
        episode_title: "第1話：SNSの コメントらんで",
        setting_story: "ともだちが じぶんで つくった おりがみの しゃしんを SNSに のせたよ。でも、だれかが『へたくそ！』と らんぼうな コメントを かいているのを みつけたんだ。",
        scene_box_title: "📱 SNSの コメントらん",
        scene_box_body: "だれか：「なにこれ へたくそ！」\nともだちは とても かなしんでいる みたい…",
        question: "あなたなら、どんな コメントを かく？",
        choices: [
            MoralChoice {
                text: "『いろづかいが きれいだね！ すごいよ！』と やさしい ことばを おくる",
                outcome_story: "ともだちが『やさしい コメント ありがとう！ げんきが でたよ！』と えがおに なったよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "わるぐちを かいた ひとに もっと ひどい わるぐちを かきかえす",
                outcome_story: "わるぐちの いいあい（ネットえんじょう）に なって、みんなが いやな きもちに なって しまったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "みんなに あわせて『たしかに へただね』と かく",
                outcome_story: "それは『SNSでの いじめ』に なってしまうよ。がめんの むこうには ほんとうの ひとが いることを わすれないで！",
                is_safe: false,
            },
        ],
        lesson_keyword: "やさしい ことばと ネットいじめぼうし",
        lesson_summary: "SNSでは『あいてが どう おもうか』を かんがえて、やさしい ことばを えらぶ ゆうきを もとう！",
    },
    MoralEpisode {
        episode_title: "第2話：びっくりする ウワサ（フェイクニュース）",
        setting_story: "SNSで『あしたから ぜんこくの がっこうが 1かげつ おやすみに なる！』という とうこうが 1まんかいも シェアされていたよ。ほんとうかな？",
        scene_box_title: "📰 バズっている とうこう",
        scene_box_body: "「【速報】明日から全国の学校が1か月休み決定！ みんなに教えてあげよう！」（いいね 10,000）",
        question: "この じょうほう、どう たしかめる？",
        choices: [
            MoralChoice {
                text: "いいねが おおいから ほんとうだと おもって すぐ シェアする",
                outcome_story: "それは ウソ（フェイクニュース）だった！ ウソを ひろめて ともだちを こまらせて しまったよ…",
                is_safe: false,
            },
            MoralChoice {
                text: "がっこうの おしらせや テレビの ニュースなど、こうしきじょうほうで たしかめる",
                outcome_story: "こうしきじょうほうを みて ウソだと みぬけたよ！ ただしい じょうほうを みきわめる ちからが ついたね！",
                is_safe: true,
            },
            MoralChoice {
                text: "ウソかもしれないけど おもしろいから みんなに おくる",
                outcome_story: "おもしろはんぶんで ウソを ひろめると、おおきな めいわくや トラブルに なってしまうよ！",
                is_safe: false,
            },
        ],
        lesson_keyword: "ただしい じょうほうを みきわめる",
        lesson_summary: "いいねの かずだけで しんじず、『だれが はっしんしたか』『こうしきじょうほうか』を たしかめよう！",
    },
    MoralEpisode {
        episode_title: "第3話：すきな いけん ばかり でてくる SNS",
        setting_story: "まいにち SNSで じぶんが すきな どうぶつ（いぬ）の どうがばかり みていたら、おすすめが いぬの はなし ばかりに なって、『いぬがいちばん！』という いけんしか みえなくなってきたよ。",
        scene_box_title: "🔍 おすすめの しくみ",
        scene_box_body: "SNSの AIが『あなたが すきな じょうほう』ばかりを じどうで えらんで みせているよ。",
        question: "かたよった かんがえに ならないために、どうする？",
        choices: [
            MoralChoice {
                text: "ねこや とり など、いろいろな たちばの いけんや 本も みてみる",
                outcome_story: "いろいろな どうぶつの いいところも しれて、ひろい しやで かんがえられる ように なったよ！",
                is_safe: true,
            },
            MoralChoice {
                text: "じぶんの すきな いけんだけ みて、ほかの いけんは みない",
                outcome_story: "『フィルターバブル』の なかに とじこもって、せまい かんがえかた しか できなく なってしまうよ。",
                is_safe: false,
            },
            MoralChoice {
                text: "おすすめに でてきた じょうほうだけを ぜんぶ しんじる",
                outcome_story: "おすすめは じぶんに あわせて えらばれた いちぶの じょうほう だよ。いろんな じょうほうを くらべよう！",
                is_safe: false,
            },
        ],
        lesson_keyword: "フィルターバブルと エコーチェンバー",
        lesson_summary: "SNSは すきな じょうほうばかり みせる しくみが あるよ。いろいろな いけんや 本も みて バランスよく かんがえよう！",
    },
];

struct Review {
    clue: [&'static str; 3],
    follow_up: [&'static str; 3],
}

const REVIEWS: [[Review; 3]; 4] = [
    [
        Review {
            clue: [
                "ともだちの 顔が 写っている",
                "すべりだいが 赤い",
                "えんそくが たのしかった",
            ],
            follow_up: [
                "写真を 見せる 前に 本人と 確かめる",
                "べつの 人に ひろめてもらう",
                "へんじが なくても のせる",
            ],
        },
        Review {
            clue: [
                "ゲームを やめる 時間を きめていた",
                "ゲームの 音が なった",
                "ゲームに 点数が ある",
            ],
            follow_up: [
                "次は 終わる 時間に アラームを かける",
                "時間の 約束を かくす",
                "おそくまで あそぶ 日を ふやす",
            ],
        },
        Review {
            clue: [
                "文字だけでは 声の 調子が わからない",
                "手紙には 封筒が ある",
                "文字が 大きく 書ける",
            ],
            follow_up: [
                "読みかえして 気もちが つたわる 言葉を 足す",
                "やさしい 言葉を けす",
                "同じ 文を 何度も おくる",
            ],
        },
    ],
    [
        Review {
            clue: [
                "公開の 場所で なまえや 学校を 聞かれた",
                "ゲームに なかまが いる",
                "掲示板に 文字が 多い",
            ],
            follow_up: [
                "学校や 住所を 出さず、こまったら 大人に 相談",
                "別の けいじばんで 学校を 書く",
                "ともだちの 名前なら 書いてよい",
            ],
        },
        Review {
            clue: [
                "別の 人が つくった 絵で、使ってよいか 不明",
                "絵に いろが ついている",
                "画面で 大きく 見える",
            ],
            follow_up: [
                "使える 条件を さがすか、自分で つくる",
                "作者の 名まえを 消す",
                "友だちが 使っていたら 使う",
            ],
        },
        Review {
            clue: [
                "見る 場所や 時間の ルールが ある",
                "どうがの タイトルが 長い",
                "タブレットの 色が 明るい",
            ],
            follow_up: [
                "見る 時間を 決めて、途中で 休けいする",
                "目が つかれても つづける",
                "時間を 知られないように する",
            ],
        },
    ],
    [
        Review {
            clue: [
                "心あたりが なく、リンク先で じょうほうを 求める",
                "メッセージに 絵が ある",
                "画面で 文字を 読める",
            ],
            follow_up: [
                "リンクを 押さず、信頼できる 大人に 見せる",
                "リンクを 開いてから 聞く",
                "友だちに 転送して 試してもらう",
            ],
        },
        Review {
            clue: [
                "無料と あっても、課金や 許可を 求める",
                "アイコンに ゲームの 絵が ある",
                "アプリの 名前が 短い",
            ],
            follow_up: [
                "入れる前に、料金と 何を 許可するかを 大人と 確認",
                "分からない 許可は ぜんぶ OK",
                "無料なら 先に 入れる",
            ],
        },
        Review {
            clue: [
                "会ったことの ない 人が 自分の 写真を 求めた",
                "メッセージが 短い",
                "同じ ゲームが すき",
            ],
            follow_up: [
                "写真を 送らず、やりとりを 大人に 相談する",
                "少し かくした 顔なら 送る",
                "別の アカウントで 写真を 送る",
            ],
        },
    ],
    [
        Review {
            clue: [
                "公開の コメントで だれかを 傷つけようと している",
                "コメントに 返事が ある",
                "何人かが ニックネームを 使う",
            ],
            follow_up: [
                "書き返して 広げず、大人や サービスに 相談する",
                "同じ 言葉で 言い返す",
                "面白い コメントとして 広げる",
            ],
        },
        Review {
            clue: [
                "発信した 人や もとの 情報が 確かめられない",
                "たくさんの 人が 反応した",
                "見出しに 大きな 字が ある",
            ],
            follow_up: [
                "広める 前に、もとの 発表や 日付を 確かめる",
                "いいねが 多ければ すぐ 送る",
                "見出しだけで 本当だと 決める",
            ],
        },
        Review {
            clue: [
                "似た 意見の おすすめばかりが ならんでいる",
                "SNSが カラフルに 見える",
                "投稿が 新しい 順で 出る",
            ],
            follow_up: [
                "別の 立場の 資料を さがして、根拠を くらべる",
                "同じ おすすめを もっと 見る",
                "意見の 数だけで 正しさを 決める",
            ],
        },
    ],
];

impl MoralSecurityGame {
    pub fn for_stage(level: u8, step: u8) -> Self {
        Self {
            level,
            step,
            episode_idx: 0,
            selected_choice: None,
            cleared_current_ep: false,
            review: 0,
            review_wrong: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, level: u8, step: u8, voice: &mut VoicePlayer) -> bool {
        let count = match (self.level, self.step) {
            (1, 1..=6) => 1,
            (4, 7..=12) => 3,
            _ => 2,
        };
        let reviews = match (self.level, self.step) {
            (1, 1..=6) => 0,
            (1..=2, _) => 1,
            _ => 2,
        };
        let all_cleared = self.episode_idx >= count;
        let index = (usize::from(self.step - 1) + self.episode_idx) % 3;
        let story = VoiceCue::Stage("moral.story", self.level, index as u8 + 1);

        let (mood, guide_msg) = if all_cleared {
            (
                PicoMood::Happy,
                "ぜんぶの 場面で、安全な 行動を えらべたよ！",
            )
        } else if self.review_wrong {
            (
                PicoMood::Surprised,
                "場面の きろくを よみなおして、えらんだ 行動と つなげてみよう。",
            )
        } else if self.cleared_current_ep && self.review < reviews {
            (
                PicoMood::Normal,
                "行動を えらんだね。なぜ そうするか、次に 何を するかも かんがえよう。",
            )
        } else if self.cleared_current_ep {
            (
                PicoMood::Happy,
                "〇 よかったね！ たいせつな ルールを おぼえたよ！『つぎのおはなしへ』を おそう！",
            )
        } else if self.selected_choice.is_some() {
            (
                PicoMood::Surprised,
                "うーん、たいへんな ことに なっちゃった！ もういちど べつの こうどうを えらんでみよう！",
            )
        } else {
            (
                PicoMood::Normal,
                "おはなしを よく よんで、『あなたなら どうする？』を えらんでみよう！",
            )
        };

        let cue = if all_cleared {
            VoiceCue::Clear
        } else if self.review_wrong {
            VoiceCue::Guide("moral.retry")
        } else if self.cleared_current_ep && self.review < reviews {
            VoiceCue::Guide(if self.review == 0 { "moral.clue" } else { "moral.followup" })
        } else if self.cleared_current_ep {
            VoiceCue::Stage("moral.summary", self.level, index as u8 + 1)
        } else if self.selected_choice.is_some() {
            VoiceCue::Guide("moral.wrong")
        } else {
            story
        };
        draw_pico_guide(ui, mood, guide_msg, voice, cue);
        ui.add_space(10.0);

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let progress = self.episode_idx as f32 / count as f32;
            ui.horizontal_wrapped(|ui| {
                ui.strong("まもりゲージ：");
                ui.add(
                    egui::ProgressBar::new(progress)
                        .desired_width(240.0)
                        .text(format!("{} / {} わ クリア", self.episode_idx, count)),
                );
            });
            ui.add_space(10.0);

            if all_cleared {
                if pill_button(
                    ui,
                    "もういちど はじめから ちょうせん",
                    egui::Color32::from_rgb(56, 148, 255),
                )
                .clicked()
                {
                    *self = Self::for_stage(level, step);
                }
                return;
            }

            let ep = &episodes_for_level(self.level)[index];
            let review = &REVIEWS[usize::from(self.level - 1)][index];

            // エピソードタイトル＆物語導入
            let title = ep
                .episode_title
                .split_once('：')
                .map_or(ep.episode_title, |(_, name)| name);
            ui.label(
                egui::RichText::new(format!("第{}話  {title}", self.episode_idx + 1))
                    .size(19.0)
                    .strong()
                    .color(egui::Color32::from_rgb(220, 75, 110)),
            );
            ui.add_space(6.0);
            ui.label(egui::RichText::new(ep.setting_story).size(16.0));
            voice_button(ui, voice, story, "おはなしを きく");
            ui.add_space(8.0);

            // 場面再現ボックス（模擬スマホ・手紙・SNS画面）
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(255, 249, 232))
                .stroke(egui::Stroke::new(
                    2.0,
                    egui::Color32::from_rgb(245, 195, 85),
                ))
                .corner_radius(12.0)
                .inner_margin(egui::Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(ep.scene_box_title)
                            .strong()
                            .size(14.0)
                            .color(egui::Color32::from_rgb(180, 110, 0)),
                    );
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(ep.scene_box_body).size(15.5));
                });

            ui.add_space(12.0);
            ui.label(egui::RichText::new(ep.question).size(17.0).strong());
            ui.add_space(8.0);

            // 3つの選択肢
            if !self.cleared_current_ep {
                for (i, choice) in ep.choices.iter().enumerate() {
                    let is_picked_wrong = self.selected_choice == Some(i) && !choice.is_safe;
                    let col = if is_picked_wrong {
                        egui::Color32::from_rgb(210, 95, 95)
                    } else {
                        egui::Color32::from_rgb(76, 138, 245)
                    };
                    let cue = VoiceCue::Stage("moral.choice", self.level, (index * 3 + i + 1) as u8);
                    if spoken_choice(ui, voice, cue, &format!("{}. {}", i + 1, choice.text), col) {
                        self.selected_choice = Some(i);
                        if choice.is_safe {
                            self.cleared_current_ep = true;
                        }
                    }
                    ui.add_space(6.0);
                }
            }

            // 選んだ結果の「その後ストーリー」＆解説カード
            if let Some(picked) = self.selected_choice {
                let ch = &ep.choices[picked];
                ui.add_space(8.0);
                let (bg, border, title_col, head) = if ch.is_safe {
                    (
                        egui::Color32::from_rgb(232, 252, 238),
                        egui::Color32::from_rgb(56, 184, 104),
                        egui::Color32::from_rgb(20, 130, 60),
                        "〇 よかったね！（そのあとの おはなし）",
                    )
                } else {
                    (
                        egui::Color32::from_rgb(255, 236, 236),
                        egui::Color32::from_rgb(230, 85, 85),
                        egui::Color32::from_rgb(190, 40, 40),
                        "× もし そうしたら…（そのあとの おはなし）",
                    )
                };
                egui::Frame::new()
                    .fill(bg)
                    .stroke(egui::Stroke::new(2.0, border))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(head)
                                .strong()
                                .size(15.0)
                                .color(title_col),
                        );
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(ch.outcome_story).size(15.5));
                        if ch.is_safe && self.review < reviews {
                            let (question, answers) = if self.review == 0 {
                                (
                                    "どの てがかりで、どうするか きめた？",
                                    review.clue,
                                )
                            } else {
                                (
                                    "このあと どうすれば、こまったことが ひろがらない？",
                                    review.follow_up,
                                )
                            };
                            ui.strong(question);
                            let shift =
                                (usize::from(self.step) + self.review + self.episode_idx) % 3;
                            let prefix = if self.review == 0 { "moral.clue_choice" } else { "moral.next_choice" };
                            for slot in 0..3 {
                                let choice = (slot + 3 - shift) % 3;
                                let cue = VoiceCue::Stage(prefix, self.level, (index * 3 + choice + 1) as u8);
                                if spoken_choice(
                                    ui,
                                    voice,
                                    cue,
                                    answers[choice],
                                    egui::Color32::from_rgb(129, 61, 104),
                                ) {
                                    self.review_wrong = choice != 0;
                                    if !self.review_wrong {
                                        self.review += 1;
                                    }
                                }
                            }
                        } else if ch.is_safe {
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(format!(
                                    "★ きょうの たいせつな ことば：【{}】",
                                    ep.lesson_keyword
                                ))
                                .strong()
                                .size(15.0)
                                .color(egui::Color32::from_rgb(30, 110, 200)),
                            );
                            ui.label(egui::RichText::new(ep.lesson_summary).size(15.0));
                            ui.add_space(8.0);
                            let next = if self.episode_idx + 1 == count {
                                "おはなしを おえる"
                            } else {
                                "つぎの おはなしへ ▶"
                            };
                            if pill_button(ui, next, egui::Color32::from_rgb(38, 184, 124))
                                .clicked()
                            {
                                self.episode_idx += 1;
                                self.selected_choice = None;
                                self.cleared_current_ep = false;
                                self.review = 0;
                                self.review_wrong = false;
                            }
                        }
                    });
            }
        });
        all_cleared
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_moral_episodes_have_rich_stories_and_exactly_one_safe_choice() {
        for lv in 1..=4 {
            let eps = episodes_for_level(lv);
            assert_eq!(eps.len(), 3);
            for ep in eps {
                assert!(ep.setting_story.chars().count() >= 30);
                assert!(!ep.lesson_keyword.is_empty());
                let safe_count = ep.choices.iter().filter(|c| c.is_safe).count();
                assert_eq!(safe_count, 1, "Episode {} must have exactly 1 safe choice", ep.episode_title);
                for ch in &ep.choices {
                    assert!(ch.outcome_story.chars().count() >= 20);
                }
            }
        }
    }
}
