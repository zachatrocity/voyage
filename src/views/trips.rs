use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{
    LdEllipsisVertical, LdLuggage, LdPlus, LdShare2, LdTrash2,
};
use dioxus_free_icons::Icon;

use crate::api::{self, ApiError, TripResponse};
use crate::components::brand::{EmptyState, ErrorBanner, VoyageLogoMark};
use crate::components::dialogs::{ConfirmDialog, CreateTripModal, NewTripSubmission};
use crate::components::trip_card::TripCard;
use crate::notification::{notify_error, notify_success};
use crate::types::Trip;
use crate::utils::{friendly_api_error, share_or_copy};
use crate::{Route, SELECTED_TRIP, TRIPS};

fn build_trip_deep_link(origin: &str, trip_id: &str) -> String {
    format!(
        "{}/itinerary?trip_id={}",
        origin.trim_end_matches('/'),
        trip_id
    )
}

fn map_trip_response_to_trip(t: &TripResponse) -> Trip {
    Trip::from(t)
}

fn reconcile_selected_trip(current_selected: Option<String>, trips: &[Trip]) -> Option<String> {
    if let Some(selected) = current_selected {
        if trips.iter().any(|t| t.id == selected) {
            return Some(selected);
        }
    }
    trips.first().map(|t| t.id.clone())
}

async fn refresh_global_trips() -> Result<Vec<Trip>, ApiError> {
    let fresh = api::list_trips().await?;
    let mapped = fresh
        .trips
        .iter()
        .map(map_trip_response_to_trip)
        .collect::<Vec<_>>();
    *TRIPS.write() = mapped.clone();
    Ok(mapped)
}

#[component]
pub fn Trips() -> Element {
    let navigator = use_navigator();
    let mut refresh_nonce = use_signal(|| 0u64);
    let mut open_menu_trip_id = use_signal(|| Option::<String>::None);
    let mut show_create_modal = use_signal(|| false);
    let mut creating_trip = use_signal(|| false);
    let mut pending_delete_trip = use_signal(|| Option::<Trip>::None);
    let mut deleting = use_signal(|| false);

    // Single fast request (backend computes live email_count & confirmed_count)
    let trips_resource = use_resource(move || {
        let _nonce = refresh_nonce();
        async move { refresh_global_trips().await }
    });

    let trips = use_memo(move || match &*trips_resource.read_unchecked() {
        Some(Ok(items)) => items.clone(),
        _ => Vec::new(),
    });

    let load_error = use_memo(move || match &*trips_resource.read_unchecked() {
        Some(Err(err)) => Some(friendly_api_error(err)),
        _ => None,
    });

    let on_create_submit = move |input: NewTripSubmission| {
        creating_trip.set(true);
        spawn(async move {
            match api::create_trip(&input.name, &input.date_range).await {
                Ok(new_trip) => {
                    *SELECTED_TRIP.write() = Some(new_trip.id.clone());
                    let _ = refresh_global_trips().await;
                    refresh_nonce += 1;
                    show_create_modal.set(false);
                    notify_success(format!("Created \"{}\"", new_trip.name));
                    navigator.push(Route::Itinerary {});
                }
                Err(err) => notify_error(friendly_api_error(&err)),
            }
            creating_trip.set(false);
        });
    };

    let on_confirm_delete = move |_| {
        let Some(trip) = pending_delete_trip() else {
            return;
        };
        deleting.set(true);
        spawn(async move {
            match api::delete_trip(&trip.id).await {
                Ok(_) => {
                    let previous_selection = SELECTED_TRIP.read().clone();
                    if let Ok(fresh_trips) = refresh_global_trips().await {
                        *SELECTED_TRIP.write() =
                            reconcile_selected_trip(previous_selection, &fresh_trips);
                    }
                    refresh_nonce += 1;
                    pending_delete_trip.set(None);
                    notify_success(format!("Deleted \"{}\"", trip.name));
                }
                Err(ApiError::Server { status: 404, .. }) => {
                    notify_error("Delete is not available on this backend yet");
                }
                Err(err) => notify_error(friendly_api_error(&err)),
            }
            deleting.set(false);
        });
    };

    let default_name = format!("Trip {}", trips().len() + 1);

    rsx! {
        div {
            class: "flex flex-col min-h-full bg-background",
            "data-voyage-menu-backdrop": "true",
            onclick: move |_| {
                if open_menu_trip_id().is_some() {
                    open_menu_trip_id.set(None);
                }
            },

            header { class: "sticky top-0 z-20 bg-card/95 backdrop-blur-md border-b border-border pt-safe shadow-xs",
                div { class: "max-w-lg mx-auto px-4 py-3 flex items-center justify-between gap-3",
                    div { class: "flex items-center gap-2",
                        VoyageLogoMark { size: 22, class: "text-primary".to_string() }
                        h1 { class: "text-xl font-bold tracking-[-0.02em] text-foreground",
                            "Trips"
                        }
                    }

                    button {
                        r#type: "button",
                        class: "inline-flex items-center gap-1.5 min-h-10 px-4 py-2 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground text-xs font-semibold shadow-xs transition-all active:scale-[0.97]",
                        onclick: move |_| show_create_modal.set(true),
                        Icon { icon: LdPlus, width: 15, height: 15 }
                        span { "New Trip" }
                    }
                }
            }

            div { class: "w-full max-w-lg mx-auto flex-1 px-4 pt-4 pb-8",
                if trips_resource.read_unchecked().is_none() {
                    for i in 0..3 {
                        div {
                            key: "trip-skeleton-{i}",
                            class: "mb-3 voyage-card rounded-2xl p-4 animate-pulse",
                            div { class: "flex gap-3.5 mb-3",
                                div { class: "w-16 h-16 rounded-xl bg-surface-subtle shrink-0" }
                                div { class: "flex-1 space-y-2 pt-1",
                                    div { class: "h-4 w-2/3 rounded bg-surface-subtle" }
                                    div { class: "h-3 w-1/2 rounded bg-surface-subtle" }
                                }
                            }
                            div { class: "h-1.5 w-full rounded-full bg-surface-subtle" }
                        }
                    }
                } else if let Some(err) = load_error() {
                    ErrorBanner {
                        message: err,
                        on_retry: move |_| refresh_nonce += 1,
                    }
                } else if trips().is_empty() {
                    EmptyState {
                        title: "No trips yet".to_string(),
                        description: "Start a trip to pull all your flights, stays, and confirmations into a single itinerary.".to_string(),
                        icon: rsx! { Icon { icon: LdLuggage, width: 22, height: 22 } },
                        action_label: Some("Create First Trip".to_string()),
                        on_action: move |_| show_create_modal.set(true),
                    }
                } else {
                    div { class: "space-y-3",
                        for (idx, trip) in trips().iter().enumerate() {
                            {
                                let menu_open = open_menu_trip_id().as_deref() == Some(trip.id.as_str());
                                let trip_id_menu = trip.id.clone();
                                let trip_for_share = trip.clone();
                                let trip_for_delete = trip.clone();
                                rsx! {
                                    div { key: "{idx}-{trip.id}", class: "relative",
                                        TripCard {
                                            trip: trip.clone(),
                                            carousel: false,
                                            on_click: move |id: String| {
                                                *SELECTED_TRIP.write() = Some(id);
                                                navigator.push(Route::Itinerary {});
                                            },
                                        }

                                        // Clean overflow trigger (44x44 tap area)
                                        button {
                                            r#type: "button",
                                            class: "absolute top-2.5 right-2.5 w-11 h-11 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-surface-subtle transition-colors",
                                            aria_label: "Trip options for {trip.name}",
                                            aria_expanded: "{menu_open}",
                                            onclick: move |evt| {
                                                evt.stop_propagation();
                                                if open_menu_trip_id().as_deref() == Some(trip_id_menu.as_str()) {
                                                    open_menu_trip_id.set(None);
                                                } else {
                                                    open_menu_trip_id.set(Some(trip_id_menu.clone()));
                                                }
                                            },
                                            Icon { icon: LdEllipsisVertical, width: 18, height: 18 }
                                        }

                                        if menu_open {
                                            div {
                                                role: "menu",
                                                class: "absolute top-12 right-3 z-30 w-48 rounded-2xl bg-card border border-border voyage-elevated py-1.5 animate-fade-in",
                                                onclick: move |evt| evt.stop_propagation(),

                                                button {
                                                    r#type: "button",
                                                    class: "w-full min-h-11 px-3.5 py-2 flex items-center gap-2.5 text-sm font-medium text-foreground hover:bg-surface-subtle transition-colors",
                                                    onclick: move |_| {
                                                        open_menu_trip_id.set(None);
                                                        let t = trip_for_share.clone();
                                                        spawn(async move {
                                                            let mut origin_eval = document::eval("dioxus.send(window.location.origin || '');");
                                                            let origin = origin_eval.recv::<String>().await.unwrap_or_default();
                                                            let link = build_trip_deep_link(&origin, &t.id);
                                                            match share_or_copy(&t.name, &t.date_range, Some(&link)).await.as_str() {
                                                                "shared" | "cancelled" => {}
                                                                "copied" => notify_success("Trip deep link copied"),
                                                                _ => notify_error("Unable to copy link on this device"),
                                                            }
                                                        });
                                                    },
                                                    Icon { icon: LdShare2, width: 16, height: 16, class: "text-muted" }
                                                    "Share link"
                                                }

                                                button {
                                                    r#type: "button",
                                                    class: "w-full min-h-11 px-3.5 py-2 flex items-center gap-2.5 text-sm font-medium text-danger hover:bg-danger-surface transition-colors",
                                                    onclick: move |_| {
                                                        open_menu_trip_id.set(None);
                                                        pending_delete_trip.set(Some(trip_for_delete.clone()));
                                                    },
                                                    Icon { icon: LdTrash2, width: 16, height: 16 }
                                                    "Delete trip"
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

            CreateTripModal {
                open: show_create_modal(),
                default_name: default_name,
                submitting: creating_trip(),
                on_close: move |_| show_create_modal.set(false),
                on_submit: on_create_submit,
            }

            ConfirmDialog {
                open: pending_delete_trip().is_some(),
                title: "Delete trip?".to_string(),
                message: pending_delete_trip()
                    .map(|t| format!("Delete \"{}\"? Your emails stay safe in your mailbox, but this trip label will be removed.", t.name))
                    .unwrap_or_default(),
                confirm_label: "Delete Trip".to_string(),
                busy: deleting(),
                on_cancel: move |_| pending_delete_trip.set(None),
                on_confirm: on_confirm_delete,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_trip(id: &str) -> Trip {
        Trip {
            id: id.to_string(),
            name: format!("Trip {id}"),
            date_range: "Dates TBD".to_string(),
            email_count: 0,
            confirmed_count: 0,
            route: None,
            traveler_count: 0,
            categories: vec![],
            start_date: None,
            end_date: None,
        }
    }

    #[test]
    fn deep_link_format_is_expected() {
        let link = build_trip_deep_link("https://voyage.local", "trip-123");
        assert_eq!(link, "https://voyage.local/itinerary?trip_id=trip-123");
    }

    #[test]
    fn reconcile_keeps_existing_selection_when_present() {
        let trips = vec![mk_trip("a"), mk_trip("b")];
        let selected = reconcile_selected_trip(Some("b".to_string()), &trips);
        assert_eq!(selected, Some("b".to_string()));
    }

    #[test]
    fn reconcile_falls_back_to_first_trip_when_selection_is_missing() {
        let trips = vec![mk_trip("a"), mk_trip("b")];
        let selected = reconcile_selected_trip(Some("missing".to_string()), &trips);
        assert_eq!(selected, Some("a".to_string()));
    }

    #[test]
    fn reconcile_returns_none_when_no_trips_exist() {
        let trips = vec![];
        let selected = reconcile_selected_trip(Some("missing".to_string()), &trips);
        assert_eq!(selected, None);
    }
}
