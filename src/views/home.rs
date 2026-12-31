use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdChevronRight, LdInbox, LdLuggage};
use dioxus_free_icons::Icon;

use crate::api;
use crate::components::app_header::AppHeader;
use crate::components::brand::{EmptyState, ErrorBanner};
use crate::components::dialogs::{CreateTripModal, NewTripSubmission, TagTripSheet};
use crate::components::suggested_email_card::SuggestedEmailCard;
use crate::components::trip_card::TripCard;
use crate::notification::{notify_error, notify_success};
use crate::types::{Email, Trip};
use crate::utils::friendly_api_error;
use crate::{Route, SELECTED_EMAIL, SELECTED_TRIP, TRIPS};

fn map_api_trip(t: &api::TripResponse) -> Trip {
    Trip {
        id: t.id.clone(),
        name: t.name.clone(),
        date_range: t.date_range.clone(),
        email_count: t.email_count,
        confirmed_count: t.confirmed_count,
    }
}

fn map_api_email(e: &api::EmailResult) -> Email {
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
pub fn Home() -> Element {
    let navigator = use_navigator();
    let mut refresh_nonce = use_signal(|| 0u64);

    // Interactive modal/sheet state
    let mut tagging_email = use_signal(|| Option::<Email>::None);
    let mut selected_trip_id = use_signal(|| Option::<String>::None);
    let mut tagging_busy = use_signal(|| false);
    let mut show_create_trip = use_signal(|| false);
    let mut creating_trip = use_signal(|| false);

    let trips_resource = use_resource(move || {
        let _nonce = refresh_nonce();
        async move { api::list_trips().await }
    });

    let suggested_resource = use_resource(move || {
        let _nonce = refresh_nonce();
        async move { api::list_travel_emails(Some(30)).await }
    });

    // Keep global TRIPS cache warm for badges across screens
    use_effect(move || {
        if let Some(Ok(resp)) = &*trips_resource.read() {
            let mapped: Vec<Trip> = resp.trips.iter().map(map_api_trip).collect();
            *TRIPS.write() = mapped;
        }
    });

    let trips = use_memo(move || match &*trips_resource.read_unchecked() {
        Some(Ok(resp)) => resp.trips.iter().map(map_api_trip).collect::<Vec<_>>(),
        _ => Vec::new(),
    });

    let trip_error = use_memo(move || match &*trips_resource.read_unchecked() {
        Some(Err(err)) => Some(friendly_api_error(err)),
        _ => None,
    });

    let suggested_emails = use_memo(move || match &*suggested_resource.read_unchecked() {
        Some(Ok(resp)) => resp
            .emails
            .iter()
            .filter(|e| e.trip_id.is_none())
            .take(8)
            .map(map_api_email)
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    });

    let suggested_error = use_memo(move || match &*suggested_resource.read_unchecked() {
        Some(Err(err)) => Some(friendly_api_error(err)),
        _ => None,
    });

    let on_confirm_tag = move |_| {
        let Some(email) = tagging_email() else {
            return;
        };
        let Some(trip_id) = selected_trip_id() else {
            notify_error("Choose a trip first");
            return;
        };
        tagging_busy.set(true);
        spawn(async move {
            let tag = format!("trip:{trip_id}");
            match api::tag_email(&email.id, &tag).await {
                Ok(_) => {
                    notify_success("Added email to trip");
                    tagging_email.set(None);
                    selected_trip_id.set(None);
                    refresh_nonce += 1;
                }
                Err(err) => notify_error(friendly_api_error(&err)),
            }
            tagging_busy.set(false);
        });
    };

    let on_create_trip_submit = move |input: NewTripSubmission| {
        creating_trip.set(true);
        spawn(async move {
            match api::create_trip(&input.name, &input.date_range).await {
                Ok(created) => {
                    notify_success(format!("Created \"{}\"", created.name));
                    show_create_trip.set(false);
                    if tagging_email().is_some() {
                        selected_trip_id.set(Some(created.id));
                    } else {
                        *SELECTED_TRIP.write() = Some(created.id);
                    }
                    refresh_nonce += 1;
                }
                Err(err) => notify_error(friendly_api_error(&err)),
            }
            creating_trip.set(false);
        });
    };

    let default_new_trip_name = format!("Trip {}", trips().len() + 1);

    rsx! {
        div { class: "flex flex-col min-h-full bg-background",
            AppHeader {}

            div { class: "w-full max-w-lg mx-auto pt-5 pb-6",
                // Upcoming Trips section
                section { aria_label: "Upcoming Trips",
                    div { class: "flex items-center justify-between px-4 mb-3",
                        h2 { class: "text-lg font-bold tracking-[-0.015em] text-foreground",
                            "Upcoming Trips"
                        }
                        if !trips().is_empty() {
                            button {
                                r#type: "button",
                                class: "inline-flex items-center gap-0.5 text-xs font-semibold text-primary hover:underline min-h-9 px-2 -mr-2",
                                onclick: move |_| {
                                    navigator.push(Route::Trips {});
                                },
                                span { "See all" }
                                Icon { icon: LdChevronRight, width: 14, height: 14 }
                            }
                        }
                    }

                    if trips_resource.read_unchecked().is_none() {
                        div { class: "flex gap-3 px-4 overflow-hidden",
                            for i in 0..2 {
                                div {
                                    key: "home-trip-skeleton-{i}",
                                    class: "w-[82%] min-w-[272px] shrink-0 voyage-card rounded-2xl p-4 animate-pulse",
                                    div { class: "flex gap-3.5 mb-3",
                                        div { class: "w-16 h-16 rounded-xl bg-surface-subtle shrink-0" }
                                        div { class: "flex-1 space-y-2 pt-1",
                                            div { class: "h-4 w-3/4 rounded bg-surface-subtle" }
                                            div { class: "h-3 w-1/2 rounded bg-surface-subtle" }
                                        }
                                    }
                                    div { class: "flex gap-2 mb-3",
                                        div { class: "h-6 w-20 rounded-full bg-surface-subtle" }
                                        div { class: "h-6 w-24 rounded-full bg-surface-subtle" }
                                    }
                                    div { class: "h-1.5 w-full rounded-full bg-surface-subtle" }
                                }
                            }
                        }
                    } else if let Some(err) = trip_error() {
                        div { class: "px-4",
                            ErrorBanner {
                                message: err,
                                on_retry: move |_| refresh_nonce += 1,
                            }
                        }
                    } else if trips().is_empty() {
                        div { class: "px-4",
                            EmptyState {
                                title: "No trips yet".to_string(),
                                description: "Create a trip to organize flights, hotels, and bookings into one timeline.".to_string(),
                                icon: rsx! { Icon { icon: LdLuggage, width: 22, height: 22 } },
                                action_label: Some("Create First Trip".to_string()),
                                on_action: move |_| show_create_trip.set(true),
                            }
                        }
                    } else {
                        // Horizontal snap carousel with peeking next card
                        div { class: "flex gap-3 px-4 pb-1 overflow-x-auto snap-x snap-mandatory scrollbar-hide",
                            for (idx, trip) in trips().iter().enumerate() {
                                TripCard {
                                    key: "{idx}-{trip.id}",
                                    trip: trip.clone(),
                                    carousel: true,
                                    on_click: move |id: String| {
                                        *SELECTED_TRIP.write() = Some(id);
                                        navigator.push(Route::Itinerary {});
                                    },
                                }
                            }
                        }
                    }
                }

                // Suggested Emails section (clean stacked title + subtitle, live untagged API emails)
                section { class: "mt-7 px-4", aria_label: "Suggested Emails",
                    div { class: "mb-3",
                        h2 { class: "text-lg font-bold tracking-[-0.015em] text-foreground",
                            "Suggested Emails"
                        }
                        p { class: "text-xs text-muted mt-0.5",
                            "We think these are travel-related"
                        }
                    }

                    if suggested_resource.read_unchecked().is_none() {
                        for i in 0..3 {
                            div {
                                key: "home-email-skel-{i}",
                                class: "voyage-card rounded-2xl p-3.5 mb-2.5 flex items-center gap-3 animate-pulse",
                                div { class: "w-10 h-10 rounded-full bg-surface-subtle shrink-0" }
                                div { class: "flex-1 space-y-2",
                                    div { class: "h-3.5 w-3/4 rounded bg-surface-subtle" }
                                    div { class: "h-3 w-1/2 rounded bg-surface-subtle" }
                                }
                                div { class: "h-9 w-16 rounded-full bg-surface-subtle shrink-0" }
                            }
                        }
                    } else if let Some(err) = suggested_error() {
                        ErrorBanner {
                            message: err,
                            on_retry: move |_| refresh_nonce += 1,
                        }
                    } else if suggested_emails().is_empty() {
                        EmptyState {
                            title: "All caught up".to_string(),
                            description: "No untagged travel confirmations waiting right now. Browse all emails to search older bookings.".to_string(),
                            icon: rsx! { Icon { icon: LdInbox, width: 22, height: 22 } },
                            action_label: Some("Browse Emails".to_string()),
                            on_action: move |_| {
                                navigator.push(Route::EmailList {});
                            },
                        }
                    } else {
                        for (idx, email) in suggested_emails().iter().enumerate() {
                            SuggestedEmailCard {
                                key: "{idx}-{email.id}",
                                email: email.clone(),
                                on_open: move |id: String| {
                                    *SELECTED_EMAIL.write() = Some(id);
                                    navigator.push(Route::EmailDetail {});
                                },
                                on_tag: {
                                    let email_clone = email.clone();
                                    move |_id: String| {
                                        selected_trip_id.set(trips().first().map(|t| t.id.clone()));
                                        tagging_email.set(Some(email_clone.clone()));
                                    }
                                },
                            }
                        }
                    }
                }
            }

            // Tag-to-Trip sheet triggered from Suggested Email "Tag it"
            TagTripSheet {
                open: tagging_email().is_some(),
                email_subject: tagging_email().map(|e| e.subject).unwrap_or_default(),
                trips: trips(),
                loading_trips: trips_resource.read_unchecked().is_none(),
                selected_trip_id: selected_trip_id(),
                saving: tagging_busy(),
                on_select: move |id: String| selected_trip_id.set(Some(id)),
                on_new_trip: move |_| show_create_trip.set(true),
                on_confirm: on_confirm_tag,
                on_close: move |_| tagging_email.set(None),
            }

            // Native Dioxus Create Trip modal
            CreateTripModal {
                open: show_create_trip(),
                default_name: default_new_trip_name,
                submitting: creating_trip(),
                on_close: move |_| show_create_trip.set(false),
                on_submit: on_create_trip_submit,
            }
        }
    }
}
