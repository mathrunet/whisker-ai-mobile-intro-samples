# 第9〜10章 動作確認・計測・提出直前チェックリスト

本書（『AIエージェントで作る Whisker モバイルアプリ入門（仮）』）の第 9 章・第 10 章で手元の記録にそのまま複製して使える確認表です。

---

## 第 9 章: 著者の実測表（11 列・完全版）

2026-11-25、Mac（Apple Silicon、macOS 27.2、`rustc 1.94.1`）で計測した全 11 列の実測記録です。Whisker と CLI は `0.18.1`（`397b4de6df951eadc1574d7a604eb9bb57024662`）、Flutter は `3.47.8`（Dart `3.13.7`）で、Android は同一の RSA-2048 アップロード鍵で署名しました。書籍本文（第 9 章 9.2）では主要値中心の 5 列に要約し、詳細 11 列と脚注はこちらに収録しています。

| ①対象ID | ②区分 | ③対象画面 | ④環境・実行先 | ⑤FW/SDK版・rev | ⑥構成・範囲・日 | ⑦観測・集計 | ⑧署名済み配布容量 | ⑨導入後容量 | ⑩T0→T1_initial | ⑪T0→T1_list |
|---|---|---|---|---|---|---|---|---|---|---|
| `whisker-app` | 同機能 | 一覧 | Mac／Android arm64-v8a | Whisker | Release／全機能／上記日 | `stat -f "%z"` | APK 4,889,560 B／AAB 5,243,702 B | 未測定¹ | 未測定¹ | 未測定¹ |
| `whisker-template` | 公式雛形 | カウンター | Mac／Android arm64-v8a | Whisker | Release／生成直後／上記日 | 同上 | APK 3,327,120 B／AAB 3,435,628 B | 未測定¹ | 未測定¹ | 該当なし² |
| `whisker-app` | 同機能 | 一覧 | Mac／iOS | Whisker | Release／全機能／上記日 | 未測定³ | 未測定³ | 未測定¹ | 未測定¹ | 未測定¹ |
| `whisker-template` | 公式雛形 | カウンター | Mac／iOS | Whisker | Release／生成直後／上記日 | 未測定³ | 未測定³ | 未測定¹ | 未測定¹ | 該当なし² |
| `flutter-template` | 公式雛形 | カウンター | Mac／Android arm64-v8a（APK）・複数ABI（AAB） | Flutter | Release／生成直後／上記日 | `stat -f "%z"` | APK 15,503,082 B／AAB 44,303,913 B | 未測定¹ | 未測定¹ | 該当なし² |
| `flutter-app`・`swift-app`・`kotlin-app` | 同機能 | 一覧 | 対象未作成 | — | — | — | 未測定⁴ | 未測定⁴ | 未測定⁴ | 未測定⁴ |
| `swift-template`・`kotlin-template` | 公式雛形 | 測定時に記録 | iOS／Android | — | — | — | 未測定⁵ | 未測定⁵ | 未測定⁵ | 該当なし² |

- ¹ 実機なし（iOS は登録済み実機なし）。
- ² 雛形に一覧なし。
- ³ チーム API キーなし。
- ⁴ 同機能実装なし。
- ⁵ 当該雛形の測定なし。
- 配布物内の主要ライブラリ: Whisker 雛形の `libshopping_memo.so` が `1.43 MB`、Flutter 雛形の `libflutter.so` が `11.76 MB`、`libapp.so` が `3.21 MB`。

### 比較・差分表（5 列）

| 比較種別 | 対象 ID の組 | 指標 | 差／比較未成立 | 成立範囲 |
|---|---|---|---|---|
| 雛形 | `whisker-template` 対 `flutter-template` | Android Release APK | −12,175,962 B | 同一 ABI・鍵。AAB は ABI 数が異なる |
| 機能上乗せ | `whisker-app` − `whisker-template` | Android Release APK／AAB | +1,562,440 B／+1,808,074 B | 同一 ABI・鍵。起動差は未測定 |
| 同機能 | `whisker-app` 対 `flutter-app`・`swift-app`・`kotlin-app` | 同じ容量指標・復元起動 | 比較未成立 | 比較側未作成。起動と iOS IPA も未測定 |

---

## 第 9 章: 読者の計測表（11 列）

OS・成果物形式（iOS `ad-hoc` IPA / `app-store-connect` IPA、Android Release APK / AAB）ごとに行を複製して記録します。署名や実機が揃っていない欄は、著者表の値を写さず「未測定（理由）」と参照先を残します。Simulator の `.app` や未署名 APK は下の「参考計測表」へ分けます。

| ①対象ID | ②区分 | ③対象画面 | ④環境・実行先 | ⑤FW/SDK版・rev | ⑥構成・範囲・日 | ⑦観測・集計 | ⑧署名済み配布容量 | ⑨導入後容量 | ⑩T0→T1_initial | ⑪T0→T1_list |
|---|---|---|---|---|---|---|---|---|---|---|
| `whisker-template` | 公式雛形 | カウンター | 記入 | `whisker 0.18.1` (`397b4de6`) | Release／生成直後／YYYY-MM-DD | `stat -f "%z"`／60fps 5回中央値 | 形式・バイト数 | 本体容量 | 中央値 | 該当なし（一覧なし） |
| `whisker-app` | 同機能 | 一覧 0件／復元3件 | 記入 | `whisker 0.18.1` (`397b4de6`) | Release／全機能／YYYY-MM-DD | 同上 | 形式・バイト数 | 本体容量 | 中央値 | 中央値 |

### 参考計測表（署名・実機なしの手元値）

| 対象ID | OS・実行先 | 構成・形式・署名・日 | 容量の定義・値 | 観測・集計 | 初期画面（`T0→T1_initial`） | 復元一覧（`T0→T1_list`） |
|---|---|---|---|---|---|---|
| `whisker-template` | 記入 | Release／Simulator `.app` または未署名 APK／YYYY-MM-DD | 記入 | 記入 | 中央値 | 該当なし（一覧なし） |
| `whisker-app` | 記入 | Release／Simulator `.app` または未署名 APK／YYYY-MM-DD | 記入 | 記入 | 中央値 | 中央値 |

---

## 第 9 章: 両 OS 通し確認・確認工数表（5 列）

各行に版・コミット・端末・OS 版・Release と実機／仮想の別・担当者・日付・初期件数・通信状態・テストコマンドを添えます。

- **操作 1（追加・チェック・復元）**: オンラインで「牛乳」を追加 → 購入済みにチェック → 残件数減 → 完全終了・再起動後も商品とチェック状態が復元される。
- **操作 2（通信断・入力の例外）**: オフラインで定番テンプレート取得 → エラー表示・クラッシュなし・一覧維持 → 空白入力拒否・キャンセルで件数不変。

| 対象 ID | 共通確認 項目数／時間 | iOS 操作1・2合否／項目数／時間 | Android 操作1・2合否／項目数／時間 | 合計／差分／別記 |
|---|---|---|---|---|
| `whisker-app` | ○項目／○秒（例: `cargo test` 5件） | 各合否／○項目／○分 | 各合否／○項目／○分 | 合計／比較先と差分／触覚（対応実機・非対応環境）・不具合・中断 |
| `比較対象ID（例: flutter-app）` | ○項目／○秒 | 各合否／○項目／○分 | 各合否／○項目／○分 | 合計／対 `whisker-app` 差分（比較不可は理由）／別記 |

---

## 第 10 章: 提出直前チェックリスト（実習完了の到達点）

### 1. 設定・識別子・版（`whisker.rs` / `store.rs`）

- [ ] `whisker.rs` の iOS Bundle ID / Android Application ID が仮 ID（`com.example.*` 等）のままではなく固有 ID に設定されている。
- [ ] `whisker.rs` の `version` と `build_number` が第 9 章合格版（コミット・確認表）と一致している。
- [ ] `store.rs` に App Store Connect（`app_info`・`version`・`review_detail`・`beta_build`）と Google Play（`details`・`listing`・`release`）の掲載情報が整理されている。

### 2. 4 成果物の生成・区別保管・署名照合

| OS | 用途 | コマンド | 署名方式 | 保管先パス | 識別子・版・署名照合 |
|---|---|---|---|---|---|
| iOS | 実機確認用 | `whisker build ipa --method ad-hoc` | `ad-hoc`（`mv` 退避） | `target/whisker/ios-release/<package>/ad-hoc/<ProductName>-ad-hoc.ipa` | [ ] 確認済 / 未実施（理由: ） |
| iOS | ストア提出用 | `whisker build ipa` | `app-store-connect`（`cp` 保管） | `target/whisker/ios-release/<package>/app-store-connect/<ProductName>-app-store-connect.ipa` | [ ] 確認済 / 未実施（理由: ） |
| Android | 実機確認用 | `whisker build apk` | リリース署名付き APK | `gen/android/app/build/outputs/apk/release/app-release.apk` | [ ] 確認済 / 未実施（理由: ） |
| Android | ストア提出用 | `whisker build appbundle` | リリース署名済み AAB | `gen/android/app/build/outputs/bundle/release/app-release.aab` | [ ] 確認済 / 未実施（理由: ） |

### 3. 実機初回インストールと復元照合（①〜⑥）

`whisker-local-store` は端末間非同期のため、保存データなしの状態から同一実機で照合します。

- [ ] ① 実機確認用ビルドを初回インストールし、ホーム画面アイコンから起動する。
- [ ] ② 「牛乳」を追加する。
- [ ] ③ 購入済みにチェックし、残件数が減ることを確認する。
- [ ] ④ アプリをタスク一覧から完全終了する。
- [ ] ⑤ 同一実機でホーム画面アイコンから再起動する。
- [ ] ⑥ 「牛乳」と購入済みチェック状態が復元されていることを照合する。

### 4. セキュリティ最終点検

- [ ] 平文の秘密鍵・`.p8`・キーストア・パスワード・age 復号鍵（`AGE-SECRET-KEY-...`）がリポジトリへ未混入である（`git status` / `git diff` で確認）。
- [ ] age 復号鍵をパスワードマネージャー（および CI 利用時は `WHISKER_CREDENTIALS_KEY` シークレット）へ別保管済みである。
