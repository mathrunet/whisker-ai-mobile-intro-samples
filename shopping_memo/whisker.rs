use whisker_haptics::WhiskerHaptics;

fn main() {
    whisker_cng::run(|app| {
        app.name("Shopping Memo")
            .bundle_id("net.mathru.shoppingmemo")
            .background("#FFFFFF")
            .version("0.1.0")
            .build_number(1);

        app.plugin::<WhiskerHaptics>(|_| {});

        app.android(|a| {
            a.package("net.mathru.shoppingmemo")
                .application_id("net.mathru.shoppingmemo")
                .launcher_activity(".MainActivity")
                .min_sdk(24)
                .target_sdk(34);
        });

        app.ios(|i| {
            i.bundle_id("net.mathru.shoppingmemo")
                .scheme("Shopping Memo")
                .deployment_target("15.0");
        });
    });
}
