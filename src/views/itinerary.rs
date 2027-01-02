use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdLuggage, LdMail, LdPlus, LdSearch, LdX};
use dioxus_free_icons::Icon;

use crate::api;
use crate::components::brand::{CategoryCircle, EmptyState, ErrorBanner};
use crate::components::hero_header::HeroHeader;
use crate::components::timeline_item::TimelineItem;
use crate::components::trip_summary_card::TripSummaryCard;
use crate::notification::{notify_error, notify_success};
use crate::types::{Category, FlightSegment, ItineraryItem, ItineraryStatus, Trip, TripSummary};
use crate::utils::{
    extract_confirmation_code, format_short_date, format_weekday_date_range, friendly_api_error,
};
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

fn title_case(raw: &str) -> String {
    raw.split(['_', '-', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn clean_preview(raw: &str) -> Option<String> {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        None
    } else {
        Some(collapsed)
    }
}

fn format_flight_leg(seg: &FlightSegment) -> Option<String> {
    let head = seg.flight_number.clone().or_else(|| {
        match (
            seg.departure_airport.as_deref(),
            seg.arrival_airport.as_deref(),
        ) {
            (Some(a), Some(b)) => Some(format!("{a}→{b}")),
            _ => None,
        }
    });

    let mut when_parts = Vec::new();
    if let Some(ref d) = seg.departure_date {
        let short = format_short_date(d);
        if !short.is_empty() {
            when_parts.push(short);
        }
    }
    if let Some(ref t) = seg.departure_time {
        if !t.is_empty() {
            when_parts.push(t.clone());
        }
    }

    match (head, when_parts.is_empty()) {
        (Some(h), false) => Some(format!("{h} ({})", when_parts.join(", "))),
        (Some(h), true) => Some(h),
        (None, false) => Some(when_parts.join(", ")),
        (None, true) => None,
    }
}

pub(crate) fn map_trip_email_to_timeline(trip_id: &str, e: &api::TripEmailItem) -> ItineraryItem {
    let fallback_subject = if e.subject.trim().is_empty() {
        "Untitled email".to_string()
    } else {
        e.subject.clone()
    };

    let has_extracted_date = e.date_source == "extracted"
        && e.event_date
            .as_deref()
            .is_some_and(|d| !d.trim().is_empty());

    let (date, is_fallback_date) = if has_extracted_date {
        let start = e.event_date.as_deref().unwrap_or_default();
        (
            format_weekday_date_range(start, e.event_end_date.as_deref()),
            false,
        )
    } else {
        let sent = format_short_date(&e.date);
        let label = if sent.is_empty() {
            "Date TBD".to_string()
        } else {
            format!("Booked {sent}")
        };
        (label, true)
    };

    let confirmation_code = e
        .confirmation_code
        .clone()
        .or_else(|| extract_confirmation_code(&format!("{}\n{}", e.subject, e.body_preview)));

    let details = e.travel_details.as_ref();

    let mut title = details
        .and_then(|d| d.title.clone())
        .unwrap_or_else(|| fallback_subject.clone());
    let mut detail = details
        .and_then(|d| d.subtitle.clone())
        .unwrap_or_else(|| e.sender.clone());
    let mut sub_detail: Option<String> = None;
    let mut date_meta: Option<String> = if !is_fallback_date {
        e.event_time.clone()
    } else {
        None
    };
    let mut badge_label: Option<String> = None;

    if let Some(d) = details {
        if !d.flights.is_empty() {
            let first = &d.flights[0];
            let last = &d.flights[d.flights.len() - 1];
            let is_round_trip = d.flights.len() >= 2
                && first.departure_airport.is_some()
                && first.departure_airport == last.arrival_airport;

            let dest_leg = if is_round_trip {
                d.flights
                    .iter()
                    .find(|f| {
                        f.arrival_airport.is_some() && f.arrival_airport != first.departure_airport
                    })
                    .unwrap_or(first)
            } else {
                last
            };

            let arrow = if is_round_trip { "⇄" } else { "→" };
            let route_str = match (
                first.departure_airport.as_deref(),
                dest_leg.arrival_airport.as_deref(),
            ) {
                (Some(orig), Some(dest)) => Some(format!("{orig} {arrow} {dest}")),
                _ => None,
            };
            let airline = first.airline.clone().or_else(|| d.provider.clone());

            title = match (route_str, airline) {
                (Some(r), Some(a)) => format!("{r} · {a}"),
                (Some(r), None) => r,
                (None, Some(a)) => d.title.clone().unwrap_or(a),
                (None, None) => d.title.clone().unwrap_or_else(|| fallback_subject.clone()),
            };

            let legs: Vec<String> = d
                .flights
                .iter()
                .take(3)
                .filter_map(format_flight_leg)
                .collect();
            if !legs.is_empty() {
                let mut leg_line = legs.join(" · ");
                if d.flights.len() > 3 {
                    leg_line.push_str(&format!(" · +{} more", d.flights.len() - 3));
                }
                detail = leg_line;
            } else if let Some(ref sub) = d.subtitle {
                detail = sub.clone();
            }

            let mut sub_parts = Vec::new();
            if !d.travelers.is_empty() {
                let n = d.travelers.len();
                let word = if n == 1 { "passenger" } else { "passengers" };
                sub_parts.push(format!("{n} {word}"));
            }
            if let (Some(dc), Some(ac)) = (
                first.departure_city.as_deref(),
                dest_leg.arrival_city.as_deref(),
            ) {
                sub_parts.push(format!("{dc} {arrow} {ac}"));
            }
            if !sub_parts.is_empty() {
                sub_detail = Some(sub_parts.join(" · "));
            } else if !e.sender.is_empty() && !title.contains(&e.sender) {
                sub_detail = Some(e.sender.clone());
            }

            if !is_fallback_date && date_meta.is_none() {
                date_meta = first.departure_time.clone().or_else(|| {
                    if is_round_trip {
                        Some("Round-trip".to_string())
                    } else {
                        None
                    }
                });
            }

            badge_label = if is_round_trip {
                if date_meta.as_deref() == Some("Round-trip") {
                    Some(format!("{} flights", d.flights.len()))
                } else {
                    Some("Round-trip".to_string())
                }
            } else if d.flights.len() == 1 {
                Some("One-way".to_string())
            } else {
                Some(format!("{} flights", d.flights.len()))
            };
        } else if let Some(ref hotel) = d.hotel {
            title = hotel
                .property_name
                .clone()
                .or_else(|| d.title.clone())
                .unwrap_or_else(|| fallback_subject.clone());

            let mut detail_parts = Vec::new();
            if let Some(ref room) = hotel.room_type {
                detail_parts.push(room.clone());
            }
            if !d.travelers.is_empty() {
                let n = d.travelers.len();
                let word = if n == 1 { "guest" } else { "guests" };
                detail_parts.push(format!("{n} {word}"));
            }
            if detail_parts.is_empty() {
                if let Some(ref sub) = d.subtitle {
                    detail = sub.clone();
                } else if let Some(ref addr) = hotel.address {
                    detail = addr.clone();
                } else {
                    detail = e.sender.clone();
                }
            } else {
                detail = detail_parts.join(" · ");
            }

            if detail != e.sender && !e.sender.is_empty() {
                sub_detail = Some(e.sender.clone());
            }

            let nights_label = hotel.nights.filter(|&n| n > 0).map(|n| {
                let word = if n == 1 { "night" } else { "nights" };
                format!("{n} {word}")
            });
            if !is_fallback_date {
                if let Some(ref t) = hotel.check_in_time {
                    date_meta = Some(format!("Check-in {t}"));
                } else if date_meta.is_none() {
                    date_meta = nights_label.clone();
                }
            }
            badge_label = match (&nights_label, &date_meta) {
                (Some(nl), meta) if meta.as_deref() != Some(nl.as_str()) => Some(nl.clone()),
                _ => Some("Hotel".to_string()),
            };
        } else if let Some(ref car) = d.car_rental {
            title = match (&car.company, &car.pickup_location) {
                (Some(co), Some(loc)) => format!("{co} · {loc}"),
                (Some(co), None) => co.clone(),
                (None, Some(loc)) => loc.clone(),
                (None, None) => d.title.clone().unwrap_or_else(|| fallback_subject.clone()),
            };

            let mut detail_parts = Vec::new();
            if let Some(ref vc) = car.vehicle_class {
                detail_parts.push(vc.clone());
            }
            if let Some(ref sub) = d.subtitle {
                if detail_parts.is_empty() {
                    detail_parts.push(sub.clone());
                }
            }
            detail = if detail_parts.is_empty() {
                e.sender.clone()
            } else {
                detail_parts.join(" · ")
            };
            if detail != e.sender && !e.sender.is_empty() {
                sub_detail = Some(e.sender.clone());
            }
            if !is_fallback_date {
                date_meta = car
                    .pickup_time
                    .clone()
                    .or_else(|| e.event_time.clone())
                    .map(|t| format!("Pick-up · {t}"))
                    .or_else(|| Some("Pick-up".to_string()));
            }
            badge_label = Some("Car Rental".to_string());
        } else if let Some(ref tr) = d.transport {
            let mode_fmt = tr.mode.as_deref().map(title_case);
            title = match (&tr.provider, &mode_fmt) {
                (Some(p), Some(m)) if !p.eq_ignore_ascii_case(m) => format!("{p} · {m}"),
                (Some(p), _) => p.clone(),
                (None, Some(m)) => m.clone(),
                (None, None) => d.title.clone().unwrap_or_else(|| fallback_subject.clone()),
            };

            detail = match (&tr.pickup_location, &tr.dropoff_location) {
                (Some(from), Some(to)) => format!("{from} → {to}"),
                (Some(from), None) => from.clone(),
                (None, Some(to)) => format!("To {to}"),
                (None, None) => d.subtitle.clone().unwrap_or_else(|| e.sender.clone()),
            };
            if detail != e.sender && !e.sender.is_empty() {
                sub_detail = Some(e.sender.clone());
            }
            if !is_fallback_date && date_meta.is_none() {
                date_meta = tr.time.clone();
            }
            badge_label = mode_fmt
                .or_else(|| tr.provider.clone())
                .or_else(|| Some("Transport".to_string()));
        } else if let Some(ref cr) = d.cruise {
            title = match (&cr.ship_name, &cr.cruise_line) {
                (Some(ship), Some(line))
                    if !ship
                        .to_ascii_lowercase()
                        .contains(&line.to_ascii_lowercase()) =>
                {
                    format!("{ship} · {line}")
                }
                (Some(ship), _) => ship.clone(),
                (None, Some(line)) => line.clone(),
                (None, None) => d.title.clone().unwrap_or_else(|| fallback_subject.clone()),
            };

            let mut detail_parts = Vec::new();
            if let Some(ref port) = cr.embarkation_port {
                detail_parts.push(port.clone());
            }
            if let Some(ref room) = cr.stateroom {
                detail_parts.push(format!("Stateroom {room}"));
            }
            detail = if !detail_parts.is_empty() {
                detail_parts.join(" · ")
            } else {
                d.subtitle.clone().unwrap_or_else(|| e.sender.clone())
            };
            if detail != e.sender && !e.sender.is_empty() {
                sub_detail = Some(e.sender.clone());
            }
            badge_label = Some("Cruise".to_string());
        } else if let Some(ref act) = d.activity {
            title = act
                .name
                .clone()
                .or_else(|| d.title.clone())
                .unwrap_or_else(|| fallback_subject.clone());

            let mut detail_parts = Vec::new();
            if let Some(ref venue) = act.venue {
                if !title
                    .to_ascii_lowercase()
                    .contains(&venue.to_ascii_lowercase())
                {
                    detail_parts.push(venue.clone());
                }
            }
            if let Some(ref tt) = act.ticket_type {
                detail_parts.push(tt.clone());
            }
            if let Some(qty) = act.quantity.filter(|&q| q > 0) {
                let word = if qty == 1 { "ticket" } else { "tickets" };
                detail_parts.push(format!("{qty} {word}"));
            }
            detail = if !detail_parts.is_empty() {
                detail_parts.join(" · ")
            } else {
                d.subtitle.clone().unwrap_or_else(|| e.sender.clone())
            };
            if detail != e.sender && !e.sender.is_empty() {
                sub_detail = Some(e.sender.clone());
            }
            if !is_fallback_date && date_meta.is_none() {
                date_meta = act.time.clone();
            }
            badge_label = Some("Activity".to_string());
        } else {
            // Generic extracted travel email without category-specific struct
            if detail != e.sender && !e.sender.is_empty() {
                sub_detail = Some(e.sender.clone());
            } else if let Some(preview) = clean_preview(&e.body_preview) {
                if preview != title && preview != detail {
                    sub_detail = Some(preview);
                }
            }
            if e.category != Category::Other {
                badge_label = Some(e.category.label().to_string());
            }
        }
    } else {
        // Fallback when backend sent no travel_details
        if let Some(preview) = clean_preview(&e.body_preview) {
            if preview != title && preview != detail {
                sub_detail = Some(preview);
            }
        }
        if e.category != Category::Other {
            badge_label = Some(e.category.label().to_string());
        }
    }

    ItineraryItem {
        id: e.id.clone(),
        trip_id: trip_id.to_string(),
        email_id: e.id.clone(),
        title,
        detail,
        sub_detail,
        confirmation_code,
        date,
        date_meta,
        is_fallback_date,
        badge_label,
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
            id.and_then(|sid| resp.trips.iter().find(|t| t.id == sid))
                .or_else(|| resp.trips.first())
                .map(Trip::from)
        }
        _ => None,
    });

    let trip_emails_resource = use_resource(move || {
        let trip_id = selected_trip_id();
        let _nonce = refresh_nonce();
        async move {
            match trip_id {
                Some(id) => api::get_trip_emails(&id).await,
                None => Ok(api::TripEmailsResponse {
                    trip_id: String::new(),
                    summary: None,
                    emails: vec![],
                }),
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
            (Some(id), Some(Ok(resp))) => resp
                .emails
                .iter()
                .map(|e| map_trip_email_to_timeline(&id, e))
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        }
    });

    let trip_summary: Memo<Option<TripSummary>> =
        use_memo(move || match &*trip_emails_resource.read_unchecked() {
            Some(Ok(resp)) => resp.summary.clone(),
            _ => None,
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
                HeroHeader {
                    trip: current_trip.clone(),
                    summary: trip_summary(),
                }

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
                        if let Some(summary) = trip_summary() {
                            TripSummaryCard {
                                summary,
                                email_count: items().len(),
                            }
                        }

                        {
                            let all_items = items();
                            let total = all_items.len();
                            let item_word = if total == 1 { "item" } else { "items" };
                            let mut prev_date = String::new();
                            let rendered: Vec<_> = all_items
                                .iter()
                                .enumerate()
                                .map(|(idx, item)| {
                                    let show_date = idx == 0
                                        || item.date != prev_date
                                        || item.date_meta.is_some();
                                    prev_date = item.date.clone();
                                    let is_first = idx == 0;
                                    let is_last = idx + 1 == total;
                                    rsx! {
                                        TimelineItem {
                                            key: "{idx}-{item.id}",
                                            item: item.clone(),
                                            show_date: show_date,
                                            is_first: is_first,
                                            is_last: is_last,
                                            on_click: move |email_id: String| {
                                                *SELECTED_EMAIL.write() = Some(email_id);
                                                navigator.push(Route::EmailDetail {});
                                            },
                                        }
                                    }
                                })
                                .collect();
                            rsx! {
                                div { class: "flex items-center justify-between gap-2 mb-2 px-0.5",
                                    span { class: "text-[11px] font-bold tracking-wider uppercase text-muted",
                                        "Itinerary Timeline"
                                    }
                                    span { class: "text-[11px] font-medium text-muted tabular-nums",
                                        "{total} {item_word} · chronological"
                                    }
                                }
                                {rendered.into_iter()}
                            }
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
                                                            match api::associate_email_trip(&eid, &tid).await {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{HotelDetails, TransportDetails, TravelDetails};

    #[test]
    fn maps_round_trip_flight_email_into_single_enriched_card() {
        let email = api::TripEmailItem {
            id: "msg-flight-1".to_string(),
            subject: "You're going to San Diego! (COU6MM)".to_string(),
            sender: "Southwest Airlines".to_string(),
            date: "2026-12-30T15:00:00Z".to_string(),
            category: Category::Flight,
            tags: vec!["travel".to_string(), "trip:sd-2027".to_string()],
            body_preview: String::new(),
            event_date: Some("2027-03-17".to_string()),
            event_end_date: Some("2027-03-23".to_string()),
            event_time: Some("8:45 PM".to_string()),
            date_source: "extracted".to_string(),
            confirmation_code: Some("COU6MM".to_string()),
            travel_details: Some(TravelDetails {
                provider: Some("Southwest Airlines".to_string()),
                travelers: vec![
                    "Meredith Drew Russell".to_string(),
                    "Zachary Ryan Russell".to_string(),
                ],
                flights: vec![
                    FlightSegment {
                        flight_number: Some("WN 756".to_string()),
                        airline: Some("Southwest Airlines".to_string()),
                        departure_airport: Some("BOI".to_string()),
                        departure_city: Some("Boise".to_string()),
                        arrival_airport: Some("SAN".to_string()),
                        arrival_city: Some("San Diego".to_string()),
                        departure_date: Some("2027-03-17".to_string()),
                        departure_time: Some("8:45 PM".to_string()),
                        ..Default::default()
                    },
                    FlightSegment {
                        flight_number: Some("WN 3640".to_string()),
                        airline: Some("Southwest Airlines".to_string()),
                        departure_airport: Some("SAN".to_string()),
                        departure_city: Some("San Diego".to_string()),
                        arrival_airport: Some("BOI".to_string()),
                        arrival_city: Some("Boise".to_string()),
                        departure_date: Some("2027-03-23".to_string()),
                        departure_time: Some("4:35 PM".to_string()),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }),
        };

        let item = map_trip_email_to_timeline("sd-2027", &email);
        assert_eq!(item.category, Category::Flight);
        assert!(!item.is_fallback_date);
        assert_eq!(item.date, "Wed, Mar 17 – Tue, Mar 23");
        assert_eq!(item.date_meta.as_deref(), Some("8:45 PM"));
        assert_eq!(item.title, "BOI ⇄ SAN · Southwest Airlines");
        assert_eq!(
            item.detail,
            "WN 756 (Mar 17, 8:45 PM) · WN 3640 (Mar 23, 4:35 PM)"
        );
        assert_eq!(
            item.sub_detail.as_deref(),
            Some("2 passengers · Boise ⇄ San Diego")
        );
        assert_eq!(item.confirmation_code.as_deref(), Some("COU6MM"));
        assert_eq!(item.badge_label.as_deref(), Some("Round-trip"));
    }

    #[test]
    fn maps_hotel_and_transport_and_fallback_dates_cleanly() {
        let hotel_email = api::TripEmailItem {
            id: "msg-hotel-1".to_string(),
            subject: "Disneyland Hotel Confirmation (#20096046)".to_string(),
            sender: "Disney Destinations".to_string(),
            date: "2026-12-30T15:00:00Z".to_string(),
            category: Category::Hotel,
            tags: vec![],
            body_preview: String::new(),
            event_date: Some("2027-03-20".to_string()),
            event_end_date: Some("2027-03-23".to_string()),
            event_time: None,
            date_source: "extracted".to_string(),
            confirmation_code: Some("20096046".to_string()),
            travel_details: Some(TravelDetails {
                travelers: vec!["Meredith".to_string(), "Zachary".to_string()],
                hotel: Some(HotelDetails {
                    property_name: Some("Disneyland Hotel".to_string()),
                    room_type: Some("1 Bedroom Family Suite".to_string()),
                    nights: Some(3),
                    ..Default::default()
                }),
                ..Default::default()
            }),
        };
        let hotel_item = map_trip_email_to_timeline("sd-2027", &hotel_email);
        assert_eq!(hotel_item.title, "Disneyland Hotel");
        assert_eq!(hotel_item.detail, "1 Bedroom Family Suite · 2 guests");
        assert_eq!(
            hotel_item.sub_detail.as_deref(),
            Some("Disney Destinations")
        );
        assert_eq!(hotel_item.date, "Sat, Mar 20 – Tue, Mar 23");
        assert_eq!(hotel_item.date_meta.as_deref(), Some("3 nights"));
        assert!(!hotel_item.is_fallback_date);

        let transport_email = api::TripEmailItem {
            id: "msg-uber-1".to_string(),
            subject: "Your Tuesday evening trip with Uber".to_string(),
            sender: "Uber Receipts".to_string(),
            date: "2026-12-30T18:00:00Z".to_string(),
            category: Category::Transport,
            tags: vec![],
            body_preview: String::new(),
            event_date: None,
            event_end_date: None,
            event_time: None,
            date_source: "email".to_string(),
            confirmation_code: None,
            travel_details: Some(TravelDetails {
                transport: Some(TransportDetails {
                    provider: Some("Uber".to_string()),
                    pickup_location: Some("SAN Airport".to_string()),
                    dropoff_location: Some("Hotel Del Coronado".to_string()),
                    mode: Some("rideshare".to_string()),
                    ..Default::default()
                }),
                ..Default::default()
            }),
        };
        let tr_item = map_trip_email_to_timeline("sd-2027", &transport_email);
        assert_eq!(tr_item.category, Category::Transport);
        assert!(tr_item.is_fallback_date);
        assert_eq!(tr_item.date, "Booked Dec 30");
        assert_eq!(tr_item.title, "Uber · Rideshare");
        assert_eq!(tr_item.detail, "SAN Airport → Hotel Del Coronado");
    }
}
