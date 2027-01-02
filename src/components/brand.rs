use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{
    LdBuilding2, LdCar, LdCheck, LdCircleAlert, LdCompass, LdCopy, LdPlane, LdRefreshCw, LdShip,
    LdTicket, LdTrainFront,
};
use dioxus_free_icons::Icon;

use crate::notification::notify_success;
use crate::types::Category;
use crate::utils::copy_to_clipboard;

/// Custom Voyage geometric paper-plane / compass brand mark (replaces raw airplane emoji).
#[component]
pub fn VoyageLogoMark(
    #[props(default = 22)] size: u32,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        svg {
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            xmlns: "http://www.w3.org/2000/svg",
            class: "shrink-0 {class}",
            "aria-hidden": "true",
            // Outer compass arc
            path {
                d: "M12 2.5C6.75 2.5 2.5 6.75 2.5 12C2.5 17.25 6.75 21.5 12 21.5C15.9 21.5 19.25 19.15 20.72 15.78",
                stroke: "currentColor",
                stroke_width: "1.75",
                stroke_linecap: "round",
                opacity: "0.35",
            }
            // Paper plane trajectory vector
            path {
                d: "M21 3L10.5 13.5",
                stroke: "currentColor",
                stroke_width: "1.85",
                stroke_linecap: "round",
                stroke_linejoin: "round",
            }
            path {
                d: "M21 3L14.2 20.5L10.5 13.5L3.5 9.8L21 3Z",
                fill: "currentColor",
                fill_opacity: "0.18",
                stroke: "currentColor",
                stroke_width: "1.85",
                stroke_linecap: "round",
                stroke_linejoin: "round",
            }
        }
    }
}

/// Uniform Lucide vector icon for every travel category (replaces raw emojis).
#[component]
pub fn CategoryIcon(
    category: Category,
    #[props(default = 16)] size: u32,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        match category {
            Category::Flight => rsx! { Icon { icon: LdPlane, width: size, height: size, class: "{class}" } },
            Category::Hotel => rsx! { Icon { icon: LdBuilding2, width: size, height: size, class: "{class}" } },
            Category::CarRental => rsx! { Icon { icon: LdCar, width: size, height: size, class: "{class}" } },
            Category::Transport => rsx! { Icon { icon: LdTrainFront, width: size, height: size, class: "{class}" } },
            Category::Cruise => rsx! { Icon { icon: LdShip, width: size, height: size, class: "{class}" } },
            Category::Activity => rsx! { Icon { icon: LdTicket, width: size, height: size, class: "{class}" } },
            Category::Other => rsx! { Icon { icon: LdCompass, width: size, height: size, class: "{class}" } },
        }
    }
}

/// Solid category-colored circular medallion with a crisp Lucide icon.
#[component]
pub fn CategoryCircle(
    category: Category,
    #[props(default = 40)] size_px: u32,
    #[props(default = 18)] icon_size: u32,
) -> Element {
    let tone = category.icon_circle_class();
    let style = format!("width: {size_px}px; height: {size_px}px;");
    rsx! {
        div {
            class: "rounded-full flex items-center justify-center shrink-0 shadow-xs {tone}",
            style: "{style}",
            "aria-hidden": "true",
            CategoryIcon { category, size: icon_size }
        }
    }
}

/// Accessible tinted category pill with Lucide icon + crisp text.
#[component]
pub fn CategoryPill(category: Category) -> Element {
    let tone = category.pill_class();
    rsx! {
        span { class: "inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs font-medium whitespace-nowrap {tone}",
            CategoryIcon { category: category.clone(), size: 12 }
            "{category.label()}"
        }
    }
}

/// One-tap copyable confirmation / PNR code strip (`font-mono tabular-nums`).
#[component]
pub fn ConfirmationChip(
    code: String,
    #[props(default = false)] compact: bool,
    #[props(default)] label: Option<String>,
) -> Element {
    let mut copied = use_signal(|| false);
    let code_for_click = code.clone();
    let chip_label = label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Conf")
        .to_string();

    let pad_cls = if compact {
        "px-2 py-0.5 text-[11px]"
    } else {
        "px-3 py-1.5 text-xs"
    };

    rsx! {
        button {
            r#type: "button",
            class: "inline-flex items-center gap-1.5 rounded-lg border border-border-strong bg-surface-subtle hover:border-primary text-foreground font-mono tabular-nums font-semibold transition-colors active:scale-[0.98] {pad_cls}",
            aria_label: "Copy confirmation code {code}",
            onclick: move |evt| {
                evt.stop_propagation();
                let value = code_for_click.clone();
                spawn(async move {
                    if copy_to_clipboard(&value).await {
                        copied.set(true);
                        notify_success(format!("Copied {value}"));
                        crate::utils::sleep_ms(1_800).await;
                        copied.set(false);
                    }
                });
            },
            span { class: "text-[10px] font-sans font-medium uppercase tracking-wider text-muted",
                "{chip_label}"
            }
            span { "{code}" }
            if copied() {
                Icon { icon: LdCheck, width: 12, height: 12, class: "text-success" }
            } else {
                Icon { icon: LdCopy, width: 12, height: 12, class: "text-muted" }
            }
        }
    }
}

/// Theme-aware error banner with optional one-tap Retry CTA.
#[component]
pub fn ErrorBanner(
    message: String,
    #[props(default)] on_retry: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        div {
            role: "alert",
            class: "rounded-xl border border-danger-border bg-danger-surface px-4 py-3 flex items-start gap-3",
            Icon { icon: LdCircleAlert, width: 18, height: 18, class: "text-danger shrink-0 mt-0.5" }
            div { class: "flex-1 min-w-0",
                p { class: "text-sm text-foreground leading-snug", "{message}" }
                if let Some(retry) = on_retry {
                    button {
                        r#type: "button",
                        class: "mt-2 inline-flex items-center gap-1.5 rounded-full border border-danger-border bg-card px-3 py-1.5 text-xs font-semibold text-danger hover:opacity-90 active:scale-[0.98] transition-all",
                        onclick: move |_| retry.call(()),
                        Icon { icon: LdRefreshCw, width: 12, height: 12 }
                        "Try again"
                    }
                }
            }
        }
    }
}

/// Purposeful Operate-mode empty state with Lucide medallion and optional action button.
#[component]
pub fn EmptyState(
    title: String,
    description: String,
    icon: Element,
    #[props(default)] action_label: Option<String>,
    #[props(default)] on_action: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        div { class: "voyage-card rounded-2xl px-6 py-8 flex flex-col items-center text-center",
            div { class: "w-12 h-12 rounded-2xl bg-surface-subtle text-primary flex items-center justify-center mb-3",
                {icon}
            }
            h3 { class: "text-base font-semibold text-foreground mb-1", "{title}" }
            p { class: "text-sm text-muted max-w-xs leading-relaxed", "{description}" }
            if let (Some(label), Some(handler)) = (action_label, on_action) {
                button {
                    r#type: "button",
                    class: "mt-4 inline-flex items-center justify-center min-h-11 px-5 py-2.5 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground text-sm font-semibold transition-all active:scale-[0.98]",
                    onclick: move |_| handler.call(()),
                    "{label}"
                }
            }
        }
    }
}
