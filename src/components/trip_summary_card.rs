use std::collections::HashSet;

use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdPlane, LdUsers};
use dioxus_free_icons::Icon;

use crate::components::brand::{CategoryIcon, ConfirmationChip};
use crate::types::{
    ActivityDetails, CarRentalDetails, Category, ConfirmationEntry, CruiseDetails, HotelDetails,
    TransportDetails, TripSummary,
};
use crate::utils::{compact_traveler_names, format_compact_date_range};

const MAX_COLLAPSED_ROWS: usize = 2;

fn title_case_word(raw: &str) -> String {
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

fn match_stay_confirmation(
    stay: &HotelDetails,
    confirmations: &[ConfirmationEntry],
    used_codes: &mut HashSet<String>,
) -> Option<String> {
    let hotel_confs: Vec<&ConfirmationEntry> = confirmations
        .iter()
        .filter(|c| c.category == Category::Hotel && !used_codes.contains(&c.code))
        .collect();

    if hotel_confs.is_empty() {
        return None;
    }

    if let Some(prop) = stay.property_name.as_deref() {
        let prop_lower = prop.to_ascii_lowercase();
        if let Some(found) = hotel_confs.iter().find(|c| {
            c.label
                .as_deref()
                .is_some_and(|l| l.to_ascii_lowercase().contains(&prop_lower))
                || c.provider.as_deref().is_some_and(|p| {
                    p.to_ascii_lowercase().contains(&prop_lower)
                        || prop_lower.contains(&p.to_ascii_lowercase())
                })
        }) {
            used_codes.insert(found.code.clone());
            return Some(found.code.clone());
        }
    }

    // Fallback: match the next unused hotel confirmation in chronological order
    let first = hotel_confs.first()?;
    used_codes.insert(first.code.clone());
    Some(first.code.clone())
}

fn format_stay_detail(stay: &HotelDetails) -> String {
    let mut parts = Vec::new();
    if let Some(dates) = format_compact_date_range(
        stay.check_in_date.as_deref(),
        stay.check_out_date.as_deref(),
    ) {
        if let Some(n) = stay.nights.filter(|&n| n > 0) {
            let word = if n == 1 { "night" } else { "nights" };
            parts.push(format!("{dates} ({n} {word})"));
        } else {
            parts.push(dates);
        }
    } else if let Some(n) = stay.nights.filter(|&n| n > 0) {
        let word = if n == 1 { "night" } else { "nights" };
        parts.push(format!("{n} {word}"));
    }

    if let Some(ref room) = stay.room_type {
        parts.push(room.clone());
    } else if let Some(ref addr) = stay.address {
        parts.push(addr.clone());
    }

    parts.join(" · ")
}

fn format_car_title(car: &CarRentalDetails) -> String {
    match (&car.company, &car.pickup_location) {
        (Some(co), Some(loc)) => format!("{co} · {loc}"),
        (Some(co), None) => co.clone(),
        (None, Some(loc)) => loc.clone(),
        (None, None) => "Car Rental".to_string(),
    }
}

fn format_car_detail(car: &CarRentalDetails) -> String {
    let mut parts = Vec::new();
    if let Some(dates) =
        format_compact_date_range(car.pickup_date.as_deref(), car.return_date.as_deref())
    {
        parts.push(dates);
    }
    if let Some(ref class) = car.vehicle_class {
        parts.push(class.clone());
    }
    parts.join(" · ")
}

fn format_transport_title(tr: &TransportDetails) -> String {
    let mode_fmt = tr.mode.as_deref().map(title_case_word);
    match (&tr.provider, mode_fmt) {
        (Some(p), Some(m)) if !p.eq_ignore_ascii_case(&m) => format!("{p} · {m}"),
        (Some(p), _) => p.clone(),
        (None, Some(m)) => m,
        (None, None) => "Ground Transport".to_string(),
    }
}

fn format_transport_detail(tr: &TransportDetails) -> String {
    let mut parts = Vec::new();
    match (&tr.pickup_location, &tr.dropoff_location) {
        (Some(from), Some(to)) => parts.push(format!("{from} → {to}")),
        (Some(from), None) => parts.push(from.clone()),
        (None, Some(to)) => parts.push(format!("To {to}")),
        (None, None) => {}
    }
    if let Some(date) = format_compact_date_range(tr.date.as_deref(), None) {
        if let Some(ref time) = tr.time {
            parts.push(format!("{date}, {time}"));
        } else {
            parts.push(date);
        }
    } else if let Some(ref time) = tr.time {
        parts.push(time.clone());
    }
    parts.join(" · ")
}

fn format_cruise_title(cr: &CruiseDetails) -> String {
    match (&cr.ship_name, &cr.cruise_line) {
        (Some(ship), Some(line))
            if !ship
                .to_ascii_lowercase()
                .contains(&line.to_ascii_lowercase()) =>
        {
            format!("{ship} · {line}")
        }
        (Some(ship), _) => ship.clone(),
        (None, Some(line)) => line.clone(),
        (None, None) => "Cruise".to_string(),
    }
}

fn format_cruise_detail(cr: &CruiseDetails) -> String {
    let mut parts = Vec::new();
    if let Some(dates) =
        format_compact_date_range(cr.departure_date.as_deref(), cr.return_date.as_deref())
    {
        parts.push(dates);
    }
    if let Some(ref room) = cr.stateroom {
        parts.push(format!("Stateroom {room}"));
    }
    if let Some(ref port) = cr.embarkation_port {
        parts.push(port.clone());
    }
    parts.join(" · ")
}

fn format_activity_title(act: &ActivityDetails) -> String {
    match (&act.name, &act.venue) {
        (Some(name), Some(venue))
            if !name
                .to_ascii_lowercase()
                .contains(&venue.to_ascii_lowercase()) =>
        {
            format!("{name} · {venue}")
        }
        (Some(name), _) => name.clone(),
        (None, Some(venue)) => venue.clone(),
        (None, None) => "Activity".to_string(),
    }
}

fn format_activity_detail(act: &ActivityDetails) -> String {
    let mut parts = Vec::new();
    if let Some(dates) = format_compact_date_range(act.date.as_deref(), act.end_date.as_deref()) {
        if let Some(ref time) = act.time {
            parts.push(format!("{dates}, {time}"));
        } else {
            parts.push(dates);
        }
    } else if let Some(ref time) = act.time {
        parts.push(time.clone());
    }
    if let Some(ref tt) = act.ticket_type {
        parts.push(tt.clone());
    }
    if let Some(qty) = act.quantity.filter(|&q| q > 0) {
        let word = if qty == 1 { "ticket" } else { "tickets" };
        parts.push(format!("{qty} {word}"));
    }
    parts.join(" · ")
}

#[component]
pub fn TripSummaryCard(summary: TripSummary, email_count: usize) -> Element {
    let mut show_full_names = use_signal(|| false);
    let mut expand_stays = use_signal(|| false);
    let mut expand_cars = use_signal(|| false);
    let mut expand_transports = use_signal(|| false);
    let mut expand_cruises = use_signal(|| false);
    let mut expand_activities = use_signal(|| false);

    if !summary.has_useful_info() {
        return rsx! {};
    }

    let email_word = if email_count == 1 { "email" } else { "emails" };

    // Route banner info
    let has_airport_pair = summary.origin_code.is_some() && summary.dest_code.is_some();
    let has_route_banner = has_airport_pair || summary.route.is_some();
    let flight_subtitle = {
        let mut parts = Vec::new();
        if let Some(ref airline) = summary.airline_summary {
            parts.push(airline.clone());
        }
        let n = summary.flights.len();
        if n > 0 {
            let word = if n == 1 { "flight" } else { "flights" };
            parts.push(format!("{n} {word}"));
        }
        parts.join(" · ")
    };

    // Travelers compact vs full toggle
    let compact_names = compact_traveler_names(&summary.travelers);
    let can_toggle_names = summary
        .travelers
        .iter()
        .zip(compact_names.iter())
        .any(|(full, short)| full.trim() != short.trim());
    let displayed_travelers: Vec<String> = if show_full_names() {
        summary.travelers.clone()
    } else {
        compact_names
    };

    // Match hotel confirmation codes inline on stay rows, keeping remaining codes in quick-copy strip
    let mut inline_used_codes: HashSet<String> = HashSet::new();
    let stays_with_codes: Vec<(HotelDetails, Option<String>)> = summary
        .stays
        .iter()
        .map(|stay| {
            let code =
                match_stay_confirmation(stay, &summary.confirmations, &mut inline_used_codes);
            (stay.clone(), code)
        })
        .collect();

    let remaining_confirmations: Vec<ConfirmationEntry> = summary
        .confirmations
        .iter()
        .filter(|c| !inline_used_codes.contains(&c.code))
        .cloned()
        .collect();

    let stays_visible = if expand_stays() {
        stays_with_codes.len()
    } else {
        stays_with_codes.len().min(MAX_COLLAPSED_ROWS)
    };
    let cars_visible = if expand_cars() {
        summary.car_rentals.len()
    } else {
        summary.car_rentals.len().min(MAX_COLLAPSED_ROWS)
    };
    let transports_visible = if expand_transports() {
        summary.transports.len()
    } else {
        summary.transports.len().min(MAX_COLLAPSED_ROWS)
    };
    let cruises_visible = if expand_cruises() {
        summary.cruises.len()
    } else {
        summary.cruises.len().min(MAX_COLLAPSED_ROWS)
    };
    let activities_visible = if expand_activities() {
        summary.activities.len()
    } else {
        summary.activities.len().min(MAX_COLLAPSED_ROWS)
    };

    let has_category_rows = !stays_with_codes.is_empty()
        || !summary.car_rentals.is_empty()
        || !summary.transports.is_empty()
        || !summary.cruises.is_empty()
        || !summary.activities.is_empty();

    rsx! {
        section {
            class: "voyage-card rounded-2xl p-4 mb-5 space-y-3.5",
            aria_label: "Trip overview",

            // Header eyebrow row
            div { class: "flex items-center justify-between gap-2",
                span { class: "text-[11px] font-bold tracking-wider uppercase text-muted",
                    "Trip Overview"
                }
                if email_count > 0 {
                    span { class: "text-[11px] font-medium text-muted tabular-nums",
                        "Extracted from {email_count} {email_word}"
                    }
                }
            }

            // Route banner
            if has_route_banner {
                div { class: "bg-surface-subtle border border-border rounded-xl px-3.5 py-2.5",
                    if has_airport_pair {
                        div { class: "flex items-center justify-between gap-2",
                            // Origin
                            div { class: "min-w-0 max-w-[32%]",
                                p { class: "text-base font-bold tracking-tight text-foreground leading-tight tabular-nums",
                                    "{summary.origin_code.as_deref().unwrap_or_default()}"
                                }
                                if let Some(ref city) = summary.origin_city {
                                    p { class: "text-[11px] text-muted truncate mt-0.5",
                                        "{city}"
                                    }
                                }
                            }

                            // Center dashed plane trajectory + airline summary
                            div { class: "flex-1 min-w-0 flex flex-col items-center px-1",
                                div { class: "w-full flex items-center gap-1.5",
                                    div { class: "flex-1 border-t border-dashed border-border-strong" }
                                    Icon { icon: LdPlane, width: 14, height: 14, class: "text-primary shrink-0" }
                                    div { class: "flex-1 border-t border-dashed border-border-strong" }
                                }
                                if !flight_subtitle.is_empty() {
                                    p { class: "text-[11px] font-medium text-muted truncate max-w-full mt-1 tabular-nums",
                                        "{flight_subtitle}"
                                    }
                                }
                            }

                            // Destination
                            div { class: "min-w-0 max-w-[32%] text-right",
                                p { class: "text-base font-bold tracking-tight text-foreground leading-tight tabular-nums",
                                    "{summary.dest_code.as_deref().unwrap_or_default()}"
                                }
                                if let Some(ref city) = summary.dest_city {
                                    p { class: "text-[11px] text-muted truncate mt-0.5",
                                        "{city}"
                                    }
                                }
                            }
                        }
                    } else if let Some(ref route) = summary.route {
                        div { class: "flex items-center justify-between gap-2",
                            div { class: "flex items-center gap-2 min-w-0",
                                Icon { icon: LdPlane, width: 15, height: 15, class: "text-primary shrink-0" }
                                span { class: "text-sm font-bold text-foreground truncate tabular-nums",
                                    "{route}"
                                }
                            }
                            if !flight_subtitle.is_empty() {
                                span { class: "text-[11px] font-medium text-muted shrink-0 tabular-nums",
                                    "{flight_subtitle}"
                                }
                            }
                        }
                    }
                }
            }

            // Travelers row with compact/full name toggle
            if !displayed_travelers.is_empty() {
                div {
                    div { class: "flex items-center justify-between gap-2 mb-1.5",
                        div { class: "flex items-center gap-1.5 text-xs font-semibold text-foreground",
                            Icon { icon: LdUsers, width: 14, height: 14, class: "text-primary shrink-0" }
                            span { class: "tabular-nums",
                                "Travelers ({displayed_travelers.len()})"
                            }
                        }
                        if can_toggle_names {
                            button {
                                r#type: "button",
                                class: "text-[11px] font-semibold text-primary hover:underline cursor-pointer",
                                onclick: move |_| show_full_names.set(!show_full_names()),
                                if show_full_names() {
                                    "Compact"
                                } else {
                                    "Show full names"
                                }
                            }
                        }
                    }
                    div { class: "flex flex-wrap gap-1.5",
                        for (idx, name) in displayed_travelers.iter().enumerate() {
                            span {
                                key: "traveler-{idx}-{name}",
                                class: "inline-flex items-center rounded-full bg-surface-subtle border border-border px-2.5 py-0.5 text-xs font-medium text-foreground",
                                "{name}"
                            }
                        }
                    }
                }
            }

            // Flexible category highlight rows
            if has_category_rows {
                div { class: "space-y-2.5 pt-0.5",
                    // Stays
                    for (idx, (stay, conf_code)) in stays_with_codes.iter().take(stays_visible).enumerate() {
                        {
                            let title = stay
                                .property_name
                                .clone()
                                .unwrap_or_else(|| "Hotel Stay".to_string());
                            let detail = format_stay_detail(stay);
                            rsx! {
                                div {
                                    key: "stay-{idx}-{title}",
                                    class: "flex items-start gap-2.5",
                                    div { class: "w-7 h-7 rounded-lg flex items-center justify-center shrink-0 mt-0.5 {Category::Hotel.pill_class()}",
                                        CategoryIcon { category: Category::Hotel, size: 14 }
                                    }
                                    div { class: "flex-1 min-w-0",
                                        div { class: "flex items-center justify-between gap-2 flex-wrap",
                                            p { class: "text-xs font-semibold text-foreground leading-snug truncate",
                                                "{title}"
                                            }
                                            if let Some(ref code) = conf_code {
                                                ConfirmationChip { code: code.clone(), compact: true }
                                            }
                                        }
                                        if !detail.is_empty() {
                                            p { class: "text-[11px] text-muted mt-0.5 line-clamp-1 tabular-nums",
                                                "{detail}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if stays_with_codes.len() > MAX_COLLAPSED_ROWS {
                        button {
                            r#type: "button",
                            class: "pl-9 text-[11px] font-semibold text-primary hover:underline cursor-pointer",
                            onclick: move |_| expand_stays.set(!expand_stays()),
                            if expand_stays() {
                                "Show fewer stays"
                            } else {
                                "Show {stays_with_codes.len() - MAX_COLLAPSED_ROWS} more"
                            }
                        }
                    }

                    // Car Rentals
                    for (idx, car) in summary.car_rentals.iter().take(cars_visible).enumerate() {
                        {
                            let title = format_car_title(car);
                            let detail = format_car_detail(car);
                            rsx! {
                                div {
                                    key: "car-{idx}-{title}",
                                    class: "flex items-start gap-2.5",
                                    div { class: "w-7 h-7 rounded-lg flex items-center justify-center shrink-0 mt-0.5 {Category::CarRental.pill_class()}",
                                        CategoryIcon { category: Category::CarRental, size: 14 }
                                    }
                                    div { class: "flex-1 min-w-0",
                                        p { class: "text-xs font-semibold text-foreground leading-snug truncate",
                                            "{title}"
                                        }
                                        if !detail.is_empty() {
                                            p { class: "text-[11px] text-muted mt-0.5 line-clamp-1 tabular-nums",
                                                "{detail}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if summary.car_rentals.len() > MAX_COLLAPSED_ROWS {
                        button {
                            r#type: "button",
                            class: "pl-9 text-[11px] font-semibold text-primary hover:underline cursor-pointer",
                            onclick: move |_| expand_cars.set(!expand_cars()),
                            if expand_cars() {
                                "Show fewer rentals"
                            } else {
                                "Show {summary.car_rentals.len() - MAX_COLLAPSED_ROWS} more"
                            }
                        }
                    }

                    // Ground Transport
                    for (idx, tr) in summary.transports.iter().take(transports_visible).enumerate() {
                        {
                            let title = format_transport_title(tr);
                            let detail = format_transport_detail(tr);
                            rsx! {
                                div {
                                    key: "transport-{idx}-{title}",
                                    class: "flex items-start gap-2.5",
                                    div { class: "w-7 h-7 rounded-lg flex items-center justify-center shrink-0 mt-0.5 {Category::Transport.pill_class()}",
                                        CategoryIcon { category: Category::Transport, size: 14 }
                                    }
                                    div { class: "flex-1 min-w-0",
                                        p { class: "text-xs font-semibold text-foreground leading-snug truncate",
                                            "{title}"
                                        }
                                        if !detail.is_empty() {
                                            p { class: "text-[11px] text-muted mt-0.5 line-clamp-1 tabular-nums",
                                                "{detail}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if summary.transports.len() > MAX_COLLAPSED_ROWS {
                        button {
                            r#type: "button",
                            class: "pl-9 text-[11px] font-semibold text-primary hover:underline cursor-pointer",
                            onclick: move |_| expand_transports.set(!expand_transports()),
                            if expand_transports() {
                                "Show fewer rides"
                            } else {
                                "Show {summary.transports.len() - MAX_COLLAPSED_ROWS} more"
                            }
                        }
                    }

                    // Cruises
                    for (idx, cr) in summary.cruises.iter().take(cruises_visible).enumerate() {
                        {
                            let title = format_cruise_title(cr);
                            let detail = format_cruise_detail(cr);
                            rsx! {
                                div {
                                    key: "cruise-{idx}-{title}",
                                    class: "flex items-start gap-2.5",
                                    div { class: "w-7 h-7 rounded-lg flex items-center justify-center shrink-0 mt-0.5 {Category::Cruise.pill_class()}",
                                        CategoryIcon { category: Category::Cruise, size: 14 }
                                    }
                                    div { class: "flex-1 min-w-0",
                                        p { class: "text-xs font-semibold text-foreground leading-snug truncate",
                                            "{title}"
                                        }
                                        if !detail.is_empty() {
                                            p { class: "text-[11px] text-muted mt-0.5 line-clamp-1 tabular-nums",
                                                "{detail}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if summary.cruises.len() > MAX_COLLAPSED_ROWS {
                        button {
                            r#type: "button",
                            class: "pl-9 text-[11px] font-semibold text-primary hover:underline cursor-pointer",
                            onclick: move |_| expand_cruises.set(!expand_cruises()),
                            if expand_cruises() {
                                "Show fewer cruises"
                            } else {
                                "Show {summary.cruises.len() - MAX_COLLAPSED_ROWS} more"
                            }
                        }
                    }

                    // Activities
                    for (idx, act) in summary.activities.iter().take(activities_visible).enumerate() {
                        {
                            let title = format_activity_title(act);
                            let detail = format_activity_detail(act);
                            rsx! {
                                div {
                                    key: "activity-{idx}-{title}",
                                    class: "flex items-start gap-2.5",
                                    div { class: "w-7 h-7 rounded-lg flex items-center justify-center shrink-0 mt-0.5 {Category::Activity.pill_class()}",
                                        CategoryIcon { category: Category::Activity, size: 14 }
                                    }
                                    div { class: "flex-1 min-w-0",
                                        p { class: "text-xs font-semibold text-foreground leading-snug truncate",
                                            "{title}"
                                        }
                                        if !detail.is_empty() {
                                            p { class: "text-[11px] text-muted mt-0.5 line-clamp-1 tabular-nums",
                                                "{detail}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if summary.activities.len() > MAX_COLLAPSED_ROWS {
                        button {
                            r#type: "button",
                            class: "pl-9 text-[11px] font-semibold text-primary hover:underline cursor-pointer",
                            onclick: move |_| expand_activities.set(!expand_activities()),
                            if expand_activities() {
                                "Show fewer activities"
                            } else {
                                "Show {summary.activities.len() - MAX_COLLAPSED_ROWS} more"
                            }
                        }
                    }
                }
            }

            // Quick Confirmations strip (non-duplicated remaining confirmation codes)
            if !remaining_confirmations.is_empty() {
                div { class: "pt-2.5 border-t border-border",
                    p { class: "text-[11px] font-semibold uppercase tracking-wider text-muted mb-2",
                        "Confirmations"
                    }
                    div { class: "flex flex-wrap gap-1.5",
                        for (idx, entry) in remaining_confirmations.iter().enumerate() {
                            ConfirmationChip {
                                key: "conf-{idx}-{entry.code}",
                                code: entry.code.clone(),
                                compact: true,
                                label: Some(entry.category.label().to_string()),
                            }
                        }
                    }
                }
            }
        }
    }
}
