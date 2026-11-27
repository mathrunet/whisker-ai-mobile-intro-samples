# 『AIエージェントで作る Whisker モバイルアプリ入門（仮）』補完資料・完成版サンプル

著者: 広瀬マサル（Masaru Hirose / mathru）  
対象書籍: 「mathru の AI 時代の開発手法シリーズ」第 1 巻

このリポジトリは登録不要で閲覧できる本書の補完資料です。完成版「買いものメモ」サンプルコード、章別プロンプト集、第 9〜10 章の動作確認・提出直前チェックリスト、更新通知・次巻のご案内をまとめています。

## 資料一覧（掲載位置）

| 資料 | 掲載位置 | 内容 |
|---|---|---|
| 完成版「買いものメモ」サンプルコード | [`shopping_memo/`](./shopping_memo/)（確認済み候補コミット [`2079284689`](https://github.com/mathrunet/whisker-ai-mobile-intro-samples/tree/2079284689300b254d4cd0357d6c93b77e9ad851/shopping_memo)） | `Cargo.toml`・`Cargo.lock`・`whisker.rs`・`store.rs`・`src/lib.rs`（`Router(routes: tree) { Outlet {} }` 描画修正済み、`cargo test` 5 件合格） |
| 第 7 章 固定サンプル JSON | [`breakfast.json`](./breakfast.json) | 定番の朝食セット（`title`・`items` 3 件） |
| 章別プロンプト集（第 1〜10 章） | [`prompts/chapter_prompts.md`](./prompts/chapter_prompts.md) | 本文の AI エージェント指示例を章順に収録 |
| 第 9〜10 章 確認表・提出直前チェックリスト | [`checklists/ch9_ch10_checklists.md`](./checklists/ch9_ch10_checklists.md) | 11 列計測表、参考計測表、5 列確認工数表、提出直前チェックリスト |
| 更新通知・次巻のご案内（通知登録入口） | [`#更新通知次巻のご案内`](#更新通知次巻のご案内) | メーリングリスト（`samurai mail` 基盤）・公開ページ・記事配信先 |

## 検証版・環境

| 項目 | 検証値 |
|---|---|
| Whisker / `whisker-cli` | `0.18.1`（`https://github.com/mathrunet/whisker` rev `397b4de6df951eadc1574d7a604eb9bb57024662`） |
| モジュール版 | `whisker-router 0.14.6` / `whisker-input 0.14.7` / `whisker-local-store 0.14.7` / `whisker-haptics 0.14.7` / `ureq 3` |
| Rust ツールチェイン | `rustc 1.94.1`（`aarch64-apple-darwin`, `aarch64-apple-ios-sim`, `aarch64-linux-android`） |
| 検証ホスト | Apple Silicon Mac（macOS 27.2 / Xcode 27.2 / OpenJDK 17 / Android SDK & NDK） |
| 確認済み候補ソース（第 9〜10 章） | `shopping_memo/` コミット `2079284689300b254d4cd0357d6c93b77e9ad851`（2026-11-28 検証）。共通 `cargo test` 5 件、iOS Simulator Release `.app` の起動・追加（「牛乳」）・チェック・復元、Android AVD Release APK（`4,876,376 B`・SHA-256 `8ed1242a...15a9cc4`）の起動・追加（`gyunyu`）・チェック・完全終了後復元、Android Release AAB（`5,228,480 B`・SHA-256 `8a6cdf24...51d214cb`）の署名検証を確認済み。iOS 署名済み IPA・実機確認・実機振動は未確認 |

## OS 差と回避策（検証版 `0.18.1`）

| 項目 | iOS / Android の差・現象 | 回避策（サンプル反映済み） |
|---|---|---|
| `Router` の画面描画（第 6 章） | `Router(routes: tree)` だけではコンパイル・テストを通っても両 OS で白画面になる | `use whisker_router::render::{Outlet, Router, use_navigator};` を読み込み、`Router(routes: tree) { Outlet {} }` と子要素に `Outlet {}` を置く（`shopping_memo/src/lib.rs` 反映済み） |
| iOS Deployment Target | Xcode 27.2 のシミュレータで雛形既定 `deployment_target("13.0")` が範囲外になる場合がある | `whisker.rs` で `.deployment_target("15.0")` を指定する |
| 両 OS 同時ホットリロード | 検証版は Android の接続先ポートが `9876` 固定で、単一作業フォルダでは `gen/` が競合しやすい | `shopping_memo/`（iOS: `--bind 127.0.0.1:9877`）と `shopping_memo_android/`（Android: `--bind 127.0.0.1:9876`）に分離し、`src/lib.rs` を同期する |
| `whisker-haptics` プラグイン登録 | ドキュメント記載の `\|c\| c` では `E0308`（`expected (), found &mut WhiskerHapticsConfig`）になる | `whisker.rs` で `app.plugin::<WhiskerHaptics>(\|_\| {});` と `()` を返す |
| `Show` マクロ条件 | シグナルを直接渡すと `WhenFn` 不一致でコンパイルエラーになる | `Show(when: move \|\| has_preview.get())` のようにクロージャを渡す |
| ローカル検証 URL（第 7 章） | iOS シミュレータは `127.0.0.1`、Android AVD からホスト Mac は `10.0.2.2` | `adb reverse tcp:8000 tcp:8000` で両 OS とも `http://127.0.0.1:8000/breakfast.json` に統一する（リリース時は公開 HTTPS URL へ戻す） |
| `whisker build ipa` の出力上書き | `ad-hoc` と `app-store-connect` が同じ `export/<ProductName>.ipa` へ出力される | 先に `--method ad-hoc` を書き出して `ad-hoc/` へ `mv` 退避し、続けて既定の `app-store-connect` を `app-store-connect/` へ `cp` 保管する |
| 触覚フィードバック | シミュレータ・エミュレータ・非対応端末では物理振動しない | 状態更新と保存を触覚呼び出しより先に完了させ、触覚の `Err` は握りつぶして表示・保存を継続する |

## 使い方

```sh
cd shopping_memo
cargo check
cargo check --features whisker-config --bin whisker-config
cargo test
```

> 補足: 署名鍵や `credentials/` はリポジトリに含めていません。配布用ビルドを行う前に、`whisker.rs` の識別子をご自身のドメイン（逆ドメイン形式）へ変更し、`whisker credential ios` / `whisker credential android` で署名設定を登録してください。

## 更新通知・次巻のご案内

Pre-alpha である Whisker の仕様変更アップデート、新バージョンでの再実測レポート、および「mathru の AI 時代の開発手法シリーズ」の次巻（Rust / Flutter / Masamune 等）のお知らせは、以下の窓口から受け取れます。

- **メーリングリスト（`samurai mail` 基盤・フォーム ID: `whisker_ai_mobile_intro`）**:
  - 書籍案内・メーリングリスト入口: [mathru.net メーリングリスト対応書籍一覧](https://mathru.net/ja/tag/MailingList/) ／ [mathru.net 書籍一覧](https://mathru.net/ja/books/)
  - 配信内容: Whisker の仕様変更・回避策アップデート、再実測レポート、シリーズ続刊の公開通知（配信解除は各メール末尾のリンクから随時可能）
- **随時公開の関連技術記事・フォロー窓口**:
  - [Zenn（@mathru）](https://zenn.dev/mathru) ／ [Qiita（@mathru）](https://qiita.com/mathru) ／ [note（mathru）](https://note.com/mathru) ／ [X（@mathru）](https://x.com/mathru)
  - [Amazon 著者ページ（広瀬マサル）](https://www.amazon.co.jp/~/e/B0GYDTDP7D)
- **お問い合わせ窓口**: `support@mathru.net`
