use crate::ScratchMissionStatus;
use scratch_ast::{HatBlock, ProjectDef, Script, Stmt, StmtKind, Value};
use scratch_vm::ScratchVm;

pub const INPUT: &str = "入力";
pub const SCORE: &str = "スコア";
pub const LOG: &str = "きろく";

#[derive(Clone, Copy)]
enum Goal {
    Shape(u8, f64),
    Lines(f64, f64),
    Counter(u8, i32),
    Route(f64),
    Log(u8, i32),
    ReportRoute {
        distance: f64,
        laps: u8,
        low: i32,
        high: i32,
    },
}

#[derive(Clone, Copy)]
struct Mission {
    title: &'static str,
    description: &'static str,
    goal: Goal,
}

const MISSIONS: [[Mission; 12]; 3] = [
    [
        Mission {
            title: "4つの へんで 正方形",
            description: "ペンを おろし、1へん 40ぽの 正方形を くりかえしで かこう。",
            goal: Goal::Shape(4, 40.0),
        },
        Mission {
            title: "3つの へんで 正三角形",
            description: "1へん 60ぽの 正三角形を くりかえしで かこう。1回に 何ど まがる？",
            goal: Goal::Shape(3, 60.0),
        },
        Mission {
            title: "5つの へんで 正五角形",
            description: "1へん 35ぽの 正五角形を かこう。1周で ぜんぶ 360ど まがるよ。",
            goal: Goal::Shape(5, 35.0),
        },
        Mission {
            title: "6つの へんで 正六角形",
            description: "正六角形の 1へんを 30ぽに しよう。へんの 数と まがる 角度を くみあわせてね。",
            goal: Goal::Shape(6, 30.0),
        },
        Mission {
            title: "ペンを 上げて 2本の 線",
            description: "x:0 から x:40 まで、y:0 と y:30 に 1本ずつ 横線を かこう。線の あいだは ペンを 上げてね。",
            goal: Goal::Lines(40.0, 30.0),
        },
        Mission {
            title: "下にも 線を かこう",
            description: "x:0 から x:60 まで、y:0 と y:-40 に 横線を かこう。マイナスの y は 下だよ。",
            goal: Goal::Lines(60.0, -40.0),
        },
        Mission {
            title: "長さと すきまを かえよう",
            description: "x:0 から x:80 まで、y:0 と y:50 に 1本ずつ 横線を かこう。",
            goal: Goal::Lines(80.0, 50.0),
        },
        Mission {
            title: "座標で 2本の 道",
            description: "x:0 から x:100 まで、y:0 と y:-60 に 1本ずつ 横線を かこう。",
            goal: Goal::Lines(100.0, -60.0),
        },
        Mission {
            title: "3回 うごいて 数えよう",
            description: "10ぽ うごいて スコアを 1ずつ ふやすことを 3回。さいごに スコアを 言おう。",
            goal: Goal::Counter(3, 1),
        },
        Mission {
            title: "2てんずつ ふやそう",
            description: "10ぽ うごいて スコアを 2ずつ ふやすことを 4回。さいごに スコアを 言おう。",
            goal: Goal::Counter(4, 2),
        },
        Mission {
            title: "5回分の スコア",
            description: "10ぽ うごいて スコアを 3ずつ ふやすことを 5回。さいごに スコアを 言おう。",
            goal: Goal::Counter(5, 3),
        },
        Mission {
            title: "かけ算に なる くりかえし",
            description: "10ぽ うごいて スコアを 5ずつ ふやすことを 6回。さいごに スコアを 言おう。",
            goal: Goal::Counter(6, 5),
        },
    ],
    [
        Mission {
            title: "もし 入力が 0より 大きければ",
            description: "入力が 0より 大きければ x:60、そうでなければ x:-60 へ。『もし・そうでなければ』で 行き先を えらぼう。",
            goal: Goal::Route(60.0),
        },
        Mission {
            title: "0より 小さい 入力",
            description: "入力が 0より 大きければ x:80、そうでなければ x:-80 へ。ステージの 入力を 見てね。",
            goal: Goal::Route(80.0),
        },
        Mission {
            title: "入力が ちょうど 0",
            description: "入力が 0より 大きければ x:100、そうでなければ x:-100 へ。0は どちらの 道かな？",
            goal: Goal::Route(100.0),
        },
        Mission {
            title: "入力で 行き先を 切りかえる",
            description: "入力が 0より 大きければ x:120、そうでなければ x:-120 へ。",
            goal: Goal::Route(120.0),
        },
        Mission {
            title: "スコアを リストに きろく",
            description: "スコアを 2ずつ ふやし、そのたび きろくに 追加。これを 3回 くりかえし、さいごの スコアを 言おう。",
            goal: Goal::Log(3, 2),
        },
        Mission {
            title: "4回分の スコアの きろく",
            description: "スコアを 3ずつ ふやし、そのたび きろくに 追加。これを 4回 くりかえし、さいごの スコアを 言おう。",
            goal: Goal::Log(4, 3),
        },
        Mission {
            title: "へる スコアも きろく",
            description: "スコアを -2ずつ かえ、そのたび きろくに 追加。これを 4回 くりかえし、さいごの スコアを 言おう。",
            goal: Goal::Log(4, -2),
        },
        Mission {
            title: "5回分の へんかを 残す",
            description: "スコアを 4ずつ ふやし、そのたび きろくに 追加。これを 5回 くりかえし、さいごの スコアを 言おう。",
            goal: Goal::Log(5, 4),
        },
        Mission {
            title: "入力で ふやす 点を えらぶ",
            description: "入力が 正なら x:60、0以下なら x:-60 へ。スコアも 正なら 3ずつ、0以下なら 1ずつ、3回 ふやして きろくしよう。",
            goal: Goal::ReportRoute {
                distance: 60.0,
                laps: 3,
                low: 1,
                high: 3,
            },
        },
        Mission {
            title: "2つの コースの きろく",
            description: "入力が 正なら x:80 へ行き 4点ずつ、0以下なら x:-80 へ行き 2点ずつ。3回 スコアを ふやして きろくしよう。",
            goal: Goal::ReportRoute {
                distance: 80.0,
                laps: 3,
                low: 2,
                high: 4,
            },
        },
        Mission {
            title: "入力で スコアが へる 道",
            description: "入力が 正なら x:100 へ行き 3点ずつ、0以下なら x:-100 へ行き -1点ずつ。4回 かえて きろくしよう。",
            goal: Goal::ReportRoute {
                distance: 100.0,
                laps: 4,
                low: -1,
                high: 3,
            },
        },
        Mission {
            title: "条件と くりかえしを まとめる",
            description: "入力が 正なら x:120 へ行き 5点ずつ、0以下なら x:-120 へ行き 2点ずつ。4回 ふやして きろくしよう。",
            goal: Goal::ReportRoute {
                distance: 120.0,
                laps: 4,
                low: 2,
                high: 5,
            },
        },
    ],
    [
        Mission {
            title: "2つの 入力で 行き先を テスト",
            description: "入力が 正なら x:60、0以下なら x:-60 へ。1つの プログラムを 2種類の 入力で テストするよ。",
            goal: Goal::Route(60.0),
        },
        Mission {
            title: "0と 正の 数で テスト",
            description: "入力が 正なら x:80、0以下なら x:-80 へ。入力 0と、正の 数の 両方で ためそう。",
            goal: Goal::Route(80.0),
        },
        Mission {
            title: "入力の きょうかいを たしかめる",
            description: "入力が 正なら x:100、0以下なら x:-100 へ。入口の 数が かわっても 目的地へ 行けるかな？",
            goal: Goal::Route(100.0),
        },
        Mission {
            title: "左右を えらぶ 続きの テスト",
            description: "入力が 正なら x:120、0以下なら x:-120 へ。同じ ブロックの 並びで 2つの テストを 通そう。",
            goal: Goal::Route(120.0),
        },
        Mission {
            title: "行き先と きろくを いっしょに テスト",
            description: "正なら x:60 へ行き 3点ずつ、0以下なら x:-60 へ行き 1点ずつ。3回 あたらしい スコアを きろくし、さいごに 言おう。",
            goal: Goal::ReportRoute {
                distance: 60.0,
                laps: 3,
                low: 1,
                high: 3,
            },
        },
        Mission {
            title: "2件の きろくを 両方の 道で",
            description: "正なら x:80 へ行き 4点ずつ、0以下なら x:-80 へ行き 2点ずつ。2回 きろくして、さいごに スコアを 言おう。",
            goal: Goal::ReportRoute {
                distance: 80.0,
                laps: 2,
                low: 2,
                high: 4,
            },
        },
        Mission {
            title: "点が へる 場合を テスト",
            description: "正なら x:100 へ行き 3点ずつ、0以下なら x:-100 へ行き -2点ずつ。3回 きろくして、さいごに スコアを 言おう。",
            goal: Goal::ReportRoute {
                distance: 100.0,
                laps: 3,
                low: -2,
                high: 3,
            },
        },
        Mission {
            title: "0点の 回も きろく",
            description: "正なら x:120 へ行き 5点ずつ、0以下なら x:-120 へ行き 0点ずつ。4回 きろくして、さいごに スコアを 言おう。",
            goal: Goal::ReportRoute {
                distance: 120.0,
                laps: 4,
                low: 0,
                high: 5,
            },
        },
        Mission {
            title: "集計テスト・4回の 変化",
            description: "正なら x:90 へ行き 6点ずつ、0以下なら x:-90 へ行き -1点ずつ。4回 きろくして、さいごに スコアを 言おう。",
            goal: Goal::ReportRoute {
                distance: 90.0,
                laps: 4,
                low: -1,
                high: 6,
            },
        },
        Mission {
            title: "集計テスト・5回の 変化",
            description: "正なら x:70 へ行き 4点ずつ、0以下なら x:-70 へ行き -3点ずつ。5回 きろくして、さいごに スコアを 言おう。",
            goal: Goal::ReportRoute {
                distance: 70.0,
                laps: 5,
                low: -3,
                high: 4,
            },
        },
        Mission {
            title: "集計テスト・ちがう スコア",
            description: "正なら x:110 へ行き 7点ずつ、0以下なら x:-110 へ行き 2点ずつ。5回 きろくして、さいごに スコアを 言おう。",
            goal: Goal::ReportRoute {
                distance: 110.0,
                laps: 5,
                low: 2,
                high: 7,
            },
        },
        Mission {
            title: "総仕上げ・2つの コースを 自動化",
            description: "正なら x:140 へ行き 6点ずつ、0以下なら x:-140 へ行き -2点ずつ。6回 きろくし、さいごに スコアを 言う ところまで テストしよう。",
            goal: Goal::ReportRoute {
                distance: 140.0,
                laps: 6,
                low: -2,
                high: 6,
            },
        },
    ],
];

fn mission(level: u8, step: u8) -> Option<Mission> {
    MISSIONS
        .get(usize::from(level.checked_sub(2)?))?
        .get(usize::from(step.checked_sub(1)?))
        .copied()
}

pub fn advanced_title(level: u8, step: u8) -> Option<&'static str> {
    mission(level, step).map(|m| m.title)
}

pub fn project(level: u8, step: u8, blocks: &[Stmt]) -> ProjectDef {
    let first = if level == 2 || (level == 4 && step == 2) {
        0.0
    } else {
        [2.0, -2.0, 0.0, 1.0][usize::from(step.saturating_sub(1) % 4)]
    };
    project_with_input(blocks, first)
}

fn project_with_input(blocks: &[Stmt], input: f64) -> ProjectDef {
    let mut project = ProjectDef::default();
    project
        .global_vars
        .insert(INPUT.to_owned(), Value::Number(input));
    project
        .global_vars
        .insert(SCORE.to_owned(), Value::Number(0.0));
    project.lists.insert(LOG.to_owned(), Vec::new());
    project.sprites[0].scripts.push(Script {
        hat: HatBlock::WhenFlagClicked,
        body: blocks.to_vec(),
    });
    project
}

pub fn alternate_vm(step: u8, vm: &ScratchVm) -> Option<ScratchVm> {
    let first = input_value(vm);
    let second = if first <= 0.0 {
        3.0
    } else if step % 2 == 0 {
        -1.0
    } else {
        0.0
    };
    let body = &vm.sprites.first()?.scripts.first()?.body;
    let mut alternate = ScratchVm::from_project(&project_with_input(body, second));
    alternate.start_green_flag();
    Some(alternate)
}

pub fn status(level: u8, step: u8, vm: &ScratchVm) -> Option<ScratchMissionStatus> {
    let mission = mission(level, step)?;
    let hint = match mission.goal {
        Goal::Shape(..) => {
            "「くりかえし」の 中に「うごかす」と「まわす」を つなげよう。1回の 角度は 360 ÷ へんの 数。"
        }
        Goal::Lines(..) => {
            "線を かくときだけ ペンを おろす。2本めの スタートに いく ときは ペンを 上げよう。"
        }
        Goal::Counter(..) => {
            "「くりかえし」の 中で うごき、スコアを かえる。「スコアを いう」は くりかえしの 外へ。"
        }
        Goal::Route(..) => {
            "「もし 入力 > 0」の 2つの 中身に、右・左それぞれの 行き先を つなげよう。"
        }
        Goal::Log(..) => {
            "1回の くりかえしで『スコアを かえる → スコアを きろくする』。言うのは ループの あと。"
        }
        Goal::ReportRoute { .. } => {
            "条件の 両方に 行き先と くりかえしを 入れよう。ふやす 点数は コースで ちがうよ。"
        }
    };
    Some(ScratchMissionStatus {
        description: mission.description,
        hint,
        cleared: vm.executed_steps > 0
            && !vm.is_running()
            && goal_met(mission.goal, vm)
            && (level != 4 || !matches!(mission.goal, Goal::ReportRoute { .. }) || said_score(vm)),
    })
}

fn input_value(vm: &ScratchVm) -> f64 {
    vm.global_vars
        .get(INPUT)
        .map(Value::to_number)
        .unwrap_or(0.0)
}

fn said_score(vm: &ScratchVm) -> bool {
    vm.global_vars.get(SCORE).is_some_and(|score| {
        vm.sprites
            .first()
            .and_then(|sprite| sprite.speech.as_deref())
            == Some(score.to_string_val().as_str())
    })
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.1
}

fn loop_present(body: &[Stmt]) -> bool {
    body.iter().any(|statement| match &statement.kind {
        StmtKind::Repeat { body, .. } => !body.is_empty(),
        StmtKind::If { body, .. } => loop_present(body),
        StmtKind::IfElse {
            then_body,
            else_body,
            ..
        } => loop_present(then_body) || loop_present(else_body),
        _ => false,
    })
}

fn goal_met(goal: Goal, vm: &ScratchVm) -> bool {
    let Some(sprite) = vm.sprites.first() else {
        return false;
    };
    let score_is = |target: i32| {
        vm.global_vars.get(SCORE) == Some(&Value::Number(f64::from(target)))
            && sprite.speech.as_deref() == Some(target.to_string().as_str())
    };
    let log_is = |laps, delta| {
        let expected: Vec<_> = (1..=i32::from(laps))
            .map(|i| Value::Number(f64::from(i * delta)))
            .collect();
        vm.lists.get(LOG) == Some(&expected)
    };
    let route = |distance: f64| {
        let expected = if input_value(vm) > 0.0 {
            distance
        } else {
            -distance
        };
        close(sprite.x, expected) && close(sprite.y, 0.0)
    };
    let uses_loop = sprite
        .scripts
        .iter()
        .any(|script| loop_present(&script.body));
    let has_branch = sprite.scripts.iter().any(|script| {
        script
            .body
            .iter()
            .any(|statement| matches!(statement.kind, StmtKind::IfElse { .. }))
    });
    match goal {
        Goal::Shape(sides, length) => {
            let strokes = &vm.pen_strokes;
            if usize::from(sides) != strokes.len() || !uses_loop {
                return false;
            }
            let first = &strokes[0];
            let last = &strokes[strokes.len() - 1];
            let angle = std::f64::consts::TAU / f64::from(sides);
            let vector =
                |stroke: &scratch_vm::PenStroke| (stroke.x2 - stroke.x1, stroke.y2 - stroke.y1);
            close(first.x1, last.x2)
                && close(first.y1, last.y2)
                && strokes
                    .iter()
                    .all(|s| close((s.x2 - s.x1).hypot(s.y2 - s.y1), length))
                && strokes.windows(2).all(|pair| {
                    let (x, y) = vector(&pair[0]);
                    let (u, v) = vector(&pair[1]);
                    close(pair[0].x2, pair[1].x1)
                        && close(pair[0].y2, pair[1].y1)
                        && close((x * u + y * v) / (length * length), angle.cos())
                })
        }
        Goal::Lines(length, spacing) => {
            let [first, second] = vm.pen_strokes.as_slice() else {
                return false;
            };
            [first, second]
                .into_iter()
                .zip([0.0, spacing])
                .all(|(stroke, y)| {
                    close(stroke.x1, 0.0)
                        && close(stroke.x2, length)
                        && close(stroke.y1, y)
                        && close(stroke.y2, y)
                })
        }
        Goal::Counter(laps, delta) => {
            uses_loop
                && close(sprite.x, f64::from(laps) * 10.0)
                && close(sprite.y, 0.0)
                && score_is(i32::from(laps) * delta)
        }
        Goal::Route(distance) => route(distance) && has_branch,
        Goal::Log(laps, delta) => {
            uses_loop && log_is(laps, delta) && score_is(i32::from(laps) * delta)
        }
        Goal::ReportRoute {
            distance,
            laps,
            low,
            high,
        } => {
            let delta = if input_value(vm) > 0.0 { high } else { low };
            route(distance)
                && has_branch
                && uses_loop
                && log_is(laps, delta)
                && vm.global_vars.get(SCORE)
                    == Some(&Value::Number(f64::from(i32::from(laps) * delta)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scratch_ast::Expr;

    fn block(kind: StmtKind) -> Stmt {
        Stmt::new("test", kind)
    }

    fn movement(x: f64, y: f64) -> Stmt {
        block(StmtKind::GoToXY {
            x: Expr::num(x),
            y: Expr::num(y),
        })
    }

    fn repeat(times: u8, body: Vec<Stmt>) -> Stmt {
        block(StmtKind::Repeat {
            times: Expr::num(f64::from(times)),
            body,
        })
    }

    fn shift_score(delta: i32) -> Stmt {
        block(StmtKind::ChangeVariableBy {
            name: SCORE.to_owned(),
            delta: Expr::num(f64::from(delta)),
        })
    }

    fn say() -> Stmt {
        block(StmtKind::Say {
            message: Expr::Variable(SCORE.to_owned()),
        })
    }

    fn log(laps: u8, delta: i32) -> Stmt {
        repeat(
            laps,
            vec![
                shift_score(delta),
                block(StmtKind::AddToList {
                    list: LOG.to_owned(),
                    item: Expr::Variable(SCORE.to_owned()),
                }),
            ],
        )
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

    fn run(vm: &mut ScratchVm) {
        for _ in 0..120 {
            if !vm.is_running() {
                return;
            }
            vm.step_frame(1.0 / 30.0);
        }
    }

    #[test]
    fn each_advanced_mission_can_be_solved_with_palette_blocks() {
        for level in 2..=4 {
            for step in 1..=12 {
                let target = mission(level, step).unwrap().goal;
                let blocks = match target {
                    Goal::Shape(sides, length) => vec![
                        block(StmtKind::PenDown),
                        repeat(
                            sides,
                            vec![
                                block(StmtKind::MoveSteps(Expr::num(length))),
                                block(StmtKind::TurnRight(Expr::num(360.0 / f64::from(sides)))),
                            ],
                        ),
                    ],
                    Goal::Lines(length, spacing) => vec![
                        block(StmtKind::PenDown),
                        movement(length, 0.0),
                        block(StmtKind::PenUp),
                        movement(0.0, spacing),
                        block(StmtKind::PenDown),
                        movement(length, spacing),
                    ],
                    Goal::Counter(laps, delta) => vec![
                        repeat(
                            laps,
                            vec![
                                block(StmtKind::MoveSteps(Expr::num(10.0))),
                                shift_score(delta),
                            ],
                        ),
                        say(),
                    ],
                    Goal::Log(laps, delta) => vec![log(laps, delta), say()],
                    Goal::Route(distance) => vec![branch(
                        vec![movement(distance, 0.0)],
                        vec![movement(-distance, 0.0)],
                    )],
                    Goal::ReportRoute {
                        distance,
                        laps,
                        low,
                        high,
                    } => vec![
                        branch(
                            vec![movement(distance, 0.0), log(laps, high)],
                            vec![movement(-distance, 0.0), log(laps, low)],
                        ),
                        say(),
                    ],
                };
                let mut vm = ScratchVm::from_project(&project(level, step, &blocks));
                assert!(!status(level, step, &vm).unwrap().cleared);
                vm.start_green_flag();
                run(&mut vm);
                assert!(
                    status(level, step, &vm).unwrap().cleared,
                    "level {level}, step {step}"
                );
                if level == 4 {
                    let mut other = alternate_vm(step, &vm).unwrap();
                    run(&mut other);
                    assert!(
                        status(level, step, &other).unwrap().cleared,
                        "alternate, step {step}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_program_that_only_handles_one_input_fails_the_alternate_case() {
        let blocks = [branch(vec![movement(60.0, 0.0)], Vec::new())];
        let mut first = ScratchVm::from_project(&project(4, 1, &blocks));
        first.start_green_flag();
        run(&mut first);
        assert!(status(4, 1, &first).unwrap().cleared);
        let mut other = alternate_vm(1, &first).unwrap();
        run(&mut other);
        assert!(!status(4, 1, &other).unwrap().cleared);
    }
}
