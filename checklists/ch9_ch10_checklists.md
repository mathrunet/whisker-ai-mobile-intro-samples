# 第9〜10章 動作確認・計測・提出直前チェックリスト

本書（『AIエージェントで作る Whisker モバイルアプリ入門（仮）』）の第 9 章・第 10 章で手元の記録にそのまま複製して使える確認表です。

---

## 第 9 章: 著者の実測表（11 列・完全版）

2026-11-25、Mac（Apple Silicon、macOS 27.2、`rustc 1.94.1`）で計測した全 11 列の実測記録です。Whisker と CLI は `0.18.1`（`397b4de6df951eadc1574d7a604eb9bb57024662`）、Flutter は `3.47.8`（Dart `3.13.7`）で、Android は同一の RSA-2048 アップロード鍵で署名しました。書籍本文（第 9 章 9.2）では主要値中心の 5 列に要約し、詳細 11 列と脚注はこちらに収録しています。

実機が必要な欄（⑨〜⑪）と iOS 署名済み IPA（⑧）は未測定のまま保ち、仮想環境（iOS Simulator Release `.app`）で実測した起動時間と容量は直下の「著者の参考計測表」へ分離して記録しています。

| ①対象ID | ②区分 | ③対象画面 | ④環境・実行先 | ⑤FW/SDK版・rev | ⑥構成・範囲・日 | ⑦観測・集計 | ⑧署名済み配布容量 | ⑨導入後容量 | ⑩T0→T1_initial | ⑪T0→T1_list |
|---|---|---|---|---|---|---|---|---|---|---|
| `whisker-app` | 同機能 | 一覧 | Mac／Android arm64-v8a | `whisker 0.18.1` (`397b4de6`) | Release／全機能／2026-11-25 | `stat -f "%z"` | APK 4,889,560 B／AAB 5,243,702 B | 未測定¹ | 未測定¹ | 未測定¹ |
| `whisker-template` | 公式雛形 | カウンター | Mac／Android arm64-v8a | `whisker 0.18.1` (`397b4de6`) | Release／生成直後／2026-11-25 | 同上 | APK 3,327,120 B／AAB 3,435,628 B | 未測定¹ | 未測定¹ | 該当なし² |
| `whisker-app` | 同機能 | 一覧 | Mac／iOS | `whisker 0.18.1` (`397b4de6`) | Release／全機能／2026-11-25 | 未測定³ | 未測定³ | 未測定¹ | 未測定¹（参考値は下表） | 未測定¹（参考値は下表） |
| `whisker-template` | 公式雛形 | カウンター | Mac／iOS | `whisker 0.18.1` (`397b4de6`) | Release／生成直後／2026-11-25 | 未測定³ | 未測定³ | 未測定¹ | 未測定¹（参考値は下表） | 該当なし² |
| `flutter-template` | 公式雛形 | カウンター | Mac／Android arm64-v8a（APK）・複数ABI（AAB） | `Flutter 3.47.8` / `Dart 3.13.7` | Release／生成直後／2026-11-25 | `stat -f "%z"` | APK 15,503,082 B／AAB 44,303,913 B | 未測定¹ | 未測定¹ | 該当なし² |
| `flutter-app`・`swift-app`・`kotlin-app` | 同機能 | 一覧 | 対象未作成 | — | — | — | 未測定⁴ | 未測定⁴ | 未測定⁴ | 未測定⁴ |
| `swift-template`・`kotlin-template` | 公式雛形 | 測定時に記録 | iOS／Android | — | — | — | 未測定⁵ | 未測定⁵ | 未測定⁵ | 該当なし² |

- ¹ 実機なし（iOS は登録済み実機なし）。仮想環境の参考計測値は直下の「著者の参考計測表」へ分離記録。
- ² 雛形に一覧なし。
- ³ チーム API キーなし。
- ⁴ 同機能実装なし。
- ⁵ 当該雛形の測定なし。
- 配布物内の主要ライブラリ: Whisker 雛形の `libshopping_memo.so` が `1.43 MB`、Flutter 雛形の `libflutter.so` が `11.76 MB`、`libapp.so` が `3.21 MB`。

### 著者の参考計測表（仮想環境: iOS Simulator Release `.app` の容量とコールド起動時間）

2026-11-28、Mac（Apple Silicon、macOS 27.2、`rustc 1.94.1`、Xcode 27.2）と `whisker 0.18.1`（`397b4de6df951eadc1574d7a604eb9bb57024662`）で、`iPhone 17 Pro Simulator / iOS 27.2` 向けにホットリロードなしの Release `.app`（`arm64`）をビルドして計測した参考記録です。

- **対象ソース**: `whisker-app` は本リポジトリ `shopping_memo/` のコミット `2079284689`、`whisker-template` は `whisker new` 生成直後（`rev 397b4de6` 固定、Xcode 27.2 準拠で `deployment_target("15.0")` に揃え）です。
- **観測・集計方法**: 毎回 `xcrun simctl terminate` で完全終了してホーム画面へ戻り、`xcrun simctl io recordVideo`（60 Hz 間隔のフレーム PTS を `ffprobe` で抽出）で画面を録画しました。アプリアイコンのタップで起動アニメーションが始まる最初のフレームを `T0`、対象画面の初回描画完了フレームを `T1` とし、ウォームアップ 1 回を除外した 5 回連続計測の中央値を算出しました。
- **実機値との区別**: 本表は仮想環境（Simulator）の参考値です。実機の導入後容量・コールド起動時間および iOS 署名済み IPA は引き続き未測定です。

| 対象ID | OS・実行先・構成・形式・日 | 対象画面と初期状態 | `.app` 容量（`du -sk`） | `T0→T1_initial`（5回と中央値） | `T0→T1_list`（5回と中央値） |
|---|---|---|---|---|---|
| `whisker-template` | iOS Simulator（`iPhone 17 Pro / iOS 27.2`）／Release `.app`（`arm64`・署名なし）／2026-11-28 | カウンター画面（`0`・`-1`・`+1`） | `2,780 KB`（2.71 MiB） | **中央値 `523.3 ms`**（5回: `526.7, 523.3, 531.7, 511.7, 505.0 ms`） | `該当なし（公式雛形に一覧画面なし）` |
| `whisker-app` | 同上（候補ソース `shopping_memo/` `2079284689`）／2026-11-28 | 初期画面＝保存 0 件（`買いものメモ`・`残り 0 件`・`＋ 追加`）／復元一覧＝保存 3 件（`[✓] 牛乳`・`[ ] 卵`・`[ ] 食パン`・`残り 2 件`） | `4,612 KB`（4.50 MiB） | **中央値 `513.3 ms`**（5回: `531.7, 513.3, 510.0, 530.0, 510.0 ms`） | **中央値 `515.0 ms`**（5回: `553.3, 513.3, 526.7, 515.0, 513.3 ms`） |

### 比較・差分表（5 列）

| 比較種別 | 対象 ID の組 | 指標 | 差／比較未成立 | 成立範囲 |
|---|---|---|---|---|
| 雛形 | `whisker-template` 対 `flutter-template` | Android Release APK | −12,175,962 B | 同一 ABI・鍵。AAB は ABI 数が異なる |
| 機能上乗せ（配布物） | `whisker-app` − `whisker-template` | Android Release APK／AAB | +1,562,440 B／+1,808,074 B | 同一 ABI・鍵。実機起動差は未測定 |
| 機能上乗せ（仮想参考） | `whisker-app` − `whisker-template` | iOS Simulator Release `.app` 容量／`T0→T1_initial` | +1,832 KB／−10.0 ms | 同一 Simulator・Release `arm64`。起動差は 5 回の揺らぎ（10〜27 ms）の範囲内（参考値） |
| 同機能 | `whisker-app` 対 `flutter-app`・`swift-app`・`kotlin-app` | 同じ容量指標・復元起動（`T0→T1_list`） | 比較未成立 | 比較側未作成。実機起動と iOS IPA も未測定 |

---

## 第 9 章: 著者の両 OS 通し確認・確認工数記録（同一候補版）

2026-11-28、本リポジトリ `shopping_memo/` の同一候補ソース（コミット `2079284689`、`whisker 0.18.1` rev `397b4de6`、`rustc 1.94.1`、Release 構成・ホットリロードなし）に対して、共通テストと仮想両 OS の操作 1・2 を計時した記録です。

- **対象端末／ランタイム・ビルド種別**:
  - **共通確認**: Mac（Apple Silicon、macOS 27.2、`rustc 1.94.1`）、`cargo test`（5 項目）
  - **iOS 確認（仮想環境）**: `iPhone 17 Pro Simulator / iOS 27.2`、Release `.app`（`arm64`、未署名）。操作 2 の通信遮断は Mac 本体の通信を止めずに `SIMCTL_CHILD_HTTPS_PROXY=http://127.0.0.1:9` で `ureq` の外部通信を遮断して再現（観測エラー: `取得できませんでした: io: Connection refused (os error 61)`）。
  - **Android 確認（仮想環境）**: `AVD Medium_Phone_API_36.1 / Android 16 (API 36)`、Release 署名済み APK（`arm64-v8a`、`4,876,376 B`、`aapt2`・`apksigner` 検証済み）。操作 1 の商品名入力は ADB `input text` 仕様により `gyunyu` を使用。操作 2 の通信遮断は `adb shell svc wifi disable && svc data disable` で実施（観測エラー: `取得できませんでした: io: failed to lookup address information: No address associated with hostname`）。
- **初期状態**: 両 OS とも保存データ消去済み（0 件、`残り 0 件`）。
- **計時対象外として除外した作業（事前準備）**: `cargo test --no-run` 初回コンパイル（`9.9 秒`）、iOS Simulator 再導入・初期データ消去（`1.6 秒`）、Android AVD 起動・APK 導入・`pm clear`（`32.5 秒`）。
- **項目内訳**:
  - 共通 5 項目: 空白入力拒否・トリム、保存復元・破損 JSON 回収、定番テンプレート重複除外マージ、不正/空テンプレート拒否、デスクトップ触覚 no-op・解除スキップ
  - 各 OS 操作 1（4 項目）: オンライン追加（`残り 1 件`）、購入済みチェック（`残り 0 件`）、完全終了・再起動、再起動後の商品名・チェック状態復元
  - 各 OS 操作 2（4 項目）: 通信断での定番テンプレート取得エラー表示・無クラッシュ、エラー後の既存一覧保持、空白のみ入力の拒否案内と画面維持、キャンセル復帰後の件数不変

| 対象 ID | 共通確認 項目数／時間 | iOS 操作1・2合否／項目数／時間 | Android 操作1・2合否／項目数／時間 | 合計／差分／別記 |
|---|---|---|---|---|
| `whisker-app`（候補 `2079284689`） | 5件合格／`0.28秒`（3回 `[0.531, 0.275, 0.282]` 秒の中央値、ランナー `0.00s`、結果確認込み約5秒） | 仮想: 操作1合格（4項目・`21.6秒`）・操作2合格（4項目・`22.2秒`）／計8項目・`43.9秒`（実機は未接続で未測定） | 仮想: 操作1合格（4項目・`36.1秒`）・操作2合格（4項目・`39.5秒`）／計8項目・`75.6秒`（実機は未接続で未測定） | 仮想合計: 21項目・`119.8秒`（約2分0秒、自動操作・ログ採取含む。確認記入込み目安約2分5秒）／実機合計: 未測定（実機未接続）／差分: 比較未成立（他FW同機能実装なし）／不具合0件・中断なし／非対応環境での触覚スキップは単体テストと8.3で確認、**iOS・Androidとも実機振動は未確認** |
| `flutter-app` | 実装なし | 実装なし | 実装なし | 比較未成立（同機能実装なし） |
| `swift-app` | 該当なし／0件 | 実装なし | 対象外 | 比較未成立（同機能実装なし） |
| `kotlin-app` | 該当なし／0件 | 対象外 | 実装なし | 比較未成立（同機能実装なし） |
| `whisker-template`・`flutter-template`・`swift-template`・`kotlin-template` | ※ | ※ | ※ | ※ |

※ 比較不可／未計測（理由：公式雛形のみで対象機能なし）。

---

## 第 9 章: 読者の計測表（11 列・記入用）

OS・成果物形式（iOS `ad-hoc` IPA / `app-store-connect` IPA、Android Release APK / AAB）ごとに行を複製して記録します。署名や実機が揃っていない欄は、著者表の値を写さず「未測定（理由）」と参照先を残します。Simulator の `.app` や未署名 APK は下の「参考計測表」へ分けます。

| ①対象ID | ②区分 | ③対象画面 | ④環境・実行先 | ⑤FW/SDK版・rev | ⑥構成・範囲・日 | ⑦観測・集計 | ⑧署名済み配布容量 | ⑨導入後容量 | ⑩T0→T1_initial | ⑪T0→T1_list |
|---|---|---|---|---|---|---|---|---|---|---|
| `whisker-template` | 公式雛形 | カウンター | 記入 | `whisker 0.18.1` (`397b4de6`) | Release／生成直後／YYYY-MM-DD | `stat -f "%z"`／60fps 5回中央値 | 形式・バイト数 | 本体容量 | 中央値 | 該当なし（一覧なし） |
| `whisker-app` | 同機能 | 一覧 0件／復元3件 | 記入 | `whisker 0.18.1` (`397b4de6`) | Release／全機能／YYYY-MM-DD | 同上 | 形式・バイト数 | 本体容量 | 中央値 | 中央値 |

### 読者の参考計測表（署名・実機なしの手元値・記入用）

| 対象ID | OS・実行先 | 構成・形式・署名・日 | 容量の定義・値 | 観測・集計 | 初期画面（`T0→T1_initial`） | 復元一覧（`T0→T1_list`） |
|---|---|---|---|---|---|---|
| `whisker-template` | 記入 | Release／Simulator `.app` または未署名 APK／YYYY-MM-DD | 記入 | 記入 | 中央値 | 該当なし（一覧なし） |
| `whisker-app` | 記入 | Release／Simulator `.app` または未署名 APK／YYYY-MM-DD | 記入 | 記入 | 中央値 | 中央値 |

---

## 第 9 章: 読者の両 OS 通し確認・確認工数表（5 列・記入用）

各行に版・コミット・端末・OS 版・Release と実機／仮想の別・担当者・日付・初期件数・通信状態・テストコマンドを添えます。

- **操作 1（追加・チェック・復元）**: オンラインで「牛乳」を追加 → 購入済みにチェック → 残件数減 → 完全終了・再起動後も商品とチェック状態が復元される。
- **操作 2（通信断・入力の例外）**: オフラインで定番テンプレート取得 → エラー表示・クラッシュなし・一覧維持 → 空白入力拒否・キャンセルで件数不変。

| 対象 ID | 共通確認 項目数／時間 | iOS 操作1・2合否／項目数／時間 | Android 操作1・2合否／項目数／時間 | 合計／差分／別記 |
|---|---|---|---|---|
| `whisker-app` | ○項目／○秒（例: `cargo test` 5件） | 各合否／○項目／○分 | 各合否／○項目／○分 | 合計／比較先と差分／触覚（対応実機・非対応環境）・不具合・中断 |
| `比較対象ID（例: flutter-app）` | ○項目／○秒 | 各合否／○項目／○分 | 各合否／○項目／○分 | 合計／対 `whisker-app` 差分（比較不可は理由）／別記 |

---

## 第 10 章: 著者の配布用成果物・起動復元確認記録（候補 `2079284689`・2026-11-28）

第 9 章 9.2 参考計測・9.3 通し確認と同じ候補ソース `shopping_memo/` コミット **`2079284689`**（完全ハッシュ `2079284689300b254d4cd0357d6c93b77e9ad851`、`Router(routes: tree) { Outlet {} }` 描画修正済み、`whisker 0.18.1` rev `397b4de6`・`rustc 1.94.1`・OpenJDK 17）での配布用ビルド・署名照合・起動復元確認の記録です。

| OS・用途 | 候補・識別子・版 | 署名方式 | 実測保管先／想定出力先 | 検証結果（2026-11-28 実測） |
|---|---|---|---|---|
| iOS 実機確認用（IPA） | `2079284689` / `net.mathru.shoppingmemo` / `0.1.0 (1)` | `ad-hoc` | 想定: `target/whisker/ios-release/shopping_memo/ad-hoc/Shopping Memo-ad-hoc.ipa` | **未生成（exit 1）**: チーム API キー・登録済み iPhone UDID が執筆環境にないため `xcodebuild archive` 前で停止 |
| iOS ストア提出用（IPA） | `2079284689` / `net.mathru.shoppingmemo` / `0.1.0 (1)` | `app-store-connect` | 想定: `target/whisker/ios-release/shopping_memo/app-store-connect/Shopping Memo-app-store-connect.ipa` | **未生成（exit 1）**: 同上 |
| Android 実機確認用（APK） | `2079284689` / `net.mathru.shoppingmemo` / `0.1.0 (1)` | RSA-2048 / APK Signature Scheme v2 | 実測: `gen/android/app/build/outputs/apk/release/app-release.apk`（`4,876,376 B`、SHA-256 `8ed1242a7018c099ec0f6eb67ffd67bebfe94e4c95123319880f0fa8e15a9cc4`） | **合格（exit 0）**: `aapt2`・`apksigner` 照合済み。AVD（`Medium_Phone_API_36.1 / Android 16 API 36`）で初回導入・`pm clear`（0 件）→ 一覧表示 → `gyunyu` 追加（残り 1 件）→ チェック（`[✓] gyunyu`・残り 0 件）→ `am force-stop`（`pidof` 空）→ ホーム画面ドックの `Shopping Memo` アイコンから再起動し `[✓] gyunyu`・残り 0 件の復元を確認（実機接続・実機振動は未確認で保留） |
| Android ストア提出用（AAB） | `2079284689` / `net.mathru.shoppingmemo` / `0.1.0 (1)` | SHA256withRSA / 2048 bit | 実測: `gen/android/app/build/outputs/bundle/release/app-release.aab`（`5,228,480 B`、SHA-256 `8a6cdf248411ae3300d71caf5bd2623cd19b6cde025e7e7f8969542551d214cb`） | **合格（exit 0）**: `bundletool dump manifest`（`package="net.mathru.shoppingmemo"`, `versionName="0.1.0"`, `versionCode="1"`）および `jarsigner -verify`（`CN=net.mathru.shoppingmemo upload key, O=whisker`）を確認 |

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
