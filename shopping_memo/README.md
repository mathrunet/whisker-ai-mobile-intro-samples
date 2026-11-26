# 完成版「買いものメモ」サンプル（`shopping_memo`）

第 1〜10 章を通して完成させる「買いものメモ」の検証済みソース一式です。

- **検証版**: `whisker 0.18.1`（`mathrunet/whisker` rev `397b4de6df951eadc1574d7a604eb9bb57024662`）、`rustc 1.94.1`
- **含まれる機能**: 一覧表示・購入済みトグル・残件数 `computed`・2 画面遷移（`whisker-router`）・入力検証（`whisker-input`）・端末内永続保存（`whisker-local-store`）・HTTPS 定番テンプレート取得と失敗分離（`ureq`）・購入時触覚フィードバック（`whisker-haptics`）
- **ファイル構成**:
  - `Cargo.toml` / `Cargo.lock`: 依存クレートと検証コミット固定
  - `whisker.rs`: アプリ識別子（`bundle_id` / `application_id`）・`version`・`build_number`・`WhiskerHaptics` プラグイン登録
  - `store.rs`: Google Play（`playstore`）と App Store Connect（`appstore`）のストア別掲載情報定義
  - `src/lib.rs`: アプリ本体と単体テスト 5 件

## ローカル検証コマンド

```sh
cargo check
cargo check --features whisker-config --bin whisker-config
cargo test
```

配布ビルドを実行する際は、`whisker.rs` の `net.mathru.shoppingmemo` をご自身の固有 ID へ書き換えたうえで、`whisker credential android` / `whisker credential ios` を実行してください。
