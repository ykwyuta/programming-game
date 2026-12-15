//! ブロックの 5〜48問目。手順は言わずに お手本だけを見せて、どう組むかを考えるパズル。
//!
//! お手本は、答えのプログラムを動かした結果から作る。採点も結果どうしを比べるので、
//! お手本とおなじ結果になれば、答えと違う組み方でもクリアになる。

use crate::first_puzzles::{FOREST, HELLO};
use scratch_ast::{Expr, HatBlock, ProjectDef, Script, Stmt, StmtKind, Value};
use scratch_vm::{PenStroke, ScratchVm};

pub const INPUT: &str = "入力";
pub const SCORE: &str = "スコア";
pub const LOG: &str = "きろく";

type Point = (f64, f64);

/// ためす入力。1つだけの問題では使わない
const ONE: &[f64] = &[0.0];
const SIGNS: &[f64] = &[2.0, -2.0];
const EDGE: &[f64] = &[3.0, 0.0];
/// 終わらないプログラムを打ち切る命令数
const MAX_STEPS: usize = 4000;
const NEAR: f64 = 1.5;

pub struct Mission {
    pub title: &'static str,
    pub task: &'static str,
    pub hint: &'static str,
    /// 使ってよいブロックの数
    pub limit: usize,
    pub start: Point,
    /// 背景に出す目もりの間隔
    pub grid: f64,
    pub inputs: &'static [f64],
    /// ピコの立つ場所も お手本に入れる
    spots: bool,
    /// スコアの変わる場所に コインを置く
    coins: bool,
    solution: fn() -> Vec<Stmt>,
}

const LINES: Mission = Mission {
    title: "",
    task: "",
    hint: "",
    limit: 0,
    start: (0.0, 0.0),
    grid: 30.0,
    inputs: ONE,
    spots: false,
    coins: false,
    solution: Vec::new,
};
const SPOTS: Mission = Mission {
    spots: true,
    ..LINES
};
const COINS: Mission = Mission {
    coins: true,
    ..LINES
};

fn block(kind: StmtKind) -> Stmt {
    Stmt::new("sample", kind)
}
fn go(steps: f64) -> Stmt {
    block(StmtKind::MoveSteps(Expr::num(steps)))
}
fn right(angle: f64) -> Stmt {
    block(StmtKind::TurnRight(Expr::num(angle)))
}
fn left(angle: f64) -> Stmt {
    block(StmtKind::TurnLeft(Expr::num(angle)))
}
fn jump(x: f64, y: f64) -> Stmt {
    block(StmtKind::GoToXY {
        x: Expr::num(x),
        y: Expr::num(y),
    })
}
fn pen() -> Stmt {
    block(StmtKind::PenDown)
}
fn lift() -> Stmt {
    block(StmtKind::PenUp)
}
fn copy() -> Stmt {
    block(StmtKind::CreateCloneOfSelf)
}
fn hello() -> Stmt {
    block(StmtKind::Say {
        message: Expr::text(HELLO),
    })
}
fn say() -> Stmt {
    block(StmtKind::Say {
        message: Expr::Variable(SCORE.to_owned()),
    })
}
fn add(delta: f64) -> Stmt {
    block(StmtKind::ChangeVariableBy {
        name: SCORE.to_owned(),
        delta: Expr::num(delta),
    })
}
fn log() -> Stmt {
    block(StmtKind::AddToList {
        list: LOG.to_owned(),
        item: Expr::Variable(SCORE.to_owned()),
    })
}
fn repeat(times: f64, body: Vec<Stmt>) -> Stmt {
    block(StmtKind::Repeat {
        times: Expr::num(times),
        body,
    })
}
fn branch(then_body: Vec<Stmt>, else_body: Vec<Stmt>) -> Stmt {
    block(StmtKind::IfElse {
        condition: Expr::Gt(
            Box::new(Expr::Variable(INPUT.to_owned())),
            Box::new(Expr::num(0.0)),
        ),
        then_body,
        else_body,
    })
}

/// レベル1は 5問目から
const FIRST: [Mission; 8] = [
    Mission {
        title: "ピコを 3にん ならべよう",
        task: "うすい しるしの ばしょに、ピコを 3にん ならべよう。",
        hint: "クローンは、つくった ばしょに のこるよ。つくってから うごくと、どうなる？",
        limit: 4,
        start: (-120.0, 0.0),
        grid: 60.0,
        solution: || vec![copy(), go(120.0), copy(), go(120.0)],
        ..SPOTS
    },
    Mission {
        title: "だれが あいさつ する？",
        task: "おてほんを よく みて。あいさつ している ピコと、していない ピコが いるよ。",
        hint: "あいさつ している ときに クローンを つくると、クローンも あいさつ するよ。",
        limit: 5,
        start: (-150.0, 0.0),
        grid: 50.0,
        solution: || vec![copy(), go(150.0), hello(), copy(), go(150.0)],
        ..SPOTS
    },
    Mission {
        title: "めもりで ばしょを さがそう",
        task: "3つの しるしは、どこに ある？ めもりを よんで、ピコを ならべよう。",
        hint: "よこの めもりが x、たての めもりが y。まんなかより した の yは、マイナスだよ。",
        limit: 6,
        grid: 50.0,
        solution: || {
            vec![
                jump(-100.0, 50.0),
                copy(),
                jump(100.0, 50.0),
                copy(),
                jump(0.0, -50.0),
                hello(),
            ]
        },
        ..SPOTS
    },
    Mission {
        title: "かくっと まがる 線",
        task: "ペンを つかって、うすい 線を なぞろう。どこで まがる？",
        hint: "線の ながさは、めもりで かぞえられるよ。ペンは、うごく まえに おろそう。",
        limit: 4,
        start: (-60.0, 60.0),
        solution: || vec![pen(), go(120.0), right(90.0), go(90.0)],
        ..LINES
    },
    Mission {
        title: "かいだんを かこう",
        task: "かいだんの 線を なぞろう。ブロックは 6こまで。おなじ ところは どこかな？",
        hint: "1だん ぶんの うごきを みつけて、くりかえしの なかに いれよう。つぎの だんの まえに、むきは もどっている？",
        limit: 6,
        start: (-80.0, -80.0),
        grid: 40.0,
        solution: || {
            vec![
                pen(),
                repeat(4.0, vec![go(40.0), left(90.0), go(40.0), right(90.0)]),
            ]
        },
        ..LINES
    },
    Mission {
        title: "4つの かどに ピコ",
        task: "4つの かどに、ピコを ならべよう。つかえる ブロックは 4こだけ。",
        hint: "1つの かどで する ことは なに？ それを 4かい くりかえそう。",
        limit: 4,
        start: (-50.0, 50.0),
        grid: 50.0,
        solution: || vec![repeat(4.0, vec![copy(), go(100.0), right(90.0)])],
        ..SPOTS
    },
    Mission {
        title: "おしろの かべ",
        task: "おしろの ギザギザの かべを なぞろう。どこから どこまでが、おなじ かたち？",
        hint: "でこぼこ 1つぶんが、くりかえしの なかみ。おわった ときの むきが、はじめと おなじに なるように しよう。",
        limit: 10,
        start: (-120.0, -20.0),
        grid: 40.0,
        solution: || {
            vec![
                pen(),
                repeat(
                    3.0,
                    vec![
                        go(40.0),
                        left(90.0),
                        go(40.0),
                        right(90.0),
                        go(40.0),
                        right(90.0),
                        go(40.0),
                        left(90.0),
                    ],
                ),
            ]
        },
        ..LINES
    },
    Mission {
        title: "もりに はたを たてよう",
        task: "おてほんと おなじ はたを、もりに たてよう。ブロックは 8こまで。",
        hint: "さきに ぼうを かいて、てっぺんで しかくを くりかえそう。しかくの さいごは、どこに もどる？",
        limit: 8,
        start: (0.0, -80.0),
        grid: 40.0,
        solution: || {
            vec![
                block(StmtKind::SwitchBackdrop(Expr::text(FOREST))),
                pen(),
                left(90.0),
                go(120.0),
                repeat(4.0, vec![right(90.0), go(40.0)]),
                hello(),
            ]
        },
        ..LINES
    },
];

const MISSIONS: [[Mission; 12]; 3] = [
    [
        Mission {
            title: "3つの へんの さんかく",
            task: "さんかくを 4ブロックで かこう。かどで なんど まわると、ぴったり とじる？",
            hint: "かどを ぜんぶ まわると、1しゅうで 360ど。3つの かどで わけると？",
            limit: 4,
            start: (-60.0, -30.0),
            solution: || vec![pen(), repeat(3.0, vec![go(120.0), left(120.0)])],
            ..LINES
        },
        Mission {
            title: "はちの すの かたち",
            task: "はちの すの へやを かこう。へんの かずを かぞえて、まわる かくどを かんがえてね。",
            hint: "360を、へんの かずで わってみよう。",
            limit: 4,
            start: (-30.0, -60.0),
            solution: || vec![pen(), repeat(6.0, vec![go(60.0), left(60.0)])],
            ..LINES
        },
        Mission {
            title: "とがった ほし",
            task: "ひとふでがきで、ほしを かこう。さんかくや ろっかくけいより、ぐるっと まわるよ。",
            hint: "ほしを かくと、からだは 2しゅう まわるんだ。360の 2ばいを、5つの かどで わけよう。",
            limit: 4,
            start: (-80.0, 30.0),
            grid: 40.0,
            solution: || vec![pen(), repeat(5.0, vec![go(160.0), right(144.0)])],
            ..LINES
        },
        Mission {
            title: "やねの ある おうち",
            task: "しかくと さんかくで、おうちを かこう。ブロックは 8こまで。",
            hint: "しかくを かきおわると、はじめの ばしょと むきに もどるよ。やねは、そこから かきはじめよう。",
            limit: 8,
            start: (-40.0, 0.0),
            grid: 40.0,
            solution: || {
                vec![
                    pen(),
                    repeat(4.0, vec![go(80.0), right(90.0)]),
                    left(60.0),
                    go(80.0),
                    right(120.0),
                    go(80.0),
                ]
            },
            ..LINES
        },
        Mission {
            title: "とぎれとぎれの 線",
            task: "とぎれた 線を、5ブロックで かこう。線と すきまの ながさを よく みてね。",
            hint: "すきまを とおる ときは、ペンを あげるよ。線 1つと すきま 1つで、ひとくみ。",
            limit: 5,
            start: (-120.0, 0.0),
            grid: 20.0,
            solution: || {
                vec![repeat(4.0, vec![pen(), go(40.0), lift(), go(20.0)])]
            },
            ..LINES
        },
        Mission {
            title: "はなれた 2つの しかく",
            task: "はなれた しかくを 2つ。ブロックは 7こまで。くりかえしの なかに、くりかえしを いれられるかな？",
            hint: "しかくを 1つ かいて、ペンを あげて となりへ。これを まるごと 2かい くりかえそう。",
            limit: 7,
            start: (-100.0, 40.0),
            grid: 20.0,
            solution: || {
                vec![repeat(
                    2.0,
                    vec![
                        pen(),
                        repeat(4.0, vec![go(80.0), right(90.0)]),
                        lift(),
                        go(120.0),
                    ],
                )]
            },
            ..LINES
        },
        Mission {
            title: "めもりで かく もじ",
            task: "アルファベットの ゼットを かこう。かどの ばしょを、めもりで よみとってね。",
            hint: "さいしょの かどへ いくまでは、ペンを おろさないで。ななめの 線も、つぎの ばしょへ いくだけで かけるよ。",
            limit: 5,
            solution: || {
                vec![
                    jump(-60.0, 60.0),
                    pen(),
                    jump(60.0, 60.0),
                    jump(-60.0, -60.0),
                    jump(60.0, -60.0),
                ]
            },
            ..LINES
        },
        Mission {
            title: "びっくり マーク",
            task: "びっくりマークを かこう。はなれた 線は、どうやって かく？",
            hint: "うえの 線を かいたら、ペンを あげて、したの 線の はじまりへ いこう。",
            limit: 7,
            solution: || {
                vec![
                    jump(0.0, 90.0),
                    pen(),
                    jump(0.0, -30.0),
                    lift(),
                    jump(0.0, -60.0),
                    pen(),
                    jump(0.0, -90.0),
                ]
            },
            ..LINES
        },
        Mission {
            title: "コインを あつめよう",
            task: "コインの うえで、かいてある かずだけ スコアを ふやそう。さいごに スコアを いってね。",
            hint: "うごいて、ふやす。これを コインの かずだけ くりかえそう。スコアを いうのは、ぜんぶ ひろってから。",
            limit: 4,
            start: (-120.0, 0.0),
            solution: || vec![repeat(3.0, vec![go(60.0), add(1.0)]), say()],
            ..COINS
        },
        Mission {
            title: "コインは ぜんぶで いくつ？",
            task: "コインが ふえたよ。かいてある かずも ちがうね。4ブロックで ぜんぶ ひろおう。",
            hint: "となりの コインまで なんぽか、めもりで しらべよう。",
            limit: 4,
            start: (-100.0, 0.0),
            grid: 20.0,
            solution: || vec![repeat(5.0, vec![go(40.0), add(2.0)]), say()],
            ..COINS
        },
        Mission {
            title: "コインと ばくだん",
            task: "マイナスの ばくだんも、とおったら スコアを へらしてね。さいごの スコアは いくつに なる？",
            hint: "コインと ばくだんを ひとくみに して、くりかえそう。へらす ときは、マイナスの かずだよ。",
            limit: 6,
            start: (-120.0, 0.0),
            grid: 40.0,
            solution: || {
                vec![
                    repeat(3.0, vec![go(40.0), add(5.0), go(40.0), add(-2.0)]),
                    say(),
                ]
            },
            ..COINS
        },
        Mission {
            title: "しかくい みちの コイン",
            task: "しかくい みちの コインを、ぜんぶ ひろおう。ブロックは 6こまで。",
            hint: "1つの へんで ひろう コインは 2まい。へんを まわる くりかえしの なかに、コインを ひろう くりかえしを いれよう。",
            limit: 6,
            start: (-80.0, 80.0),
            grid: 40.0,
            solution: || {
                vec![
                    repeat(
                        4.0,
                        vec![repeat(2.0, vec![go(80.0), add(3.0)]), right(90.0)],
                    ),
                    say(),
                ]
            },
            ..COINS
        },
    ],
    [
        Mission {
            title: "みぎと ひだり、どっち？",
            task: "入力が かわると、しるしの ばしょも かわるよ。2つの カードを くらべて、きまりを みつけよう。",
            hint: "入力が 0より おおきい ときと、そうで ない とき。それぞれの いきさきを いれよう。",
            limit: 3,
            inputs: SIGNS,
            solution: || vec![branch(vec![jump(120.0, 0.0)], vec![jump(-120.0, 0.0)])],
            ..SPOTS
        },
        Mission {
            title: "さんかくと しかく",
            task: "入力で かたちが かわるよ。1つの プログラムで、どちらの かたちも かこう。",
            hint: "ペンを おろすのは、どちらも おなじ。もしの 2つの なかみに、べつべつの かたちを いれよう。",
            limit: 8,
            start: (-30.0, -30.0),
            inputs: SIGNS,
            solution: || {
                vec![
                    pen(),
                    branch(
                        vec![repeat(3.0, vec![go(90.0), left(120.0)])],
                        vec![repeat(4.0, vec![go(90.0), left(90.0)])],
                    ),
                ]
            },
            ..LINES
        },
        Mission {
            title: "わかれみち",
            task: "とちゅうまで おなじ みち。6ブロックで、どちらの みちも すすもう。",
            hint: "おなじ ところは、もしの そとに だせるよ。ちがうのは、どこだけ？",
            limit: 6,
            start: (-90.0, 0.0),
            inputs: SIGNS,
            solution: || {
                vec![
                    pen(),
                    go(90.0),
                    branch(vec![left(90.0)], vec![right(90.0)]),
                    go(90.0),
                ]
            },
            ..LINES
        },
        Mission {
            title: "のぼる かいだん、くだる かいだん",
            task: "入力で、のぼったり くだったり。10ブロックで、どちらの かいだんも かこう。",
            hint: "すすむ ながさは どちらも おなじ。くりかえしの なかで、まわる むきだけを もしで えらぼう。",
            limit: 10,
            start: (-60.0, 0.0),
            grid: 40.0,
            inputs: SIGNS,
            solution: || {
                vec![
                    pen(),
                    repeat(
                        3.0,
                        vec![
                            go(40.0),
                            branch(vec![left(90.0)], vec![right(90.0)]),
                            go(40.0),
                            branch(vec![right(90.0)], vec![left(90.0)]),
                        ],
                    ),
                ]
            },
            ..LINES
        },
        Mission {
            title: "きろくの きまりを みつけよう",
            task: "おてほんの きろくには、きまりが あるよ。3ブロックで おなじ きろくを つくろう。",
            hint: "となりの かずとの ちがいは いくつ？ スコアを かえてから、きろくするよ。",
            limit: 3,
            solution: || vec![repeat(4.0, vec![add(2.0), log()])],
            ..LINES
        },
        Mission {
            title: "カウントダウン",
            task: "ロケットの カウントダウンを つくろう。スコアは 0から はじまるよ。どうする？",
            hint: "くりかえしの まえに、スコアを いちどだけ ふやしておこう。きろくと へらすのは、どちらが さき？",
            limit: 4,
            solution: || vec![add(5.0), repeat(5.0, vec![log(), add(-1.0)])],
            ..LINES
        },
        Mission {
            title: "ふえて、へって、また ふえる",
            task: "ふえたり へったりする きろく。かくれた くりかえしを みつけよう。",
            hint: "2つずつ くぎって みよう。ふえる ぶんと、へる ぶんは いくつ？",
            limit: 5,
            solution: || {
                vec![repeat(3.0, vec![add(3.0), log(), add(-1.0), log()])]
            },
            ..LINES
        },
        Mission {
            title: "とちゅうで かわる きまり",
            task: "この きろくは、とちゅうで きまりが かわるよ。どこで かわるかな？",
            hint: "まえの はんぶんと、うしろの はんぶん。くりかえしを 2つ つなげよう。",
            limit: 6,
            solution: || {
                vec![
                    repeat(3.0, vec![add(1.0), log()]),
                    repeat(3.0, vec![add(10.0), log()]),
                ]
            },
            ..LINES
        },
        Mission {
            title: "コインは どっち？",
            task: "入力で、コインの ばしょと かずが かわるよ。どちらでも ぜんぶ ひろって、スコアを いおう。",
            hint: "はんたいへ すすむ ときは、はじめに 180ど まわろう。",
            limit: 9,
            grid: 40.0,
            inputs: SIGNS,
            solution: || {
                vec![
                    branch(
                        vec![repeat(3.0, vec![go(40.0), add(3.0)])],
                        vec![right(180.0), repeat(3.0, vec![go(40.0), add(1.0)])],
                    ),
                    say(),
                ]
            },
            ..COINS
        },
        Mission {
            title: "かわる コインの かず",
            task: "コインの ばしょは おなじ。でも、かいてある かずが ちがうよ。6ブロックで とけるかな？",
            hint: "うごくのは どちらも おなじ。くりかえしの なかで、ふやす かずだけを もしで えらぼう。",
            limit: 6,
            start: (-100.0, 0.0),
            grid: 50.0,
            inputs: SIGNS,
            solution: || {
                vec![
                    repeat(4.0, vec![go(50.0), branch(vec![add(5.0)], vec![add(2.0)])]),
                    say(),
                ]
            },
            ..COINS
        },
        Mission {
            title: "ふえる きろく、へる きろく",
            task: "入力で、きろくの きまりが かわるよ。5ブロックで、どちらも つくろう。",
            hint: "きろくする ところは どちらも おなじ。0から はじめて、さいしょの かずに なるには？",
            limit: 5,
            inputs: SIGNS,
            solution: || {
                vec![repeat(
                    3.0,
                    vec![branch(vec![add(3.0)], vec![add(-2.0)]), log()],
                )]
            },
            ..LINES
        },
        Mission {
            title: "どちらまわりの コイン？",
            task: "コインの みちが、うえと したに わかれたよ。7ブロックで、どちらも ひとまわりしよう。",
            hint: "すすんで、ふやして、まがる。ちがうのは まがる むきだけだよ。",
            limit: 7,
            grid: 40.0,
            inputs: SIGNS,
            solution: || {
                vec![
                    repeat(
                        4.0,
                        vec![
                            go(80.0),
                            add(2.0),
                            branch(vec![left(90.0)], vec![right(90.0)]),
                        ],
                    ),
                    say(),
                ]
            },
            ..COINS
        },
    ],
    [
        Mission {
            title: "やまと たに",
            task: "入力で、やまと たにが いれかわるよ。9ブロックで、どちらも かこう。",
            hint: "やまは、のぼって くだる。たには、その さかさま。どこが おなじで、どこが ちがう？",
            limit: 9,
            start: (-60.0, 0.0),
            inputs: EDGE,
            solution: || {
                vec![
                    pen(),
                    branch(vec![left(60.0)], vec![right(60.0)]),
                    go(120.0),
                    branch(vec![right(120.0)], vec![left(120.0)]),
                    go(120.0),
                ]
            },
            ..LINES
        },
        Mission {
            title: "うえむき、したむき",
            task: "うえむきと したむきの さんかくを、6ブロックで かこう。",
            hint: "さんかくの くりかえしは 1つだけ。なかの まわる むきを、もしで えらぼう。",
            limit: 6,
            start: (-60.0, 0.0),
            inputs: EDGE,
            solution: || {
                vec![
                    pen(),
                    repeat(
                        3.0,
                        vec![go(120.0), branch(vec![left(120.0)], vec![right(120.0)])],
                    ),
                ]
            },
            ..LINES
        },
        Mission {
            title: "はちの すと ほし",
            task: "はちの すと ほしを かきわけよう。へんの かずも、まわる かくども ちがうよ。",
            hint: "はちの すは 1しゅうで 360ど。ほしは 2しゅう まわるよ。",
            limit: 8,
            start: (-60.0, 0.0),
            inputs: EDGE,
            solution: || {
                vec![
                    pen(),
                    branch(
                        vec![repeat(6.0, vec![go(60.0), left(60.0)])],
                        vec![repeat(5.0, vec![go(120.0), right(144.0)])],
                    ),
                ]
            },
            ..LINES
        },
        Mission {
            title: "つながる 線、きれる 線",
            task: "入力で、線が つながったり きれたり。6ブロックで、どちらも かこう。",
            hint: "すきまを とおる まえに、ペンを あげるか どうかを えらぼう。なにも いれない なかみが あっても いいよ。",
            limit: 6,
            start: (-120.0, 0.0),
            grid: 20.0,
            inputs: EDGE,
            solution: || {
                vec![repeat(
                    4.0,
                    vec![
                        pen(),
                        go(40.0),
                        branch(vec![lift()], Vec::new()),
                        go(20.0),
                    ],
                )]
            },
            ..LINES
        },
        Mission {
            title: "はじまりが ちがう きろく",
            task: "ふえかたは おなじなのに、はじまりが ちがうね。5ブロックで、どちらも つくろう。",
            hint: "くりかえしの まえに、スコアを いくつに しておけば いい？",
            limit: 5,
            inputs: EDGE,
            solution: || {
                vec![
                    branch(Vec::new(), vec![add(8.0)]),
                    repeat(4.0, vec![add(2.0), log()]),
                ]
            },
            ..LINES
        },
        Mission {
            title: "ギザギザの きろく",
            task: "2つの きろくを くらべよう。おなじ ところと、ちがう ところは どこ？",
            hint: "2つずつ くぎって みよう。1つめの ふえかたは おなじ。2つめは、ふえる？ へる？",
            limit: 7,
            inputs: EDGE,
            solution: || {
                vec![repeat(
                    3.0,
                    vec![
                        add(5.0),
                        log(),
                        branch(vec![add(-1.0)], vec![add(1.0)]),
                        log(),
                    ],
                )]
            },
            ..LINES
        },
        Mission {
            title: "うえの みち、したの みち",
            task: "コインの みちが、うえと したに あるよ。7ブロックで、どちらも あつめよう。",
            hint: "はじめの ばしょだけを もしで えらべば、あとは おなじ くりかえしで いけるよ。",
            limit: 7,
            start: (-120.0, 0.0),
            inputs: EDGE,
            solution: || {
                vec![
                    branch(vec![jump(-120.0, 60.0)], vec![jump(-120.0, -60.0)]),
                    repeat(4.0, vec![go(60.0), add(3.0)]),
                    say(),
                ]
            },
            ..COINS
        },
        Mission {
            title: "コインか、ばくだんか",
            task: "おなじ ばしょが、コインに なったり ばくだんに なったり。8ブロックで とこう。",
            hint: "1つおきに かわる ところを みつけよう。かわらない コインは、もしの そとで いいよ。",
            limit: 8,
            start: (-120.0, 0.0),
            grid: 40.0,
            inputs: EDGE,
            solution: || {
                vec![
                    repeat(
                        3.0,
                        vec![
                            go(40.0),
                            add(5.0),
                            go(40.0),
                            branch(vec![add(-2.0)], vec![add(1.0)]),
                        ],
                    ),
                    say(),
                ]
            },
            ..COINS
        },
        Mission {
            title: "よこに ならぶ、たてに ならぶ",
            task: "3にんの ピコが、よこや たてに ならぶよ。5ブロックで できるかな？",
            hint: "ならべる くりかえしは、どちらも おなじ。はじめに どちらを むくかだけ、えらぼう。",
            limit: 5,
            start: (-90.0, 90.0),
            inputs: EDGE,
            solution: || {
                vec![
                    branch(Vec::new(), vec![right(90.0)]),
                    repeat(2.0, vec![copy(), go(90.0)]),
                ]
            },
            ..SPOTS
        },
        Mission {
            title: "ピコの かくれんぼ",
            task: "4にんの ピコが、うえと したの どちらかに ならぶよ。6ブロックで ならべよう。",
            hint: "かどごとに、クローンを つくって、すすんで、まがる。まがる むきは どう えらぶ？",
            limit: 6,
            start: (-50.0, 0.0),
            grid: 50.0,
            inputs: EDGE,
            solution: || {
                vec![repeat(
                    4.0,
                    vec![
                        copy(),
                        go(100.0),
                        branch(vec![left(90.0)], vec![right(90.0)]),
                    ],
                )]
            },
            ..SPOTS
        },
        Mission {
            title: "線と コインの しかく",
            task: "しかくい 線を かきながら、コインも ひろおう。ブロックは 9こまで。",
            hint: "1つの へんに、コインは 2まい。くりかえしの なかに、くりかえしと もしを いれるよ。",
            limit: 9,
            start: (-50.0, 0.0),
            grid: 50.0,
            inputs: EDGE,
            solution: || {
                vec![
                    pen(),
                    repeat(
                        4.0,
                        vec![
                            repeat(2.0, vec![go(50.0), add(1.0)]),
                            branch(vec![left(90.0)], vec![right(90.0)]),
                        ],
                    ),
                    say(),
                ]
            },
            ..COINS
        },
        Mission {
            title: "かいだんの だいぼうけん",
            task: "さいごの ちょうせん！ 線、コイン、きろくを、1つの プログラムで ぜんぶ おてほんと おなじに しよう。",
            hint: "まず 線だけ つくろう。できたら、1だんの おわりに スコアと きろくを たそう。",
            limit: 13,
            start: (-60.0, 0.0),
            inputs: EDGE,
            solution: || {
                vec![
                    pen(),
                    repeat(
                        4.0,
                        vec![
                            branch(vec![left(90.0)], vec![right(90.0)]),
                            go(30.0),
                            branch(vec![right(90.0)], vec![left(90.0)]),
                            go(30.0),
                            add(5.0),
                            log(),
                        ],
                    ),
                    say(),
                ]
            },
            ..COINS
        },
    ],
];

pub fn mission(level: u8, step: u8) -> Option<&'static Mission> {
    static FIRST_MISSIONS: [Mission; 8] = FIRST;
    static LATER_MISSIONS: [[Mission; 12]; 3] = MISSIONS;
    if level == 1 {
        return FIRST_MISSIONS.get(usize::from(step.checked_sub(5)?));
    }
    LATER_MISSIONS
        .get(usize::from(level.checked_sub(2)?))?
        .get(usize::from(step.checked_sub(1)?))
}

/// プログラムを動かした けっか
#[derive(Clone, Debug, Default)]
pub struct Picture {
    pub strokes: Vec<PenStroke>,
    /// ピコの いる場所と、あいさつ しているか
    pub spots: Vec<(f64, f64, bool)>,
    /// スコアの変わった場所と、変わった数
    pub coins: Vec<(f64, f64, f64)>,
    pub log: Vec<String>,
    pub speech: Option<String>,
    pub forest: bool,
    endless: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    Perfect,
    TooManyBlocks,
    Endless,
    Backdrop,
    MissingLine,
    ExtraLine,
    Spots,
    Greeting,
    MissingCoin,
    WrongCoin,
    Log,
    Speech,
}

impl Mission {
    pub fn project(&self, blocks: &[Stmt], input: f64) -> ProjectDef {
        let mut project = ProjectDef::default();
        let variables = &mut project.global_vars;
        variables.insert(INPUT.to_owned(), Value::Number(input));
        variables.insert(SCORE.to_owned(), Value::Number(0.0));
        project.lists.insert(LOG.to_owned(), Vec::new());
        let pico = &mut project.sprites[0];
        (pico.x, pico.y) = self.start;
        pico.scripts.push(Script {
            hat: HatBlock::WhenFlagClicked,
            body: blocks.to_vec(),
        });
        project
    }

    pub fn sample(&self, input: f64) -> Picture {
        self.run(&(self.solution)(), input)
    }

    fn run(&self, blocks: &[Stmt], input: f64) -> Picture {
        let mut vm = ScratchVm::from_project(&self.project(blocks, input));
        let mut picture = Picture::default();
        let mut score = 0.0;
        vm.start_green_flag();
        for _ in 0..MAX_STEPS {
            if !vm.is_running() {
                break;
            }
            vm.step_single_instruction();
            let now = vm.global_vars.get(SCORE).map_or(0.0, Value::to_number);
            if self.coins && (now - score).abs() > 0.01 {
                let pico = &vm.sprites[0];
                picture.coins.push((pico.x, pico.y, now - score));
            }
            score = now;
        }
        picture.endless = vm.is_running();
        picture.forest = vm.backdrop == FOREST;
        picture.speech = vm.sprites[0].speech.clone();
        if self.spots {
            picture.spots = vm
                .sprites
                .iter()
                .map(|pico| (pico.x, pico.y, pico.speech.is_some()))
                .collect();
        }
        if let Some(values) = vm.lists.get(LOG) {
            picture.log = values.iter().map(Value::to_string_val).collect();
        }
        picture.strokes = vm.pen_strokes;
        picture
    }

    /// 1つの入力について、お手本と くらべる
    pub fn check(&self, blocks: &[Stmt], input: f64) -> Verdict {
        let goal = self.sample(input);
        let got = self.run(blocks, input);
        if got.endless {
            Verdict::Endless
        } else if goal.forest != got.forest {
            Verdict::Backdrop
        } else if !covers(&got.strokes, &goal.strokes) {
            Verdict::MissingLine
        } else if !covers(&goal.strokes, &got.strokes) {
            Verdict::ExtraLine
        } else if !same_places(&goal.spots, &got.spots) {
            Verdict::Spots
        } else if !goal.spots.iter().all(|spot| {
            got.spots
                .iter()
                .all(|other| !near(spot.0, spot.1, other.0, other.1) || spot.2 == other.2)
        }) {
            Verdict::Greeting
        } else if !goal.coins.iter().all(|&(x, y, _)| {
            got.coins
                .iter()
                .any(|&(other_x, other_y, _)| near(x, y, other_x, other_y))
        }) {
            Verdict::MissingCoin
        } else if !same_coins(&goal.coins, &got.coins) {
            Verdict::WrongCoin
        } else if !goal.log.is_empty() && goal.log != got.log {
            Verdict::Log
        } else if goal.speech.is_some() && goal.speech != got.speech {
            Verdict::Speech
        } else if block_count(blocks) > self.limit {
            Verdict::TooManyBlocks
        } else {
            Verdict::Perfect
        }
    }
}

pub fn block_count(blocks: &[Stmt]) -> usize {
    blocks
        .iter()
        .map(|block| {
            1 + match &block.kind {
                StmtKind::Repeat { body, .. } => block_count(body),
                StmtKind::IfElse {
                    then_body,
                    else_body,
                    ..
                } => block_count(then_body) + block_count(else_body),
                _ => 0,
            }
        })
        .sum()
}

fn near(x: f64, y: f64, other_x: f64, other_y: f64) -> bool {
    (x - other_x).hypot(y - other_y) < NEAR
}

/// かいた順番や分け方が違っても、おなじ線なら おなじとみなす
fn covers(lines: &[PenStroke], wanted: &[PenStroke]) -> bool {
    wanted.iter().all(|stroke| {
        let (dx, dy) = (stroke.x2 - stroke.x1, stroke.y2 - stroke.y1);
        let length = dx.hypot(dy);
        let pieces = (length / 2.0).ceil().max(1.0);
        length < 0.1
            || (0..=pieces as usize).all(|piece| {
                let t = piece as f64 / pieces;
                let point = (stroke.x1 + dx * t, stroke.y1 + dy * t);
                lines.iter().any(|line| distance(line, point) < NEAR)
            })
    })
}

fn distance(line: &PenStroke, (x, y): Point) -> f64 {
    let (dx, dy) = (line.x2 - line.x1, line.y2 - line.y1);
    let square = dx * dx + dy * dy;
    let t = if square < 0.01 {
        0.0
    } else {
        (((x - line.x1) * dx + (y - line.y1) * dy) / square).clamp(0.0, 1.0)
    };
    (x - line.x1 - dx * t).hypot(y - line.y1 - dy * t)
}

fn same_places(goal: &[(f64, f64, bool)], got: &[(f64, f64, bool)]) -> bool {
    let within = |some: &[(f64, f64, bool)], all: &[(f64, f64, bool)]| {
        some.iter()
            .all(|a| all.iter().any(|b| near(a.0, a.1, b.0, b.1)))
    };
    within(goal, got) && within(got, goal)
}

fn same_coins(goal: &[(f64, f64, f64)], got: &[(f64, f64, f64)]) -> bool {
    let mut left = got.to_vec();
    goal.iter().all(|coin| {
        let found = left.iter().position(|other| {
            near(coin.0, coin.1, other.0, other.1) && (coin.2 - other.2).abs() < 0.01
        });
        found.map(|index| left.remove(index)).is_some()
    }) && left.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> impl Iterator<Item = (u8, u8, &'static Mission)> {
        (1..=4).flat_map(|level| {
            (1..=12).filter_map(move |step| Some((level, step, mission(level, step)?)))
        })
    }

    #[test]
    fn every_sample_solves_its_own_puzzle_with_exactly_the_limit() {
        assert_eq!(all().count(), 44);
        for (level, step, mission) in all() {
            let blocks = (mission.solution)();
            assert_eq!(block_count(&blocks), mission.limit, "{level}-{step}");
            for &input in mission.inputs {
                assert_eq!(
                    mission.check(&blocks, input),
                    Verdict::Perfect,
                    "{level}-{step}"
                );
                assert_ne!(mission.check(&[], input), Verdict::Perfect, "{level}-{step}");
            }
        }
    }

    #[test]
    fn samples_fit_on_the_stage() {
        for (level, step, mission) in all() {
            for &input in mission.inputs {
                let picture = mission.sample(input);
                let points = picture
                    .strokes
                    .iter()
                    .flat_map(|s| [(s.x1, s.y1), (s.x2, s.y2)])
                    .chain(picture.spots.iter().map(|spot| (spot.0, spot.1)))
                    .chain(picture.coins.iter().map(|coin| (coin.0, coin.1)));
                for (x, y) in points {
                    assert!(x.abs() <= 200.0 && y.abs() <= 150.0, "{level}-{step}");
                }
            }
        }
    }

    #[test]
    fn puzzles_with_two_inputs_need_both_branches() {
        for (level, step, mission) in all().filter(|(_, _, mission)| mission.inputs.len() > 1) {
            let keep_first = |blocks: &[Stmt]| {
                fn flatten(blocks: &[Stmt]) -> Vec<Stmt> {
                    blocks
                        .iter()
                        .flat_map(|stmt| match &stmt.kind {
                            StmtKind::IfElse { then_body, .. } => flatten(then_body),
                            StmtKind::Repeat { times, body } => vec![block(StmtKind::Repeat {
                                times: times.clone(),
                                body: flatten(body),
                            })],
                            _ => vec![stmt.clone()],
                        })
                        .collect()
                }
                flatten(blocks)
            };
            let one_sided = keep_first(&(mission.solution)());
            assert_eq!(
                mission.check(&one_sided, mission.inputs[0]),
                Verdict::Perfect,
                "{level}-{step}"
            );
            assert_ne!(
                mission.check(&one_sided, mission.inputs[1]),
                Verdict::Perfect,
                "{level}-{step}"
            );
        }
    }

    #[test]
    fn another_way_to_draw_the_same_line_is_accepted_but_long_programs_are_not() {
        let stairs = mission(1, 8).unwrap();
        let split = [pen(), go(60.0), go(60.0), right(90.0), go(90.0)];
        assert_eq!(stairs.check(&split, 0.0), Verdict::TooManyBlocks);
        let jumped = [pen(), jump(60.0, 60.0), jump(60.0, -30.0)];
        assert_eq!(stairs.check(&jumped, 0.0), Verdict::Perfect);
        assert_eq!(
            stairs.check(&[pen(), go(120.0)], 0.0),
            Verdict::MissingLine
        );
        let extra = [pen(), go(150.0), go(-30.0), right(90.0), go(90.0)];
        assert_eq!(stairs.check(&extra, 0.0), Verdict::ExtraLine);
        let coins = mission(2, 9).unwrap();
        let lazy = [go(180.0), add(3.0), say()];
        assert_eq!(coins.check(&lazy, 0.0), Verdict::MissingCoin);
    }
}
