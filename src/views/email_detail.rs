use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdArrowLeft, LdLuggage, LdShare2, LdTag};
use dioxus_free_icons::Icon;

use crate::api::{self, ApiError};
use crate::components::brand::ErrorBanner;
use crate::components::dialogs::{CreateTripModal, NewTripSubmission, TagTripSheet};
use crate::components::email_detail_card::EmailDetailCard;
use crate::notification::{notify_error, notify_success};
use crate::types::{Email, Trip};
use crate::utils::{friendly_api_error, share_or_copy};
use crate::{Route, SELECTED_EMAIL, TRIPS};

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
pub fn EmailDetail() -> Element {
    let navigator = use_navigator();
    let selected_id = use_memo(move || SELECTED_EMAIL.read().clone());
    let mut selected_trip_id = use_signal(|| Option::<String>::None);
    let mut sheet_open = use_signal(|| false);
    let mut show_create_trip = use_signal(|| false);
    let mut saving_tag = use_signal(|| false);
    let mut creating_trip = use_signal(|| false);
    let mut refresh_nonce = use_signal(|| 0u64);
    let mut trips_refresh_nonce = use_signal(|| 0u64);

    let email_resource = use_resource(move || {
        let email_id = selected_id();
        let _nonce = refresh_nonce();
        async move {
            let id = email_id.ok_or_else(|| ApiError::Network("No email selected".to_string()))?;
            let email = api::get_email(&id).await?;
            Ok::<Email, ApiError>(to_ui_email(&email))
        }
    });

    let trips_resource = use_resource(move || {
        let _nonce = trips_refresh_nonce();
        async move { api::list_trips().await }
    });

    let email_content_resource = use_resource(move || {
        let email_id = selected_id();
        let _nonce = refresh_nonce();
        async move {
            match email_id {
                Some(id) => api::get_email_content(&id).await,
                None => Ok(api::EmailContentResponse {
                    message_id: String::new(),
                    body: String::new(),
                    html_body: None,
                }),
            }
        }
    });

    // Pre-select the email's current trip once loaded
    use_effect(move || {
        if let Some(Ok(email)) = &*email_resource.read() {
            if let Some(ref tid) = email.trip_id {
                if selected_trip_id.peek().is_none() {
                    selected_trip_id.set(Some(tid.clone()));
                }
            }
        }
    });

    // Keep global TRIPS cache fresh when trips are loaded or created from EmailDetail
    use_effect(move || {
        if let Some(Ok(resp)) = &*trips_resource.read() {
            let mapped: Vec<Trip> = resp
                .trips
                .iter()
                .map(|t| Trip {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    date_range: t.date_range.clone(),
                    email_count: t.email_count,
                    confirmed_count: t.confirmed_count,
                })
                .collect();
            *TRIPS.write() = mapped;
        }
    });

    let trips = use_memo(move || match &*trips_resource.read_unchecked() {
        Some(Ok(resp)) => resp
            .trips
            .iter()
            .map(|t| Trip {
                id: t.id.clone(),
                name: t.name.clone(),
                date_range: t.date_range.clone(),
                email_count: t.email_count,
                confirmed_count: t.confirmed_count,
            })
            .collect::<Vec<_>>(),
        _ => TRIPS.read().clone(),
    });

    let current_email = use_memo(move || match &*email_resource.read_unchecked() {
        Some(Ok(email)) => Some(email.clone()),
        _ => None,
    });

    let tagged_trip_name = use_memo(move || {
        let tid = current_email().and_then(|e| e.trip_id)?;
        trips().into_iter().find(|t| t.id == tid).map(|t| t.name)
    });

    let on_share = move |_| {
        let email_opt = current_email();
        spawn(async move {
            let Some(email) = email_opt else {
                return;
            };
            let body = format!("{} — {}\n{}", email.sender, email.date, email.body_preview);
            match share_or_copy(&email.subject, &body, None).await.as_str() {
                "shared" | "cancelled" => {}
                "copied" => notify_success("Email summary copied"),
                _ => notify_error("Unable to share on this device"),
            }
        });
    };

    let on_confirm = move |_| {
        let trip_id = selected_trip_id();
        let email_id = selected_id();

        let Some(trip_id) = trip_id else {
            notify_error("Choose a trip first");
            return;
        };
        let Some(email_id) = email_id else {
            notify_error("No email selected");
            return;
        };

        saving_tag.set(true);
        spawn(async move {
            match api::associate_email_trip(&email_id, &trip_id).await {
                Ok(_) => {
                    notify_success("Tagged email to trip");
                    sheet_open.set(false);
                    refresh_nonce += 1;
                    trips_refresh_nonce += 1;
                }
                Err(err) => notify_error(friendly_api_error(&err)),
            }
            saving_tag.set(false);
        });
    };

    let on_create_trip_submit = move |input: NewTripSubmission| {
        creating_trip.set(true);
        spawn(async move {
            match api::create_trip(&input.name, &input.date_range).await {
                Ok(created) => {
                    selected_trip_id.set(Some(created.id));
                    trips_refresh_nonce += 1;
                    show_create_trip.set(false);
                    notify_success(format!("Created \"{}\"", created.name));
                }
                Err(err) => notify_error(friendly_api_error(&err)),
            }
            creating_trip.set(false);
        });
    };

    let default_trip_name = format!("Trip {}", trips().len() + 1);

    rsx! {
        div { class: "flex flex-col min-h-dvh bg-background",
            // Sticky top bar with safe-area top padding & 44px accessible controls
            header { class: "sticky top-0 z-30 bg-card/95 backdrop-blur-md border-b border-border pt-safe shadow-xs",
                div { class: "max-w-lg mx-auto px-2 py-2 flex items-center gap-1",
                    button {
                        r#type: "button",
                        class: "w-11 h-11 rounded-full flex items-center justify-center text-foreground hover:bg-surface-subtle transition-colors active:scale-[0.95] shrink-0",
                        aria_label: "Go back",
                        onclick: move |_| {
                            if navigator.can_go_back() {
                                navigator.go_back();
                            } else {
                                navigator.push(Route::EmailList {});
                            }
                        },
                        Icon { icon: LdArrowLeft, width: 20, height: 20 }
                    }
                    span { class: "flex-1 text-sm font-semibold text-foreground truncate px-1",
                        match current_email() {
                            Some(email) => email.subject,
                            None => "Email Detail".to_string(),
                        }
                    }
                    button {
                        r#type: "button",
                        class: "w-11 h-11 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-surface-subtle transition-colors active:scale-[0.95] shrink-0",
                        aria_label: "Share email",
                        onclick: on_share,
                        Icon { icon: LdShare2, width: 19, height: 19 }
                    }
                }
            }

            // Natural full-page scroll body (no nested max-h scroll trap!)
            main { class: "flex-1 w-full max-w-lg mx-auto pb-28",
                match &*email_resource.read_unchecked() {
                    None => rsx! {
                        div { class: "mx-4 mt-4 voyage-card rounded-2xl p-5 animate-pulse space-y-3",
                            div { class: "flex items-center gap-3",
                                div { class: "w-11 h-11 rounded-full bg-surface-subtle shrink-0" }
                                div { class: "flex-1 space-y-2",
                                    div { class: "h-4 w-1/2 rounded bg-surface-subtle" }
                                    div { class: "h-3 w-2/3 rounded bg-surface-subtle" }
                                }
                            }
                            div { class: "h-6 w-5/6 rounded bg-surface-subtle mt-2" }
                            div { class: "h-4 w-full rounded bg-surface-subtle" }
                            div { class: "h-4 w-11/12 rounded bg-surface-subtle" }
                            div { class: "h-4 w-3/4 rounded bg-surface-subtle" }
                        }
                    },
                    Some(Err(err)) => rsx! {
                        div { class: "mx-4 mt-4",
                            ErrorBanner {
                                message: friendly_api_error(err),
                                on_retry: move |_| refresh_nonce += 1,
                            }
                        }
                    },
                    Some(Ok(email)) => rsx! {
                        EmailDetailCard {
                            email: email.clone(),
                            full_body: match &*email_content_resource.read_unchecked() {
                                Some(Ok(content)) if !content.body.trim().is_empty() => {
                                    Some(content.body.clone())
                                }
                                _ => None,
                            },
                            full_html: match &*email_content_resource.read_unchecked() {
                                Some(Ok(content)) => content.html_body.clone(),
                                _ => None,
                            },
                            loading_full_body: email_content_resource.read_unchecked().is_none(),
                        }
                    },
                }
            }

            // Sleek collapsible sticky action bar (keeps boarding passes unobstructed while reading!)
            div { class: "fixed inset-x-0 bottom-0 z-40 bg-card/95 backdrop-blur-md border-t border-border pb-safe voyage-sheet",
                div { class: "max-w-lg mx-auto px-4 py-3 flex items-center justify-between gap-3",
                    div { class: "flex items-center gap-2.5 min-w-0",
                        div { class: "w-9 h-9 rounded-full bg-primary/14 text-primary flex items-center justify-center shrink-0",
                            if tagged_trip_name().is_some() {
                                Icon { icon: LdLuggage, width: 17, height: 17 }
                            } else {
                                Icon { icon: LdTag, width: 17, height: 17 }
                            }
                        }
                        div { class: "min-w-0",
                            if let Some(name) = tagged_trip_name() {
                                p { class: "text-[11px] text-muted leading-none mb-0.5", "Tagged to trip" }
                                p { class: "text-sm font-semibold text-foreground truncate", "{name}" }
                            } else {
                                p { class: "text-sm font-semibold text-foreground", "Add to Trip" }
                                p { class: "text-xs text-muted truncate", "Assign a trip timeline label" }
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "min-h-11 px-5 py-2.5 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground text-sm font-semibold shrink-0 shadow-xs transition-all active:scale-[0.97]",
                        onclick: move |_| {
                            if let Some(email) = current_email() {
                                if selected_trip_id().is_none() {
                                    selected_trip_id.set(
                                        email.trip_id.or_else(|| trips().first().map(|t| t.id.clone())),
                                    );
                                }
                            }
                            sheet_open.set(true);
                        },
                        if tagged_trip_name().is_some() {
                            "Change Trip"
                        } else {
                            "Add to Trip"
                        }
                    }
                }
            }

            // Expandable Trip Picker Sheet
            TagTripSheet {
                open: sheet_open(),
                email_subject: current_email().map(|e| e.subject).unwrap_or_default(),
                trips: trips(),
                loading_trips: trips_resource.read_unchecked().is_none(),
                selected_trip_id: selected_trip_id(),
                saving: saving_tag(),
                on_select: move |id: String| selected_trip_id.set(Some(id)),
                on_new_trip: move |_| show_create_trip.set(true),
                on_confirm: on_confirm,
                on_close: move |_| sheet_open.set(false),
            }

            // Native Dioxus Create Trip modal
            CreateTripModal {
                open: show_create_trip(),
                default_name: default_trip_name,
                submitting: creating_trip(),
                on_close: move |_| show_create_trip.set(false),
                on_submit: on_create_trip_submit,
            }
        }
    }
}
