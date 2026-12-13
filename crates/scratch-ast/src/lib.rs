use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Scratch 3.0互換の動的値型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Number(f64),
    String(String),
    Bool(bool),
}

impl Value {
    pub fn to_number(&self) -> f64 {
        match self {
            Value::Number(n) => {
                if n.is_nan() {
                    0.0
                } else {
                    *n
                }
            }
            Value::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            Value::String(s) => s.trim().parse::<f64>().unwrap_or(0.0),
        }
    }

    pub fn to_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0 && !n.is_nan(),
            Value::String(s) => {
                let lower = s.trim().to_ascii_lowercase();
                !lower.is_empty() && lower != "0" && lower != "false"
            }
        }
    }

    pub fn to_string_val(&self) -> String {
        match self {
            Value::String(s) => s.clone(),
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => {
                if n.fract() == 0.0 {
                    format!("{}", *n as i64)
                } else {
                    format!("{n}")
                }
            }
        }
    }

    pub fn scratch_equals(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Number(a), Value::Number(b)) => (a - b).abs() < 1e-9,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            _ => {
                if let (Ok(a), Ok(b)) = (
                    self.to_string_val().trim().parse::<f64>(),
                    other.to_string_val().trim().parse::<f64>(),
                ) {
                    (a - b).abs() < 1e-9
                } else {
                    self.to_string_val()
                        .eq_ignore_ascii_case(&other.to_string_val())
                }
            }
        }
    }
}

/// ブロックの一意ID（ステップ実行ハイライト用）
pub type BlockId = String;

/// ハットブロック（イベントトリガー）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HatBlock {
    WhenFlagClicked,
    WhenBroadcastReceived { message: String },
    WhenKeyPressed { key: String },
    WhenSpriteClicked,
    WhenCloneStarted,
}

/// 式（レポーター / 真偽値ブロック）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Literal(Value),
    Variable(String),
    ListItem { list: String, index: Box<Expr> },
    ListLength(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Random { min: Box<Expr>, max: Box<Expr> },
    Eq(Box<Expr>, Box<Expr>),
    Lt(Box<Expr>, Box<Expr>),
    Gt(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    XPosition,
    YPosition,
    Direction,
    CostumeNumber,
    Timer,
    Answer,
}

impl Expr {
    pub fn num(v: f64) -> Self {
        Expr::Literal(Value::Number(v))
    }

    pub fn text(s: impl Into<String>) -> Self {
        Expr::Literal(Value::String(s.into()))
    }
}

/// 命令ブロック（スタック / C型ブロック）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stmt {
    pub id: BlockId,
    pub kind: StmtKind,
}

impl Stmt {
    pub fn new(id: impl Into<String>, kind: StmtKind) -> Self {
        Self {
            id: id.into(),
            kind,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StmtKind {
    // 動き
    MoveSteps(Expr),
    TurnRight(Expr),
    TurnLeft(Expr),
    PointInDirection(Expr),
    GoToXY { x: Expr, y: Expr },
    ChangeXBy(Expr),
    ChangeYBy(Expr),
    SetX(Expr),
    SetY(Expr),

    // 見た目
    Say { message: Expr },
    NextCostume,
    SwitchCostume(Expr),
    SwitchBackdrop(Expr),
    ChangeSizeBy(Expr),
    SetSizeTo(Expr),
    ChangeEffectBy { effect: String, value: Expr },
    ClearGraphicEffects,
    GoToLayer { front: bool },
    Show,
    Hide,

    // 制御
    Wait(Expr),
    Repeat { times: Expr, body: Vec<Stmt> },
    Forever { body: Vec<Stmt> },
    If { condition: Expr, body: Vec<Stmt> },
    IfElse {
        condition: Expr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    RepeatUntil { condition: Expr, body: Vec<Stmt> },
    CreateCloneOfSelf,
    DeleteThisClone,

    // イベント
    Broadcast { message: String },
    BroadcastAndWait { message: String },

    // 変数・リスト
    SetVariable { name: String, value: Expr },
    ChangeVariableBy { name: String, delta: Expr },
    AddToList { list: String, item: Expr },
    DeleteAllOfList { list: String },

    // ペン（拡張機能）
    PenDown,
    PenUp,
    PenEraseAll,
    SetPenColor { r: u8, g: u8, b: u8 },

    // 調べる
    AskAndWait { question: Expr },
    ResetTimer,
}

/// スクリプト（1つのハットブロックとそれに続く命令列）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Script {
    pub hat: HatBlock,
    pub body: Vec<Stmt>,
}

/// スプライト定義
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpriteDef {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub direction: f64, // Scratch標準: 90が右、0が上
    pub size: f64,      // 100.0が等倍
    pub visible: bool,
    pub costumes: Vec<String>,
    pub current_costume: usize,
    pub local_vars: HashMap<String, Value>,
    pub scripts: Vec<Script>,
}

impl Default for SpriteDef {
    fn default() -> Self {
        Self {
            name: "ピコ".to_string(),
            x: 0.0,
            y: 0.0,
            direction: 90.0,
            size: 100.0,
            visible: true,
            costumes: vec!["ふつう".to_string(), "うれしい".to_string()],
            current_costume: 0,
            local_vars: HashMap::new(),
            scripts: Vec::new(),
        }
    }
}

/// プロジェクト定義（.sb3互換のルートモデル）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectDef {
    pub title: String,
    pub backdrop: String,
    pub global_vars: HashMap<String, Value>,
    pub lists: HashMap<String, Vec<Value>>,
    pub sprites: Vec<SpriteDef>,
}

impl Default for ProjectDef {
    fn default() -> Self {
        Self {
            title: "あたらしいプロジェクト".to_string(),
            backdrop: "そうげん".to_string(),
            global_vars: HashMap::new(),
            lists: HashMap::new(),
            sprites: vec![SpriteDef::default()],
        }
    }
}
