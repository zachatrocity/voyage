use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdInbox, LdRefreshCw};
use dioxus_free_icons::Icon;

use crate::api;
use crate::components::brand::{EmptyState, ErrorBanner, VoyageLogoMark};
use crate::components::discovery_banner::DiscoveryBanner;
use crate::components::email_list_item::EmailListItem;
use crate::components::filter_chips::{FilterChip, FilterChips};
use crate::components::search_bar::SearchBar;
use crate::types::{Category, Email, Trip};
use crate::utils::{friendly_api_error, strip_emoji_tokens};
use crate::Route;
use crate::{CLASSIFIERS, EMAIL_LIST_FILTER, EMAIL_LIST_QUERY, SELECTED_EMAIL, TRIPS};

fn filter_matches(category: &Category, active_filter: &str) -> bool {
    active_filter == "all" || category.key() == active_filter
}

fn fallback_title_for_category(key: &str) -> String {
    match key {
        "flight" => "Flights".to_string(),
        "hotel" => "Hotels".to_string(),
        "car_rental" => "Car Rental".to_string(),
        "cruise" => "Cruises".to_string(),
        "activity" => "Activities".to_string(),
        "other" => "Other".to_string(),
        _ => key
            .split('_')
            .map(|w| {
                let mut chars = w.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn clean_category_title(raw: Option<&String>, key: &str) -> String {
    raw.map(|s| strip_emoji_tokens(s))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| fallback_title_for_category(key))
}

fn chip_filters() -> Vec<FilterChip> {
    let mut out = vec![FilterChip {
        key: "all".to_string(),
        label: "All".to_string(),
    }];

    let cfg = CLASSIFIERS();
    let Some(cfg) = cfg.as_ref() else {
        for key in ["flight", "hotel", "car_rental", "cruise", "activity"] {
            out.push(FilterChip {
                key: key.to_string(),
                label: fallback_title_for_category(key),
            });
        }
        return out;
    };

    let preferred_order = ["flight", "hotel", "car_rental", "cruise", "activity", "other"];
    for key in preferred_order {
        if cfg.categories.contains_key(key) {
            out.push(FilterChip {
                key: key.to_string(),
                label: clean_category_title(cfg.category_titles.get(key), key),
            });
        }
    }

    let mut extras = cfg
        .categories
        .keys()
        .filter(|k| !preferred_order.contains(&k.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    extras.sort();

    for key in extras {
        out.push(FilterChip {
            label: clean_category_title(cfg.category_titles.get(&key), &key),
            key,
        });
    }

    out
}

fn to_ui_email(e: &api::EmailResult) -> Email {
    Email {
        id: e.id.clone(),
        subject: e.subject.clone(),
        sender: e.sender.clone(),
        sender_email: e.sender_email.clone(),
        date: e.date.clone(),
        body_preview: e.body_preview.clone(),
        category: e.category.clone(),
        tags: e.tags.clone(),
        trip_id: e.trip_id.clone(),
    }
}

#[component]
pub fn EmailList() -> Element {
    let navigator = use_navigator();
    let mut debounced_query = use_signal(|| EMAIL_LIST_QUERY.read().clone());
    let debounce_gen = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(0u64)));
    let mut review_untagged_only = use_signal(|| false);
    let mut refresh_nonce = use_signal(|| 0u64);

    // Load classifiers and trips cache once on mount if not yet populated
    use_effect(move || {
        if CLASSIFIERS.peek().is_none() {
            spawn(async move {
                if let Ok(cfg) = api::get_classifiers().await {
                    *CLASSIFIERS.write() = Some(cfg);
                }
            });
        }
        if TRIPS.peek().is_empty() {
            spawn(async move {
                if let Ok(resp) = api::list_trips().await {
                    let mapped: Vec<Trip> = resp
                        .trips
                        .into_iter()
                        .map(|t| Trip {
                            id: t.id,
                            name: t.name,
                            date_range: t.date_range,
                            email_count: t.email_count,
                            confirmed_count: t.confirmed_count,
                        })
                        .collect();
                    *TRIPS.write() = mapped;
                }
            });
        }
    });

    // Debounce search query by 250ms to prevent request spam while typing
    let raw_query = EMAIL_LIST_QUERY();
    use_effect(use_reactive!(|(raw_query,)| {
        let gen_counter = debounce_gen.clone();
        let next_gen = gen_counter.get().wrapping_add(1);
        gen_counter.set(next_gen);
        spawn(async move {
            if raw_query.trim().is_empty() {
                if !debounced_query.peek().is_empty() {
                    debounced_query.set(String::new());
                }
                return;
            }
            crate::utils::sleep_ms(250).await;
            if gen_counter.get() == next_gen && *debounced_query.peek() != raw_query {
                debounced_query.set(raw_query);
            }
        });
    }));

    // Load travel emails immediately on empty query, or run live search on non-empty query
    let emails_resource = use_resource(move || {
        let query = debounced_query();
        let _nonce = refresh_nonce();
        async move {
            if query.trim().is_empty() {
                api::list_travel_emails(Some(50)).await
            } else {
                api::search_emails(&query, Some(50)).await
            }
        }
    });

    let filtered = use_memo(move || match &*emails_resource.read_unchecked() {
        Some(Ok(result)) => result
            .emails
            .iter()
            .filter(|e| filter_matches(&e.category, &EMAIL_LIST_FILTER()))
            .filter(|e| !review_untagged_only() || e.trip_id.is_none())
            .map(to_ui_email)
            .collect::<Vec<Email>>(),
        _ => Vec::new(),
    });

    let discovery_count = use_memo(move || match &*emails_resource.read_unchecked() {
        Some(Ok(result)) => result.emails.iter().filter(|e| e.trip_id.is_none()).count(),
        _ => 0,
    });

    let search_error = use_memo(move || match &*emails_resource.read_unchecked() {
        Some(Err(err)) => Some(friendly_api_error(err)),
        _ => None,
    });

    let is_loading = use_memo(move || emails_resource.read_unchecked().is_none());
    let has_active_filters = !EMAIL_LIST_QUERY().trim().is_empty()
        || EMAIL_LIST_FILTER() != "all"
        || review_untagged_only();

    rsx! {
        div { class: "flex flex-col min-h-full bg-background",
            // Integrated Header + Pill Search Bar (top-level tab: no dead back button)
            header { class: "sticky top-0 z-20 bg-card/95 backdrop-blur-md border-b border-border pt-safe shadow-xs",
                div { class: "max-w-lg mx-auto",
                    div { class: "px-4 pt-3 pb-1 flex items-center justify-between",
                        div { class: "flex items-center gap-2",
                            VoyageLogoMark { size: 22, class: "text-primary".to_string() }
                            h1 { class: "text-xl font-bold tracking-[-0.02em] text-foreground",
                                "Emails"
                            }
                        }

                        button {
                            r#type: "button",
                            class: "w-11 h-11 -mr-2 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-surface-subtle transition-colors active:scale-[0.95]",
                            aria_label: "Refresh emails",
                            onclick: move |_| refresh_nonce += 1,
                            Icon { icon: LdRefreshCw, width: 18, height: 18 }
                        }
                    }

                    SearchBar {
                        value: EMAIL_LIST_QUERY(),
                        on_change: move |v: String| {
                            if !v.trim().is_empty() && EMAIL_LIST_FILTER() != "all" {
                                *EMAIL_LIST_FILTER.write() = "all".to_string();
                            }
                            *EMAIL_LIST_QUERY.write() = v;
                        },
                    }
                }
            }

            div { class: "w-full max-w-lg mx-auto flex-1 pt-3 pb-6",
                DiscoveryBanner {
                    count: discovery_count(),
                    reviewing: review_untagged_only(),
                    on_toggle_review: move |_| {
                        review_untagged_only.set(!review_untagged_only());
                    },
                }

                FilterChips {
                    active: EMAIL_LIST_FILTER(),
                    filters: chip_filters(),
                    on_change: move |v: String| {
                        *EMAIL_LIST_FILTER.write() = v;
                    },
                }

                div { class: "pt-1",
                    if is_loading() {
                        for i in 0..4 {
                            div {
                                key: "email-skeleton-{i}",
                                class: "mx-4 mb-2.5 voyage-card rounded-2xl p-4 flex items-start gap-3 animate-pulse",
                                div { class: "w-10 h-10 rounded-full bg-surface-subtle shrink-0" }
                                div { class: "flex-1 space-y-2",
                                    div { class: "h-4 w-3/4 rounded bg-surface-subtle" }
                                    div { class: "h-3 w-1/2 rounded bg-surface-subtle" }
                                    div { class: "flex gap-2 pt-1",
                                        div { class: "h-5 w-16 rounded-full bg-surface-subtle" }
                                        div { class: "h-5 w-20 rounded-full bg-surface-subtle" }
                                    }
                                }
                            }
                        }
                    } else if let Some(err) = search_error() {
                        div { class: "px-4 mt-2",
                            ErrorBanner {
                                message: err,
                                on_retry: move |_| refresh_nonce += 1,
                            }
                        }
                    } else if filtered().is_empty() {
                        div { class: "px-4 mt-3",
                            EmptyState {
                                title: if has_active_filters {
                                    "No matching emails".to_string()
                                } else {
                                    "No travel emails yet".to_string()
                                },
                                description: if has_active_filters {
                                    "Try clearing your search or category filter to view all recent travel confirmations.".to_string()
                                } else {
                                    "Once your mailbox syncs, flights, hotels, and bookings will appear here automatically.".to_string()
                                },
                                icon: rsx! { Icon { icon: LdInbox, width: 22, height: 22 } },
                                action_label: if has_active_filters {
                                    Some("Clear filters".to_string())
                                } else {
                                    Some("Refresh".to_string())
                                },
                                on_action: move |_| {
                                    if has_active_filters {
                                        *EMAIL_LIST_QUERY.write() = String::new();
                                        *EMAIL_LIST_FILTER.write() = "all".to_string();
                                        review_untagged_only.set(false);
                                    } else {
                                        refresh_nonce += 1;
                                    }
                                },
                            }
                        }
                    } else {
                        for (idx, email) in filtered().iter().enumerate() {
                            EmailListItem {
                                key: "{idx}-{email.id}",
                                email: email.clone(),
                                on_click: move |id: String| {
                                    *SELECTED_EMAIL.write() = Some(id);
                                    navigator.push(Route::EmailDetail {});
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
