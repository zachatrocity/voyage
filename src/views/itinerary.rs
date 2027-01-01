use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdLuggage, LdMail, LdPlus, LdSearch, LdX};
use dioxus_free_icons::Icon;

use crate::api;
use crate::components::brand::{CategoryCircle, EmptyState, ErrorBanner};
use crate::components::hero_header::HeroHeader;
use crate::components::timeline_item::TimelineItem;
use crate::notification::{notify_error, notify_success};
use crate::types::{ItineraryItem, ItineraryStatus, Trip};
use crate::utils::{extract_confirmation_code, format_short_date, friendly_api_error};
use crate::{Route, SELECTED_EMAIL, SELECTED_TRIP};

fn infer_status(subject: &str, tags: &[String]) -> ItineraryStatus {
    let lower = subject.to_ascii_lowercase();
    let has_pending = lower.contains("pending")
        || lower.contains("action required")
        || lower.contains("reminder")
        || lower.contains("unconfirmed")
        || tags
            .iter()
            .any(|t| t.eq_ignore_ascii_case("pending") || t.eq_ignore_ascii_case("action"));
    if has_pending {
        ItineraryStatus::Pending
    } else {
        ItineraryStatus::Confirmed
    }
}

fn map_trip_email_to_timeline(trip_id: &str, e: &api::TripEmailItem) -> ItineraryItem {
    let title = if e.subject.trim().is_empty() {
        "Untitled email".to_string()
    } else {
        e.subject.clone()
    };
    let confirmation_code = extract_confirmation_code(&e.subject);

    ItineraryItem {
        id: e.id.clone(),
        trip_id: trip_id.to_string(),
        email_id: e.id.clone(),
        title,
        detail: e.sender.clone(),
        sub_detail: None,
        confirmation_code,
        date: format_short_date(&e.date),
        category: e.category.clone(),
        status: infer_status(&e.subject, &e.tags),
    }
}

#[component]
pub fn Itinerary() -> Element {
    let navigator = use_navigator();
    let mut refresh_nonce = use_signal(|| 0u64);
    let mut show_tag_email_sheet = use_signal(|| false);
    let mut picker_query = use_signal(String::new);
    let mut tagging_email_id = use_signal(|| Option::<String>::None);

    // Sync trip_id from URL query string on deep links
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                const id = new URLSearchParams(window.location.search).get("trip_id") || "";
                dioxus.send(id);
                "#,
            );
            let trip_id = eval.recv::<String>().await.unwrap_or_default();
            if !trip_id.trim().is_empty()
                && SELECTED_TRIP.read().as_deref() != Some(trip_id.as_str())
            {
                *SELECTED_TRIP.write() = Some(trip_id);
            }
        });
    });

    let trips_resource = use_resource(move || {
        let _nonce = refresh_nonce();
        async move { api::list_trips().await }
    });

    let selected_trip_id = use_memo(move || {
        let selected = SELECTED_TRIP.read().clone();
        match &*trips_resource.read_unchecked() {
            Some(Ok(resp)) => {
                if let Some(id) = selected {
                    if resp.trips.iter().any(|t| t.id == id) {
                        return Some(id);
                    }
                }
                resp.trips.first().map(|t| t.id.clone())
            }
            _ => selected,
        }
    });

    use_effect(move || {
        if let Some(id) = selected_trip_id() {
            if SELECTED_TRIP.peek().as_ref() != Some(&id) {
                *SELECTED_TRIP.write() = Some(id);
            }
        }
    });

    let trip: Memo<Option<Trip>> = use_memo(move || match &*trips_resource.read_unchecked() {
        Some(Ok(resp)) => {
            let id = selected_trip_id();
            id.and_then(|sid| resp.trips.iter().find(|t| t.id == sid).cloned())
                .or_else(|| resp.trips.first().cloned())
                .map(|t| Trip {
                    id: t.id,
                    name: t.name,
                    date_range: t.date_range,
                    email_count: t.email_count,
                    confirmed_count: t.confirmed_count,
                })
        }
        _ => None,
    });

    let trip_emails_resource = use_resource(move || {
        let trip_id = selected_trip_id();
        let _nonce = refresh_nonce();
        async move {
            match trip_id {
                Some(id) => api::get_trip_emails(&id).await.map(|resp| resp.emails),
                None => Ok(vec![]),
            }
        }
    });

    // Candidate travel emails for the "+ Tag Email" picker sheet
    let candidate_emails_resource = use_resource(move || {
        let open = show_tag_email_sheet();
        let _nonce = refresh_nonce();
        async move {
            if !open {
                return Ok(api::SearchResults {
                    emails: vec![],
                    total: 0,
                });
            }
            api::list_travel_emails(Some(40)).await
        }
    });

    let items = use_memo(move || {
        let trip_id = selected_trip_id();
        match (trip_id, &*trip_emails_resource.read_unchecked()) {
            (Some(id), Some(Ok(emails))) => emails
                .iter()
                .map(|e| map_trip_email_to_timeline(&id, e))
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        }
    });

    let header_trip: Memo<Option<Trip>> = use_memo(move || {
        let mut base = trip();
        if let Some(current) = base.as_mut() {
            let current_items = items();
            if trip_emails_resource.read_unchecked().is_some() {
                current.email_count = current_items.len();
                current.confirmed_count = current_items
                    .iter()
                    .filter(|i| i.status == ItineraryStatus::Confirmed)
                    .count();
            }
        }
        base
    });

    let trip_error = use_memo(move || match &*trips_resource.read_unchecked() {
        Some(Err(err)) => Some(friendly_api_error(err)),
        _ => None,
    });

    let timeline_error = use_memo(move || match &*trip_emails_resource.read_unchecked() {
        Some(Err(err)) => Some(friendly_api_error(err)),
        _ => None,
    });

    let candidate_emails = use_memo(move || {
        let active_trip = selected_trip_id();
        let q = picker_query().trim().to_ascii_lowercase();
        match &*candidate_emails_resource.read_unchecked() {
            Some(Ok(resp)) => resp
                .emails
                .iter()
                .filter(|e| e.trip_id != active_trip)
                .filter(|e| {
                    q.is_empty()
                        || e.subject.to_ascii_lowercase().contains(&q)
                        || e.sender.to_ascii_lowercase().contains(&q)
                })
                .cloned()
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        }
    });

    rsx! {
        div { class: "flex flex-col min-h-dvh bg-background",
            if let Some(err) = trip_error() {
                div { class: "max-w-lg mx-auto w-full px-4 pt-6 pt-safe",
                    ErrorBanner {
                        message: err,
                        on_retry: move |_| refresh_nonce += 1,
                    }
                }
            } else if let Some(current_trip) = header_trip() {
                HeroHeader { trip: current_trip.clone() }

                main { class: "flex-1 w-full max-w-lg mx-auto px-4 pt-4 pb-28",
                    if trip_emails_resource.read_unchecked().is_none() {
                        for i in 0..4 {
                            div {
                                key: "timeline-skeleton-{i}",
                                class: "flex items-start gap-3 mb-4 animate-pulse",
                                div { class: "w-10 h-10 rounded-full bg-surface-subtle shrink-0 mt-4" }
                                div { class: "flex-1 voyage-card rounded-2xl p-4 space-y-2",
                                    div { class: "h-4 w-3/4 rounded bg-surface-subtle" }
                                    div { class: "h-3 w-1/2 rounded bg-surface-subtle" }
                                }
                            }
                        }
                    } else if let Some(err) = timeline_error() {
                        ErrorBanner {
                            message: err,
                            on_retry: move |_| refresh_nonce += 1,
                        }
                    } else if items().is_empty() {
                        div { class: "mt-4",
                            EmptyState {
                                title: "No emails in this itinerary yet".to_string(),
                                description: "Tag flight, hotel, or cruise confirmations to build your chronological travel timeline.".to_string(),
                                icon: rsx! { Icon { icon: LdLuggage, width: 22, height: 22 } },
                                action_label: Some("Tag an Email".to_string()),
                                on_action: move |_| show_tag_email_sheet.set(true),
                            }
                        }
                    } else {
                        {
                            let all_items = items();
                            let total = all_items.len();
                            let mut prev_date = String::new();
                            let rendered: Vec<_> = all_items
                                .iter()
                                .enumerate()
                                .map(|(idx, item)| {
                                    let show_date = item.date != prev_date;
                                    prev_date = item.date.clone();
                                    let is_last = idx + 1 == total;
                                    rsx! {
                                        TimelineItem {
                                            key: "{idx}-{item.id}",
                                            item: item.clone(),
                                            show_date: show_date,
                                            is_last: is_last,
                                            on_click: move |email_id: String| {
                                                *SELECTED_EMAIL.write() = Some(email_id);
                                                navigator.push(Route::EmailDetail {});
                                            },
                                        }
                                    }
                                })
                                .collect();
                            rsx! { {rendered.into_iter()} }
                        }
                    }
                }

                // Android Material 3 Extended FAB: "+ Tag Email" (wired to add email to THIS trip!)
                div { class: "fixed bottom-6 right-4 pb-safe z-40",
                    button {
                        r#type: "button",
                        class: "inline-flex items-center gap-2 min-h-14 pl-4 pr-5 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground font-semibold text-sm voyage-elevated transition-all active:scale-[0.96]",
                        aria_label: "Tag an email to this trip",
                        onclick: move |_| show_tag_email_sheet.set(true),
                        Icon { icon: LdPlus, width: 20, height: 20 }
                        span { "Tag Email" }
                    }
                }
            } else if trips_resource.read_unchecked().is_none() {
                div { class: "max-w-lg mx-auto w-full px-4 pt-6 pt-safe space-y-4 animate-pulse",
                    div { class: "h-44 rounded-2xl bg-surface-subtle" }
                    div { class: "h-24 rounded-2xl bg-surface-subtle" }
                    div { class: "h-24 rounded-2xl bg-surface-subtle" }
                }
            } else {
                div { class: "max-w-lg mx-auto w-full px-4 pt-8 pt-safe",
                    EmptyState {
                        title: "No trips found".to_string(),
                        description: "Create a trip from the Trips tab to view its timeline.".to_string(),
                        icon: rsx! { Icon { icon: LdLuggage, width: 22, height: 22 } },
                        action_label: Some("Go to Trips".to_string()),
                        on_action: move |_| {
                            navigator.push(Route::Trips {});
                        },
                    }
                }
            }

            // "Tag Email to Trip" picker bottom sheet
            if show_tag_email_sheet() {
                div {
                    class: "fixed inset-0 z-[60] flex items-end justify-center bg-black/50 backdrop-blur-[2px] animate-fade-in",
                    role: "dialog",
                    aria_modal: "true",
                    aria_label: "Tag email to trip",
                    tabindex: "-1",
                    onkeydown: move |evt| {
                        if evt.key() == Key::Escape {
                            show_tag_email_sheet.set(false);
                        }
                    },
                    onclick: move |_| show_tag_email_sheet.set(false),

                    div {
                        class: "w-full max-w-lg max-h-[82dvh] flex flex-col bg-card border-t border-border rounded-t-3xl voyage-sheet pt-3 pb-5 pb-safe animate-sheet-up",
                        onclick: move |evt| evt.stop_propagation(),

                        div { class: "flex justify-center pb-3",
                            div { class: "w-10 h-1 rounded-full bg-border-strong" }
                        }

                        div { class: "px-5 flex items-center justify-between mb-3",
                            div {
                                h3 { class: "text-lg font-bold text-foreground", "Add Email to Trip" }
                                p { class: "text-xs text-muted mt-0.5",
                                    "Tap a travel email to include it in this itinerary"
                                }
                            }
                            button {
                                r#type: "button",
                                class: "w-11 h-11 -mr-2 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-surface-subtle transition-colors",
                                aria_label: "Close add email sheet",
                                onclick: move |_| show_tag_email_sheet.set(false),
                                Icon { icon: LdX, width: 20, height: 20 }
                            }
                        }

                        // Quick filter inside sheet
                        div { class: "px-5 mb-3",
                            div { class: "flex items-center gap-2 bg-surface-subtle rounded-full px-3.5 min-h-10 border border-border focus-within:border-primary",
                                Icon { icon: LdSearch, width: 16, height: 16, class: "text-muted shrink-0" }
                                input {
                                    r#type: "search",
                                    class: "flex-1 bg-transparent text-sm text-foreground placeholder:text-muted outline-none py-2",
                                    placeholder: "Filter recent travel emails...",
                                    value: "{picker_query}",
                                    oninput: move |e| picker_query.set(e.value()),
                                }
                            }
                        }

                        div { class: "flex-1 overflow-y-auto px-5 space-y-2",
                            if candidate_emails_resource.read_unchecked().is_none() {
                                for i in 0..3 {
                                    div {
                                        key: "picker-skel-{i}",
                                        class: "h-16 rounded-2xl bg-surface-subtle animate-pulse",
                                    }
                                }
                            } else if candidate_emails().is_empty() {
                                div { class: "py-10 text-center text-sm text-muted flex flex-col items-center gap-2",
                                    Icon { icon: LdMail, width: 22, height: 22, class: "text-muted" }
                                    span { "No additional travel emails available to add." }
                                }
                            } else {
                                for (idx, email) in candidate_emails().iter().enumerate() {
                                    {
                                        let email_id = email.id.clone();
                                        let is_busy = tagging_email_id().as_deref() == Some(email.id.as_str());
                                        let short_date = format_short_date(&email.date);
                                        rsx! {
                                            div {
                                                key: "pick-{idx}-{email.id}",
                                                class: "rounded-2xl border border-border bg-background/60 p-3 flex items-center gap-3",
                                                CategoryCircle { category: email.category.clone(), size_px: 38, icon_size: 17 }
                                                div { class: "flex-1 min-w-0",
                                                    p { class: "text-sm font-semibold text-foreground line-clamp-1", "{email.subject}" }
                                                    p { class: "text-xs text-muted truncate tabular-nums",
                                                        if short_date.is_empty() {
                                                            "{email.sender}"
                                                        } else {
                                                            "{email.sender} · {short_date}"
                                                        }
                                                    }
                                                }
                                                button {
                                                    r#type: "button",
                                                    class: "min-h-10 px-3.5 py-1.5 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground text-xs font-semibold shrink-0 transition-all active:scale-[0.96] disabled:opacity-50",
                                                    disabled: is_busy,
                                                    onclick: move |_| {
                                                        let Some(tid) = selected_trip_id() else {
                                                            return;
                                                        };
                                                        let eid = email_id.clone();
                                                        tagging_email_id.set(Some(eid.clone()));
                                                        spawn(async move {
                                                            let tag = format!("trip:{tid}");
                                                            match api::tag_email(&eid, &tag).await {
                                                                Ok(_) => {
                                                                    notify_success("Added email to itinerary");
                                                                    refresh_nonce += 1;
                                                                }
                                                                Err(err) => notify_error(friendly_api_error(&err)),
                                                            }
                                                            tagging_email_id.set(None);
                                                        });
                                                    },
                                                    if is_busy { "Adding..." } else { "Add" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
