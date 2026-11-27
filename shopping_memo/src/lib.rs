//! Completed "買いものメモ" sample app (Whisker 0.18.1 / rev 397b4de6).

use serde::{Deserialize, Serialize};
use whisker::css::{AlignItems, Color, Display, FlexDirection, FontWeight, JustifyContent};
use whisker::prelude::*;
use whisker::runtime::view::Element;
use whisker_haptics::{ImpactStyle, WhiskerHaptics};
use whisker_input::Input;
use whisker_local_store::WhiskerLocalStore;
use whisker_router::render::{Outlet, Router, use_navigator};
use whisker_router::routes;

pub const STORAGE_KEY: &str = "shopping_memo_items_v1";
pub const TEMPLATE_URL: &str = "https://raw.githubusercontent.com/mathrunet/whisker-ai-mobile-intro-samples/e5965e38a927d11475a14a7e0ae6c3ea75b48309/breakfast.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShoppingItem {
    pub id: u64,
    pub name: String,
    pub done: bool,
}

impl Default for ShoppingItem {
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            done: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TemplatePack {
    pub title: String,
    pub items: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchState {
    Idle,
    Loading,
    Preview(TemplatePack),
    Error(String),
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub items: RwSignal<Vec<ShoppingItem>>,
    pub next_id: RwSignal<u64>,
    pub fetch_state: RwSignal<FetchState>,
}

pub fn normalize_item_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn parse_saved_items(raw: Option<&str>) -> Vec<ShoppingItem> {
    let Some(json) = raw else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<ShoppingItem>>(json).unwrap_or_default()
}

pub fn next_item_id(items: &[ShoppingItem]) -> u64 {
    items.iter().map(|x| x.id).max().unwrap_or(0) + 1
}

pub fn persist_items(items: &[ShoppingItem]) -> Result<(), String> {
    let json = serde_json::to_string(items).map_err(|e| e.to_string())?;
    WhiskerLocalStore::save(STORAGE_KEY.to_string(), json)
        .map(|_| ())
        .map_err(|e| format!("{:?}", e))
}

pub fn parse_template_json(raw: &str) -> Result<TemplatePack, String> {
    let pack: TemplatePack =
        serde_json::from_str(raw).map_err(|e| format!("JSONの解析に失敗しました: {e}"))?;
    let valid_items: Vec<String> = pack
        .items
        .into_iter()
        .filter_map(|s| normalize_item_name(&s))
        .collect();
    if valid_items.is_empty() {
        return Err("テンプレートに有効な商品がありません".to_string());
    }
    Ok(TemplatePack {
        title: pack.title,
        items: valid_items,
    })
}

pub fn merge_template_items(
    existing: &mut Vec<ShoppingItem>,
    next_id: &mut u64,
    template_items: &[String],
) -> usize {
    let mut added = 0;
    for raw in template_items {
        let Some(name) = normalize_item_name(raw) else {
            continue;
        };
        let dup_undone = existing.iter().any(|x| !x.done && x.name == name);
        if dup_undone {
            continue;
        }
        let id = *next_id;
        *next_id += 1;
        existing.push(ShoppingItem {
            id,
            name,
            done: false,
        });
        added += 1;
    }
    added
}

pub fn toggle_item_with_haptics(
    list: &mut [ShoppingItem],
    target_id: u64,
) -> (bool, Result<(), String>, Option<Result<(), String>>) {
    let mut became_done = false;
    if let Some(target) = list.iter_mut().find(|x| x.id == target_id) {
        target.done = !target.done;
        became_done = target.done;
    }
    let save_res = persist_items(list);
    let haptic_res = if became_done {
        Some(WhiskerHaptics::impact(ImpactStyle::Light).map_err(|e| format!("{:?}", e)))
    } else {
        None
    };
    (became_done, save_res, haptic_res)
}

#[component]
fn shopping_item_row(item: ShoppingItem) -> Element {
    let state = use_context::<AppState>().expect("AppState must be provided");
    let item_id = item.id;
    let label = if item.done {
        format!("[✓] {}", item.name)
    } else {
        format!("[ ] {}", item.name)
    };
    render! {
        View(
            style: css!(
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: px(16),
                border_radius: px(10),
                background_color: Color::hex(0xF5F2EE),
            ),
            on_tap: move |_| {
                state.items.update(|list| {
                    let _ = toggle_item_with_haptics(list, item_id);
                });
            },
        ) {
            Text(
                value: label,
                style: css!(
                    flex_grow: 1.0,
                    color: Color::hex(0x1F2937),
                    font_size: px(18),
                ),
            )
        }
    }
}

#[component]
fn list_screen() -> Element {
    let state = use_context::<AppState>().expect("AppState must be provided");
    let navigator = use_navigator();

    let remaining_text = computed(move || {
        let count = state
            .items
            .with(|list| list.iter().filter(|x| !x.done).count());
        format!("残り {} 件", count)
    });

    let status_text = computed(move || match state.fetch_state.get() {
        FetchState::Idle => String::new(),
        FetchState::Loading => "定番テンプレートを取得中…".to_string(),
        FetchState::Preview(pack) => {
            format!("「{}」（{} 件）を取り込みますか？", pack.title, pack.items.len())
        }
        FetchState::Error(msg) => format!("取得できませんでした: {msg}"),
    });

    let has_preview = computed(move || matches!(state.fetch_state.get(), FetchState::Preview(_)));

    render! {
        View(style: css!(
            flex_grow: 1.0,
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::Stretch,
            padding: px(24),
            padding_top: px(64),
            gap: px(12),
            background_color: Color::hex(0xFFFFFF),
        )) {
            Text(
                value: "買いものメモ",
                style: css!(
                    color: Color::hex(0x111827),
                    font_size: px(28),
                    font_weight: FontWeight::Bold,
                ),
            )
            Text(
                value: remaining_text,
                style: css!(
                    color: Color::hex(0xC45A2D),
                    font_size: px(18),
                    font_weight: FontWeight::Bold,
                ),
            )
            View(style: css!(
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                gap: px(12),
            )) {
                View(
                    style: css!(
                        padding: px(12),
                        border_radius: px(8),
                        background_color: Color::hex(0xC45A2D),
                    ),
                    on_tap: move |_| {
                        let _ = navigator.navigate("/add");
                    },
                ) {
                    Text(
                        value: "＋ 追加",
                        style: css!(color: Color::hex(0xFFFFFF), font_size: px(16)),
                    )
                }
                View(
                    style: css!(
                        padding: px(12),
                        border_radius: px(8),
                        background_color: Color::hex(0x374151),
                    ),
                    on_tap: move |_| {
                        state.fetch_state.set(FetchState::Loading);
                        spawn_local(async move {
                            let result = run_blocking(|| {
                                let body = ureq::get(TEMPLATE_URL)
                                    .call()
                                    .map_err(|e| e.to_string())?
                                    .body_mut()
                                    .read_to_string()
                                    .map_err(|e| e.to_string())?;
                                parse_template_json(&body)
                            })
                            .await;
                            match result {
                                Ok(pack) => state.fetch_state.set(FetchState::Preview(pack)),
                                Err(msg) => state.fetch_state.set(FetchState::Error(msg)),
                            }
                        });
                    },
                ) {
                    Text(
                        value: "定番テンプレートを取り込む",
                        style: css!(color: Color::hex(0xFFFFFF), font_size: px(16)),
                    )
                }
            }
            Text(
                value: status_text,
                style: css!(color: Color::hex(0x4B5563), font_size: px(14)),
            )
            Show(when: move || has_preview.get()) {
                View(style: css!(
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    gap: px(12),
                )) {
                    View(
                        style: css!(
                            padding: px(10),
                            border_radius: px(8),
                            background_color: Color::hex(0x059669),
                        ),
                        on_tap: move |_| {
                            if let FetchState::Preview(pack) = state.fetch_state.get() {
                                let mut nid = state.next_id.get();
                                state.items.update(|list| {
                                    merge_template_items(list, &mut nid, &pack.items);
                                    let _ = persist_items(list);
                                });
                                state.next_id.set(nid);
                            }
                            state.fetch_state.set(FetchState::Idle);
                        },
                    ) {
                        Text(
                            value: "一覧へ追記する",
                            style: css!(color: Color::hex(0xFFFFFF), font_size: px(15)),
                        )
                    }
                    View(
                        style: css!(
                            padding: px(10),
                            border_radius: px(8),
                            background_color: Color::hex(0x9CA3AF),
                        ),
                        on_tap: move |_| {
                            state.fetch_state.set(FetchState::Idle);
                        },
                    ) {
                        Text(
                            value: "やめる",
                            style: css!(color: Color::hex(0xFFFFFF), font_size: px(15)),
                        )
                    }
                }
            }
            ForEach(
                each: move || state.items.get(),
                key: |item: &ShoppingItem| (item.id, item.done),
                children: move |item: ReadSignal<ShoppingItem>| render! {
                    ShoppingItemRow(item: item.get_untracked())
                },
            )
        }
    }
}

#[component]
fn add_screen() -> Element {
    let state = use_context::<AppState>().expect("AppState must be provided");
    let navigator = use_navigator();
    let nav_cancel = navigator.clone();
    let draft = RwSignal::new(String::new());
    let notice = signal(String::new());

    render! {
        View(style: css!(
            flex_grow: 1.0,
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            padding: px(24),
            padding_top: px(64),
            gap: px(16),
            background_color: Color::hex(0xFFFFFF),
        )) {
            Text(
                value: "商品を追加",
                style: css!(
                    color: Color::hex(0x111827),
                    font_size: px(24),
                    font_weight: FontWeight::Bold,
                ),
            )
            Input(text: draft, placeholder: "例：牛乳")
            Text(
                value: notice,
                style: css!(color: Color::hex(0xDC2626), font_size: px(14)),
            )
            View(style: css!(
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                gap: px(12),
            )) {
                View(
                    style: css!(
                        padding: px(12),
                        border_radius: px(8),
                        background_color: Color::hex(0xC45A2D),
                    ),
                    on_tap: move |_| {
                        if let Some(name) = normalize_item_name(&draft.get()) {
                            let id = state.next_id.get();
                            state.next_id.set(id + 1);
                            state.items.update(|list| {
                                list.push(ShoppingItem {
                                    id,
                                    name,
                                    done: false,
                                });
                                let _ = persist_items(list);
                            });
                            let _ = navigator.back();
                        } else {
                            notice.set("商品名を入力してください".to_string());
                        }
                    },
                ) {
                    Text(
                        value: "追加する",
                        style: css!(color: Color::hex(0xFFFFFF), font_size: px(16)),
                    )
                }
                View(
                    style: css!(
                        padding: px(12),
                        border_radius: px(8),
                        background_color: Color::hex(0x9CA3AF),
                    ),
                    on_tap: move |_| {
                        let _ = nav_cancel.back();
                    },
                ) {
                    Text(
                        value: "キャンセル",
                        style: css!(color: Color::hex(0xFFFFFF), font_size: px(16)),
                    )
                }
            }
        }
    }
}

#[whisker::main]
fn app() -> Element {
    let initial = match WhiskerLocalStore::load(STORAGE_KEY.to_string()) {
        Ok(Some(raw)) => parse_saved_items(Some(&raw)),
        _ => Vec::new(),
    };
    let next_id = next_item_id(&initial);
    provide_context(AppState {
        items: signal(initial),
        next_id: signal(next_id),
        fetch_state: signal(FetchState::Idle),
    });

    let tree = routes! {
        Stack {
            Route(path: "", component: ListScreen)
            Route(path: "add", component: AddScreen)
        }
    };

    render! {
        Router(routes: tree) { Outlet {} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_whitespace_only_name() {
        assert_eq!(normalize_item_name(" \u{3000} "), None);
        assert_eq!(normalize_item_name(" 牛乳 "), Some("牛乳".to_string()));
    }

    #[test]
    fn restores_saved_items_and_recovers_from_broken_json() {
        let raw = r#"[{"id":1,"name":"牛乳","done":true},{"id":2,"name":"食パン（6枚切り）","done":false}]"#;
        let restored = parse_saved_items(Some(raw));
        assert_eq!(restored.len(), 2);
        assert!(restored[0].done);
        assert_eq!(next_item_id(&restored), 3);
        assert!(parse_saved_items(Some("{broken json")).is_empty());
        assert!(parse_saved_items(None).is_empty());
    }

    #[test]
    fn merges_template_without_duplicating_undone_items() {
        let pack = parse_template_json(r#"{"title":"定番の朝食セット","items":["牛乳","食パン","卵"]}"#).unwrap();
        let mut existing = vec![ShoppingItem { id: 1, name: "牛乳".to_string(), done: false }];
        let mut nid = 2;
        let added = merge_template_items(&mut existing, &mut nid, &pack.items);
        assert_eq!(added, 2);
        assert_eq!(existing.len(), 3);
        assert_eq!(existing[1].name, "食パン");
        assert_eq!(existing[2].name, "卵");
    }

    #[test]
    fn rejects_broken_and_empty_template_json() {
        assert!(parse_template_json("not-json").is_err());
        assert!(parse_template_json(r#"{"title":"空セット","items":[]}"#).is_err());
    }

    #[test]
    fn toggles_done_with_haptics_noop_on_desktop() {
        let mut list = vec![ShoppingItem { id: 1, name: "牛乳".to_string(), done: false }];
        let (became_done, _save_res, haptic_res) = toggle_item_with_haptics(&mut list, 1);
        assert!(became_done);
        assert!(list[0].done);
        assert_eq!(haptic_res, Some(Ok(())));
        let (became_done2, _save_res2, haptic_res2) = toggle_item_with_haptics(&mut list, 1);
        assert!(!became_done2);
        assert!(!list[0].done);
        assert_eq!(haptic_res2, None);
    }
}
