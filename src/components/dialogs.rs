use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdCalendar, LdPlus, LdX};
use dioxus_free_icons::Icon;

use crate::components::trip_chip::TripChip;
use crate::types::Trip;

#[derive(Debug, Clone, PartialEq)]
pub struct NewTripSubmission {
    pub name: String,
    pub date_range: String,
}

fn format_iso_date(iso: &str) -> Option<String> {
    let mut parts = iso.trim().split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    let month_name = match month {
        "01" => "Jan",
        "02" => "Feb",
        "03" => "Mar",
        "04" => "Apr",
        "05" => "May",
        "06" => "Jun",
        "07" => "Jul",
        "08" => "Aug",
        "09" => "Sep",
        "10" => "Oct",
        "11" => "Nov",
        "12" => "Dec",
        _ => return None,
    };
    let day = day.trim_start_matches('0');
    let day = if day.is_empty() { "0" } else { day };
    Some(format!("{month_name} {day}, {year}"))
}

pub fn format_date_range(start_iso: &str, end_iso: &str) -> String {
    match (format_iso_date(start_iso), format_iso_date(end_iso)) {
        (Some(s), Some(e)) => format!("{s} – {e}"),
        (Some(s), None) => format!("Starting {s}"),
        (None, Some(e)) => format!("Until {e}"),
        (None, None) => "Dates TBD".to_string(),
    }
}

/// Native-feeling Voyage Dioxus modal for creating a new trip (replaces raw DOM/JS popup).
#[component]
pub fn CreateTripModal(
    open: bool,
    default_name: String,
    #[props(default = false)] submitting: bool,
    on_close: EventHandler<()>,
    on_submit: EventHandler<NewTripSubmission>,
) -> Element {
    let mut name = use_signal(|| default_name.clone());
    let mut start_date = use_signal(String::new);
    let mut end_date = use_signal(String::new);
    let mut validation_error = use_signal(|| Option::<String>::None);

    use_effect(use_reactive!(|(open, default_name)| {
        if open {
            name.set(default_name);
            start_date.set(String::new());
            end_date.set(String::new());
            validation_error.set(None);
        }
    }));

    if !open {
        return rsx! {};
    }

    let preview_range = format_date_range(&start_date(), &end_date());

    let mut submit_action = move || {
        let trimmed_name = name().trim().to_string();
        if trimmed_name.is_empty() {
            validation_error.set(Some("Please enter a trip name.".to_string()));
            return;
        }
        let s = start_date().trim().to_string();
        let e = end_date().trim().to_string();
        if !s.is_empty() && !e.is_empty() && e < s {
            validation_error.set(Some(
                "End date must be on or after the start date.".to_string(),
            ));
            return;
        }
        validation_error.set(None);
        on_submit.call(NewTripSubmission {
            name: trimmed_name,
            date_range: format_date_range(&s, &e),
        });
    };

    rsx! {
        div {
            class: "fixed inset-0 z-[70] flex items-end sm:items-center justify-center bg-black/55 backdrop-blur-[2px] animate-fade-in",
            role: "dialog",
            aria_modal: "true",
            aria_label: "Create a new trip",
            tabindex: "-1",
            onkeydown: move |evt| {
                if evt.key() == Key::Escape && !submitting {
                    on_close.call(());
                }
            },
            onclick: move |_| {
                if !submitting {
                    on_close.call(());
                }
            },

            div {
                class: "w-full max-w-md bg-card border-t sm:border border-border rounded-t-3xl sm:rounded-2xl voyage-sheet px-5 pt-3 pb-6 pb-safe animate-sheet-up",
                onclick: move |evt| evt.stop_propagation(),

                // Sheet handle on mobile
                div { class: "flex justify-center pb-3 sm:hidden",
                    div { class: "w-10 h-1 rounded-full bg-border-strong" }
                }

                div { class: "flex items-center justify-between mb-4",
                    div {
                        h2 { class: "text-lg font-bold text-foreground", "New Trip" }
                        p { class: "text-xs text-muted mt-0.5", "Group travel confirmations into one timeline" }
                    }
                    button {
                        r#type: "button",
                        class: "w-11 h-11 -mr-2 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-surface-subtle transition-colors",
                        aria_label: "Close new trip dialog",
                        onclick: move |_| on_close.call(()),
                        Icon { icon: LdX, width: 20, height: 20 }
                    }
                }

                div { class: "space-y-3.5",
                    div {
                        label { class: "block text-xs font-semibold text-foreground mb-1.5",
                            "Trip name"
                        }
                        input {
                            r#type: "text",
                            class: "input",
                            placeholder: "e.g. 2026 Caribbean Cruise",
                            value: "{name}",
                            oninput: move |e| {
                                name.set(e.value());
                                validation_error.set(None);
                            },
                        }
                    }

                    div { class: "grid grid-cols-2 gap-3",
                        div {
                            label { class: "block text-xs font-semibold text-foreground mb-1.5",
                                "Start date"
                            }
                            input {
                                r#type: "date",
                                class: "input tabular-nums",
                                value: "{start_date}",
                                oninput: move |e| {
                                    start_date.set(e.value());
                                    validation_error.set(None);
                                },
                            }
                        }
                        div {
                            label { class: "block text-xs font-semibold text-foreground mb-1.5",
                                "End date"
                            }
                            input {
                                r#type: "date",
                                class: "input tabular-nums",
                                value: "{end_date}",
                                oninput: move |e| {
                                    end_date.set(e.value());
                                    validation_error.set(None);
                                },
                            }
                        }
                    }

                    // Live formatted range preview
                    div { class: "flex items-center gap-2 rounded-xl bg-surface-subtle px-3 py-2 text-xs text-muted tabular-nums",
                        Icon { icon: LdCalendar, width: 14, height: 14, class: "text-primary shrink-0" }
                        span { "{preview_range}" }
                    }

                    if let Some(err) = validation_error() {
                        p {
                            role: "alert",
                            class: "text-xs font-medium text-danger",
                            "{err}"
                        }
                    }
                }

                div { class: "mt-5 flex items-center gap-2.5",
                    button {
                        r#type: "button",
                        class: "flex-1 min-h-11 rounded-full border border-border-strong bg-card text-foreground text-sm font-semibold hover:bg-surface-subtle transition-colors",
                        disabled: submitting,
                        onclick: move |_| on_close.call(()),
                        "Cancel"
                    }
                    button {
                        r#type: "button",
                        class: "flex-1 min-h-11 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground text-sm font-semibold transition-all active:scale-[0.98] disabled:opacity-55",
                        disabled: submitting,
                        onclick: move |_| submit_action(),
                        if submitting { "Creating..." } else { "Create Trip" }
                    }
                }
            }
        }
    }
}

/// Native-feeling Dioxus confirmation dialog for destructive actions (replaces `window.confirm`).
#[component]
pub fn ConfirmDialog(
    open: bool,
    title: String,
    message: String,
    confirm_label: String,
    #[props(default = false)] busy: bool,
    on_cancel: EventHandler<()>,
    on_confirm: EventHandler<()>,
) -> Element {
    if !open {
        return rsx! {};
    }

    rsx! {
        div {
            class: "fixed inset-0 z-[75] flex items-center justify-center p-4 bg-black/55 backdrop-blur-[2px] animate-fade-in",
            role: "alertdialog",
            aria_modal: "true",
            aria_label: "{title}",
            tabindex: "-1",
            onkeydown: move |evt| {
                if evt.key() == Key::Escape && !busy {
                    on_cancel.call(());
                }
            },
            onclick: move |_| {
                if !busy {
                    on_cancel.call(());
                }
            },

            div {
                class: "w-full max-w-sm bg-card border border-border rounded-2xl voyage-elevated p-5 animate-sheet-up",
                onclick: move |evt| evt.stop_propagation(),

                h2 { class: "text-base font-bold text-foreground mb-1.5", "{title}" }
                p { class: "text-sm text-muted leading-relaxed", "{message}" }

                div { class: "mt-5 flex items-center gap-2.5",
                    button {
                        r#type: "button",
                        class: "flex-1 min-h-11 rounded-full border border-border-strong bg-card text-foreground text-sm font-semibold hover:bg-surface-subtle transition-colors",
                        disabled: busy,
                        onclick: move |_| on_cancel.call(()),
                        "Cancel"
                    }
                    button {
                        r#type: "button",
                        class: "flex-1 min-h-11 rounded-full bg-danger text-white text-sm font-semibold hover:opacity-92 transition-all active:scale-[0.98] disabled:opacity-55",
                        disabled: busy,
                        onclick: move |_| on_confirm.call(()),
                        if busy { "Working..." } else { "{confirm_label}" }
                    }
                }
            }
        }
    }
}

/// Reusable modal bottom sheet to assign an email to an existing or newly created trip.
#[component]
pub fn TagTripSheet(
    open: bool,
    email_subject: String,
    trips: Vec<Trip>,
    loading_trips: bool,
    selected_trip_id: Option<String>,
    #[props(default = false)] saving: bool,
    on_select: EventHandler<String>,
    on_new_trip: EventHandler<()>,
    on_confirm: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    if !open {
        return rsx! {};
    }

    rsx! {
        div {
            class: "fixed inset-0 z-[60] flex items-end justify-center bg-black/45 backdrop-blur-[2px] animate-fade-in",
            role: "dialog",
            aria_modal: "true",
            aria_label: "Add email to trip",
            tabindex: "-1",
            onkeydown: move |evt| {
                if evt.key() == Key::Escape && !saving {
                    on_close.call(());
                }
            },
            onclick: move |_| {
                if !saving {
                    on_close.call(());
                }
            },

            div {
                class: "w-full max-w-lg bg-card border-t border-border rounded-t-3xl voyage-sheet px-5 pt-3 pb-6 pb-safe animate-sheet-up",
                onclick: move |evt| evt.stop_propagation(),

                // Grabber handle
                div { class: "flex justify-center pb-3",
                    div { class: "w-10 h-1 rounded-full bg-border-strong" }
                }

                div { class: "flex items-start justify-between gap-3 mb-4",
                    div { class: "min-w-0",
                        h3 { class: "text-lg font-bold text-foreground", "Add to Trip" }
                        p { class: "text-xs text-muted mt-0.5 line-clamp-1",
                            if email_subject.is_empty() {
                                "Choose a trip label for this email"
                            } else {
                                "{email_subject}"
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "w-11 h-11 -mr-2 -mt-1 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-surface-subtle transition-colors shrink-0",
                        aria_label: "Close trip picker",
                        onclick: move |_| on_close.call(()),
                        Icon { icon: LdX, width: 20, height: 20 }
                    }
                }

                div { class: "flex flex-wrap gap-2 mb-5 max-h-48 overflow-y-auto",
                    if loading_trips {
                        for i in 0..3 {
                            div {
                                key: "trip-chip-skel-{i}",
                                class: "h-10 w-32 rounded-full bg-surface-subtle animate-pulse",
                            }
                        }
                    } else {
                        for (idx, trip) in trips.iter().enumerate() {
                            TripChip {
                                key: "{idx}-{trip.id}",
                                trip: trip.clone(),
                                selected: selected_trip_id.as_deref() == Some(trip.id.as_str()),
                                on_click: move |id: String| on_select.call(id),
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "inline-flex items-center gap-1.5 min-h-10 border border-dashed border-cta text-cta rounded-full px-3.5 py-2 text-sm font-semibold hover:bg-cta/10 transition-colors active:scale-[0.98]",
                        onclick: move |_| on_new_trip.call(()),
                        Icon { icon: LdPlus, width: 15, height: 15 }
                        "New Trip"
                    }
                }

                button {
                    r#type: "button",
                    class: "w-full min-h-12 bg-cta hover:bg-cta-hover text-cta-foreground rounded-full py-3 font-semibold text-sm shadow-sm transition-all active:scale-[0.98] disabled:opacity-50",
                    disabled: saving || selected_trip_id.is_none(),
                    onclick: move |_| on_confirm.call(()),
                    if saving { "Saving Tag..." } else { "Confirm Tag" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_valid_date_range() {
        assert_eq!(
            format_date_range("2026-05-28", "2026-06-04"),
            "May 28, 2026 – Jun 4, 2026"
        );
        assert_eq!(format_date_range("", ""), "Dates TBD");
    }
}
