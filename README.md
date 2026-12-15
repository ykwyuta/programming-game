# じょうほうワールド大冒険！（programming-game）

小学校低学年（6〜9歳）から無理なく始められ、**全5領域 × 4レベル × 12ステップ（全240項目）** のカリキュラムを通じて「プログラミング」と「情報社会で生き抜く力」を楽しく学べる **Pure Rust × WebAssembly (Wasm)** ブラウザゲームです。

---

## 主な特徴

- **Pure Rust + WebAssembly (Wasm) 完結**
  - ゲーム本体・UI・Scratch互換インタプリタ（VM）をすべてPure Rustで実装。ネイティブ実行およびブラウザ（Wasm）実行の両方に対応。
- **自作 Scratch 3.0 互換コルーチンVM ＆ ドラッグ＆ドロップ対応ブロックエディタ**
  - 協調的マルチタスク対応のPure Rust製Scratch VM（`scratch-vm`）により、緑の旗・くり返し・条件分岐・クローン・メッセージ・変数/リスト・ペン描画・1命令ステップ実行＆実行中ブロックハイライトを実現。
  - パレットからのドラッグ＆ドロップ追加、ワークスペース内の並び替え、ゴミ箱削除、ブロック内数値編集に対応。
- **5つの島に全240ステップ。レベルが上がると課題で使う操作と考え方が増える**
  1. **ブロックの島**はお手本と同じ結果になるプログラムを、決められたブロック数の中で考える。作図・スコア・条件分岐・リスト記録へ進み、上級では2つのお手本から「もし」の決まりを見つける。答えの並べ方は問わず、動かした結果で採点する。
  2. **ひらめきの島**は最短の道を探す迷路と誤った命令の修正から、曲がり角の少ない道をまとめて進むパズル、カギととびら、共通の条件付き命令で2コースを解く課題へ進む。
  3. **つたえる島**はカードを数えて作る棒グラフと伏せたカード当て、手がかりから絵グラフの数を当てるなぞから始まる。その後、前との差から描く折れ線、全体の内訳を示す円、グループ別の割合を比べる帯、対応する2つの測定値を示す散布図へ進む。
  4. **どうぐとデータの島**はパソコンがつかない原因探し、写真の構図、重ね塗りの模様、ファイルの分け方の推理、動画の場面の並べ替えから、ヒストグラムと代表値、条件別集計と割合の比較へ進む。
  5. **まもりの島**は身近な状況での行動選択から、判断の手がかり、選んだ後の対応、複数の場面での判断へ進む。
- **ゲーム工房**
  - マップの「ゲームを つくる」から、ピコの宝さがしとしわけゲームを開ける。宝さがしは見本を遊んだあとに、盤面や命令上限を変えて自分の作品を試遊できる。
  - しわけマシンは、船に描かれた見本と同じになるように「もし あか なら 1の ふね」のルールを組む条件分岐の遊び。スタートすると、機械がルールを上から順に調べて箱を運ぶ。全4問の練習の最後は、ルールの順番を直す。
  - 「じぶんの ゲーム」では、運ぶもの・行き先・空の絵、荷物の並び、ひみつのルール、題名を決めて自分の問題を作れる。作者のルールで分けた結果がそのまま問題の絵になり、遊ぶ人はルールを当てる。答えがいくつあるかも確かめられる。作品は8つまで棚に残り、コードで別の端末に渡せる。
  - 作品は自動保存される。ブラウザ版では同じブラウザで続きから作れる。「コードで ゲームを わたす」から、作品をコピーして別の端末に読み込める。
  - 宝さがしでは「カギの こみち」を3ブロックで解く腕試しに挑戦できる。自己ベストは自動保存される。
- **ピコの玉はこびラボ**
  - マップやゲーム工房から開ける発展コース。ピコで玉を押し、かべをよけ、すべての玉をゴールまで運ぶ。
  - ボタンで移動・関数の呼び出し・くり返し・条件分岐のブロックを追加し、矢印で順序を変えられる。関数の引数には、スプライト・向き・回数を指定できる。自作ステージでは、マスに置いたスプライトの名前や座標を設定できる。座標は左上の `(1, 1)` から数える。
  - 一つずつ実行して、動いたブロックやスプライトの座標を確認できる。生成した参考コードは「参考コード（読むだけ）」から表示・コピーできる。ブロックと盤面は課題ごとに自動保存され、読み込める旧版のコード下書きはブロックに変換される。
- **たからずかん**
  - カード6枚、アイテム6点、腕試しの報酬6点を集められる。ずかんで絵を拡大しておはなしを聞ける。「みつけに いく」から報酬に必要なお題やゲームに移動できる。旧版で集めた報酬も引き継がれる。
- **小学校低学年向けUX ＆ ずんだもん音声ガイド**
  - マップの「はじめて あそぶ」から、3つの迷路で鍵を取って宝箱を開ける。2つめからは歩数に限りがあり、道や取る順番を先に考える。最後に壁・鍵・宝箱を置いて自分の迷路を作れる。ブロックの入門4問は、岩をよける、お手本の順に変身する、とび石を数える、目もりを読んで鍵と宝箱へ行くパズル。失敗すると止まった命令と理由がわかり、2回失敗すると答えを言わないヒントが出る。プログラムの下書きは課題ごとに自動保存され、「ひとつ もどす」で編集を取り消せる。
  - ひらがな／漢字切替、丸ゴシック日本語フォント（`M PLUS Rounded 1c`）組み込み。**VOICEVOX:ずんだもん** が、最初の宝さがしやブロック課題のお題、失敗のてがかりを読み上げる。グラフの種類、情報モラル課題では選択肢も聞ける。
  - 読み上げはブラウザでの最初の操作以降に始まる。「おんせい」で切り替え、「もういちど きく」や案内欄の「きく」で再生できる。音声はゲームに同梱している。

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

### Cloudflare Workers に静的サイトとして公開

手元でビルドする場合は Node.js 22.19 以上を使います。Windows では `rustup` を先にインストールしてください。Cloudflare のビルド環境では `.node-version` の Node.js を使い、`npm run build` が `rustup` と Rust 1.92.0 を用意します。`wasm-bindgen` CLI は `Cargo.lock` のバージョンに合わせます。

手元から公開する場合は、リポジトリのルートで実行します。

```bash
npm ci
npm run build
npm exec -- wrangler login
npm run deploy
```

`npm run build` の後に `npm run preview` を実行すると、Wrangler のローカルサーバーで公開用のサイトを確認できます。`wrangler.toml` は `target/cloudflare-site` を静的アセットとして配信します。

Cloudflare 上で毎回 Rust からビルドする場合は、Workers Builds で GitHub リポジトリを接続し、次の値を設定します。公開ブランチにはビルド設定と、生成済みの `assets/audio/voice_guides.bin` を含めてください。

| 設定 | 値 |
| --- | --- |
| Worker 名 | `programming-game` |
| Production branch | `master` |
| Root directory | リポジトリのルート |
| Build command | `npm run build` |
| Deploy command | `npm run deploy` |

Cloudflare 配信用の VOICEVOX 案内は、ビルド時に個別の MP3 に分けて同じサイトから再生時に取得します。ビルドはすべての公開ファイルが Cloudflare の 1 ファイルあたり 25 MiB の上限に収まることを確認します。ネイティブ版と `trunk serve` は埋め込み音声を使います。[Workers Builds の設定](https://developers.cloudflare.com/workers/ci-cd/builds/configuration/) · [Cloudflare のファイルサイズ上限](https://developers.cloudflare.com/workers/platform/limits/)

### 案内ボイスの再生成

台本は [voice_script.tsv](assets/audio/voice_script.tsv)。案内を変更したら、ローカルの VOICEVOX エンジンと FFmpeg を使って `python tools/build_voice_guides.py` を実行する。合成した音声は `assets/audio/voice_guides.bin` にまとめられる。[VOICEVOX ENGINE](https://github.com/VOICEVOX/voicevox_engine)

---

## 企画・設計ドキュメント

詳細な企画書および全240項目のカリキュラム一覧は `docs/proposal/` を参照してください。

- [企画書インデックス・概要](docs/proposal/README.md)
- [01. 既存類似サービスの調査と差別化戦略](docs/proposal/01_market_research.md)
- [02. ゲーム企画書](docs/proposal/02_game_design.md)
- [03. 企画時のカリキュラムマトリクス](docs/proposal/03_curriculum_matrix.md)
- [04. Pure Rust × WebAssembly 技術設計書](docs/proposal/04_technical_architecture.md)

---

## クレジット・ライセンス

- 音声合成 **VOICEVOX:ずんだもん** [音源利用ガイドライン](https://www.zunko.jp/con_ongen_kiyaku.html)
- 日本語フォント: **M PLUS Rounded 1c** (SIL Open Font License 1.1)
- コードライセンス: **MIT License**
