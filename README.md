# じょうほうワールド大冒険！（programming-game）

小学校低学年（6〜9歳）から無理なく始められ、**全5領域 × 4レベル × 12ステップ（全240項目）** のカリキュラムを通じて「プログラミング」と「情報社会で生き抜く力」を楽しく学べる **Pure Rust × WebAssembly (Wasm)** ブラウザゲームです。

---

## 主な特徴

- **Pure Rust + WebAssembly (Wasm) 完結**
  - ゲーム本体・UI・Scratch互換インタプリタ（VM）をすべてPure Rustで実装。ネイティブ実行およびブラウザ（Wasm）実行の両方に対応。
- **自作 Scratch 3.0 互換コルーチンVM ＆ ドラッグ＆ドロップ対応ブロックエディタ**
  - 協調的マルチタスク対応のPure Rust製Scratch VM（`scratch-vm`）により、緑の旗・くり返し・条件分岐・クローン・メッセージ・変数/リスト・ペン描画・1命令ステップ実行＆実行中ブロックハイライトを実現。
  - パレットからのドラッグ＆ドロップ追加、ワークスペース内の並び替え、ゴミ箱削除、ブロック内数値編集に対応。
- **全5領域・240項目のカリキュラムを「5つの島」で完全網羅**
  1. **ブロックの島**（プログラミングレッスン【Scratch】）
  2. **ひらめきの島**（プログラミング的思考：アニメーション付きロボット迷路パズル）
  3. **つたえる島**（情報デザイン：分類＆アニメーション棒グラフ作成）
  4. **どうぐとデータの島**（機器操作・データサイエンス：太さ・スタンプ・Undo対応ペイント工房）
  5. **まもりの島**（情報モラル・セキュリティ：まもりゲージ付き選択式防衛クイズ）
- **小学校低学年向けUX ＆ ずんだもん音声ガイド**
  - ひらがな／漢字切替、丸ゴシック日本語フォント（`M PLUS Rounded 1c`）組み込み、事前生成した **VOICEVOX:ずんだもん** の案内ボイス再生（ネイティブ: `rodio` / Wasm: Web Audio `HtmlAudioElement`）。

---

## ディレクトリ構成

```text
programming-game/
├── Cargo.toml                  # Cargo Workspace 定義
├── Trunk.toml                  # Trunk (Wasm) ビルド設定
├── index.html                  # ブラウザ用エントリポイント
├── assets/
│   ├── audio/                  # 事前生成したずんだもん案内音声 (.wav)
│   ├── fonts/                  # Wasm埋め込み用日本語フォント (MPLUSRounded1c)
│   └── images/                 # ワールドマップ・背景・キャラクター・島アイコン
├── crates/
│   ├── scratch-ast/            # Scratch 3.0 互換 AST・動的値型
│   ├── scratch-vm/             # Pure Rust 製 Scratch 互換コルーチンVM
│   ├── curriculum/             # 全240項目カリキュラム定義＆ミッション自動採点
│   └── web-app/                # eframe/egui 製アプリ本体（Native / Wasm）
└── docs/
    └── proposal/               # 企画提案書・類似サービス調査・全240項目マトリクス・技術設計書
```

---

## 実行方法

### 前提環境
- Rust（`rustup` 経由で最新安定版）
- Wasmビルドを行う場合：`rustup target add wasm32-unknown-unknown` および `cargo install trunk`

### 1. ネイティブアプリとして実行
```bash
cargo run -p web-app
```

### 2. WebAssembly としてブラウザで実行
```bash
trunk serve
```
起動後、ブラウザで `http://localhost:8080` を開きます。

### 3. テスト・Wasmビルドチェック
```bash
cargo test --workspace
cargo check --target wasm32-unknown-unknown -p web-app
```

---

## 企画・設計ドキュメント

詳細な企画書および全240項目のカリキュラム一覧は `docs/proposal/` を参照してください。

- [企画書インデックス・概要](docs/proposal/README.md)
- [01. 既存類似サービスの調査と差別化戦略](docs/proposal/01_market_research.md)
- [02. ゲーム企画書](docs/proposal/02_game_design.md)
- [03. 全240項目 カリキュラム完全網羅マトリクス](docs/proposal/03_curriculum_matrix.md)
- [04. Pure Rust × WebAssembly 技術設計書](docs/proposal/04_technical_architecture.md)

---

## クレジット・ライセンス

- 音声合成: **VOICEVOX:ずんだもん**
- 日本語フォント: **M PLUS Rounded 1c** (SIL Open Font License 1.1)
- コードライセンス: **MIT License**
