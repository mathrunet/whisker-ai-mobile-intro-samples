# 章別プロンプト集（第1〜10章）

本書（『AIエージェントで作る Whisker モバイルアプリ入門（仮）』）で登場する AI エージェント（Claude Code / Codex / Antigravity）向けの指示例を、章順にそのままコピーできる形でまとめました。

- 検証版: `whisker 0.18.1`（`mathrunet/whisker` rev `397b4de6df951eadc1574d7a604eb9bb57024662`）
- 前提: 各プロンプトを実行する前に、作業フォルダ（`shopping_memo/`）と `Cargo.lock`・Whisker Skill の参照先を確認してください。

## 第1章: 保存した瞬間、両方の画面が変わる

### AI エージェントへの指示例

```text
Whisker 0.18.1 のプロジェクトです。ファイルはまだ編集しないでください。
src/lib.rs を読み、①どのコンポーネントが状態（signal / RwSignal）を持ち、
②どこを直せば状態を保ったまま再描画できるかを 5 行以内で説明してください。
```

## 第2章: 両OSで最初の画面を起動する

### AI エージェントへの指示例（不足依存の整理）

```text
以下は whisker doctor の出力です。使う端末は ARM64 の iOS
シミュレータと Android AVD です。不足依存と必要な環境変数だけを
箇条書きにし、各項目に根拠の行、設定コマンド、確認コマンドを添えてください。
コマンド実行やシェル設定ファイルの編集は行わず、手順だけを返してください。
```

## 第3章: 一つの差分をAIに頼み、動かして確かめる

### AI エージェントへの指示例（見出し変更の 1 差分）

```text
Whisker 0.18.1 のプロジェクトです。Cargo.lock と Whisker Skill に従ってください。
【変更箇所】src/lib.rs の子コンポーネント `Card` 内にある見出しの Text だけ。
【期待出力】見出しの文言を「買いものメモ」へ変更してください。
既存の Counter の状態管理、-1 / +1 ボタン、他ファイルには一切触れないでください。
【確認手順】変更後に `cargo check` と `whisker fmt` を実行し、
変更した差分と私が画面で確認すべきポイントを 3 行で報告してください。
```

### 3.4 余分な提案を断り、対象を絞って再依頼する

```text
前回の提案には依頼していない Cargo.toml の変更と別フレームワークの構文が混ざっていました。
変更を元に戻したので、src/lib.rs の Card 内にある Text の value 文字列だけを
"買いものメモ" に変更してください。Cargo.toml・whisker.rs・他コンポーネントは編集禁止です。
```

## 第4章: 一覧の画面を組み立てる

### AI エージェントへの指示例（前半：行の宣言）

```text
Whisker 0.18.1 のプロジェクトです。Cargo.lock と Whisker Skill に従ってください。
【変更箇所】src/lib.rs のみ（Cargo.toml と whisker.rs は変更禁止）。
【期待出力】既存の Counter / Card / Button を外し、見出し「買いものメモ」の下に
固定の買い物データ 3 件（「牛乳」「食パン（6枚切り）」
「北海道産無塩バター 200g（特売があれば2個）」）を縦に並べてください。
各行は ShoppingItemRow コンポーネントに切り出し、
チェック欄の枠 View と商品名の Text だけを置いてください。
まだタップ操作や細かい横並び調整は入れないでください。
【確認手順】cargo check と whisker fmt を実行し、変更概要を 3 行で報告してください。
```

### AI エージェントへの指示例（後半：配置と余白の整形）

```text
Whisker 0.18.1 です。src/lib.rs のスタイル（css!）だけを整えてください。
【期待出力】
・画面全体に背景色 #F8F7F4 と上端のセーフエリアを考慮した余白（padding_top: px(56) 等）を付ける
・ShoppingItemRow を白い角丸カードにし、左に固定幅 24px のチェック枠、右に商品名を横並びにする
・長い商品名は画面端からはみ出さず、チェック枠を潰さずに自然に複数行へ折り返すこと
【確認手順】cargo check と whisker fmt を通し、変更したスタイル要素を 3 行で報告してください。
```

## 第5章: チェックすると残りの件数が変わる

### AI エージェントへの指示例

```text
Whisker 0.18.1 です。Cargo.lock と Whisker Skill に従ってください。
【変更箇所】src/lib.rs のみ。
【期待出力】
・ShoppingItem { id, name, done } 構造体を定義し、固定 3 件のリストを signal で保持する
・見出し「買いものメモ」の下に「残り ○ 件」を computed で表示する
・各行を ForEach で描画し、行の on_tap で対象行の done を反転する
・購入済みの行はチェック枠に「✓」を出し、商品名の文字色を薄く（#9CA3AF 等）変える
【確認手順】cargo check と whisker fmt を実行し、状態更新の経路を 3 行で説明してください。
```

## 第6章: 入力画面から商品を追加する

### AI エージェントへの指示例（前半：2 画面の往復だけ）

```text
Whisker 0.18.1（whisker-router 0.14.6）です。Cargo.lock と Whisker Skill に従ってください。
【変更箇所】src/lib.rs のみ（Cargo.toml の依存は追加済み）。
【期待出力】
・一覧の items と next_id を AppState 構造体にまとめ、app() で provide_context する
・Router / Stack で "" → ListScreen、"add" → AddScreen の 2 画面を定義する
・ListScreen に「＋ 追加」ボタンを置き、タップで navigator.navigate("/add") する
・AddScreen に見出し「商品を追加」と「キャンセル」ボタンを置き、タップで navigator.back() する
まだ入力欄や追加処理は入れず、2 画面を行き来できることだけに絞ってください。
【確認手順】cargo check と whisker fmt を実行し、変更概要を 3 行で報告してください。
```

### AI エージェントへの指示例（後半：入力フォームと検証）

```text
Whisker 0.18.1（whisker-input 0.14.7）です。src/lib.rs の AddScreen だけを拡張してください。
【期待出力】
・入力画面ローカルの draft = RwSignal::new(String::new()) と notice = signal(String::new()) を持つ
・Input(text: draft, placeholder: "例：牛乳") を配置する
・前後空白を trim() して空でなければ items へ 1 件追加し、navigator.back() で一覧へ戻る
・空白のみの入力では items を変えず notice に「商品名を入力してください」を出す
・キャンセルボタンでは items を一切変えずに navigator.back() する
【確認手順】cargo check と whisker fmt を実行し、変更した 3 ポイントを報告してください。
```

## 第7章: 一覧を保存し、定番の買い物を取り込む

### AI エージェントへの指示例（前半：端末内保存と復元）

```text
Whisker 0.18.1（whisker-local-store 0.14.7）です。Cargo.lock と Whisker Skill に従ってください。
【変更箇所】src/lib.rs のみ（Cargo.toml へ依存追加済み）。
【期待出力】
・ShoppingItem に Serialize / Deserialize と #[serde(default)] を付ける
・STORAGE_KEY = "shopping_memo_items_v1" を使い、WhiskerLocalStore::save / load で保存と復元を行う
・商品追加時と購入済みトグル時に必ず保存し、起動時に load して復元する
・保存データなし、または破損 JSON のときはクラッシュせず空一覧を返す
・まだネットワーク通信機能は入れないでください
【確認手順】cargo check と whisker fmt を通し、保存と復元の境界を 3 行で説明してください。
```

### AI エージェントへの指示例（後半：HTTPS 取得と失敗保護）

```text
Whisker 0.18.1 です。Cargo.toml へ ureq = "3" を追加した前提で src/lib.rs を拡張してください。
【期待出力】
・src/lib.rs 先頭に const TEMPLATE_URL: &str を定義し、ローカル試験用 URL または HTTPS URL を 1 か所で切り替えられるようにする
・FetchState { Idle, Loading, Preview(TemplatePack), Error(String) } を追加する
・ListScreen に「定番テンプレートを取り込む」ボタンを置き、spawn_local + run_blocking 内で TEMPLATE_URL の取得と JSON 検証を行う
・取得中は「定番テンプレートを取得中…」、成功時は件数プレビューと「一覧へ追記する」「やめる」ボタンを Show で表示する
・追記時は既存一覧を上書きせず未購入の重複名だけ避けて末尾へ追加し、即座に whisker-local-store へ保存する
・通信失敗や不正 JSON のときはエラー文言だけを表示し、既存の買い物一覧と操作はそのまま維持する
【確認手順】cargo check と whisker fmt を実行し、失敗時に一覧が守られる理由を 3 行で報告してください。
```

## 第8章: 購入済みの瞬間に触覚を返す

### AI エージェントへの指示例

```text
Whisker 0.18.1（whisker-haptics 0.14.7）です。Cargo.lock と Whisker Skill に従ってください。
【変更箇所】Cargo.toml、whisker.rs、src/lib.rs の ShoppingItemRow の on_tap 処理。
【期待出力】
・Cargo.toml へ whisker-haptics（検証コミット固定）を追加する
・whisker.rs で WhiskerHaptics プラグインを登録し、Android の VIBRATE 権限が自動注入されるようにする
・行タップで done が false → true になった瞬間だけ WhiskerHaptics::impact(ImpactStyle::Light) を呼ぶ
・触覚呼び出しがエラーや未対応環境でも、チェック状態更新と whisker-local-store への保存は必ず完了させる
【確認手順】cargo check（--features whisker-config --bin whisker-config 含む）と whisker fmt を実行し、
whisker.rs 変更後に whisker run を再起動して確認する手順を 3 行で報告してください。
```

## 第9章: 起動時間・容量・両OSの確認工数を測る

### AI への依頼と採否の例

```text
第 4〜8 章の仕様と「買いものメモ」の src/lib.rs を読み、
操作 1・2 の iOS／Android 受け入れテスト案を出してください。
空白入力・残件数・破損 JSON・テンプレートの重複と不正 JSON は純粋 Rust の
最小テスト差分で確認し、cargo test の結果を報告してください。
```

## 第10章: ストア提出の直前まで仕上げる

### AI エージェントへの指示例（リリース前設定点検）

```text
whisker.rs・Cargo.toml・store.rs の構造だけを読み、秘密鍵や credentials/ には触れないでください。
リリースビルド前に見落としやすい項目（仮識別子、version/build_number、アイコン、
Android 権限、署名設定プレースホルダー）を不足リストとして箇条書きで報告してください。
```
