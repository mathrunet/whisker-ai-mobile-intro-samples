fn main() {
    whisker::store::run(|store| {
        store.playstore(|p| {
            p.details(|d| {
                d.default_language("ja-JP")
                    .contact_email("support@mathru.net")
                    .contact_website("https://mathru.net/ja/");
            });
            p.listing("ja-JP", |l| {
                l.title("買いものメモ")
                    .short_description("追加・チェック・保存を迷わず使える買いものメモ")
                    .full_description(
                        "商品名を追加し、購入済みチェックと残り件数を手元で管理できるシンプルな買いものメモです。定番の買い物テンプレート取得と端末内保存に対応しています。",
                    );
            });
            p.release(|r| {
                r.release_notes("ja-JP", "初回リリース（0.1.0）");
            });
        });

        store.appstore(|a| {
            a.app(|app| {
                app.primary_locale("ja")
                    .content_rights_declaration("DOES_NOT_USE_THIRD_PARTY_CONTENT");
            });
            a.app_info(|i| {
                i.primary_category("SHOPPING");
                i.locale("ja", |l| {
                    l.name("買いものメモ")
                        .subtitle("迷わず使える買い物チェック")
                        .privacy_policy_url("https://mathru.net/privacy");
                });
            });
            a.version(|v| {
                v.copyright("2026 Masaru Hirose")
                    .release_type("MANUAL");
                v.locale("ja", |l| {
                    l.description(
                        "商品名を追加し、購入済みチェックと残り件数を手元で管理できるシンプルな買いものメモです。",
                    )
                    .keywords("買いもの,メモ,チェックリスト,買い物")
                    .support_url("https://mathru.net/ja/");
                });
            });
            a.review_detail(|r| {
                r.contact_email("support@mathru.net")
                    .demo_account_required(false)
                    .notes("アカウント登録不要。初回起動後に「＋ 追加」から商品を追加し、一覧タップで購入済みを切り替えられます。");
            });
            a.beta_build(|b| {
                b.locale("ja", |l| {
                    l.whats_new("初回テストビルド（0.1.0 / build 1）");
                });
            });
        });
    });
}
