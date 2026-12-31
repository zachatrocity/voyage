use crate::Route;
use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdHome, LdLuggage, LdMail, LdSettings};
use dioxus_free_icons::Icon;

#[component]
fn NavItem(
    id: &'static str,
    label: &'static str,
    active_tab: String,
    to: Route,
    children: Element,
) -> Element {
    let is_active = active_tab == id;
    let text_class = if is_active {
        "text-primary font-semibold"
    } else {
        "text-muted font-medium"
    };
    let pill_class = if is_active {
        "bg-primary/14 text-primary"
    } else {
        "bg-transparent text-muted group-hover:bg-surface-subtle"
    };

    rsx! {
        Link {
            to: to,
            class: "group flex-1 flex flex-col items-center justify-center min-h-14 py-1.5 gap-0.5 no-underline transition-colors active:scale-[0.97]",
            aria_current: if is_active { "page" } else { "false" },
            div { class: "w-14 h-7 rounded-full flex items-center justify-center transition-colors {pill_class}",
                {children}
            }
            span { class: "text-[11px] leading-tight tracking-[0.01em] {text_class}", "{label}" }
        }
    }
}

#[component]
pub fn BottomNavBar(active_tab: String) -> Element {
    rsx! {
        nav {
            aria_label: "Main navigation",
            class: "fixed bottom-0 left-0 right-0 bg-card/95 backdrop-blur-md border-t border-border pb-safe z-40",
            div { class: "max-w-lg mx-auto flex items-center justify-around px-2",
                NavItem { id: "home", label: "Home", active_tab: active_tab.clone(), to: Route::Home {},
                    Icon { icon: LdHome, width: 20, height: 20 }
                }
                NavItem { id: "emails", label: "Emails", active_tab: active_tab.clone(), to: Route::EmailList {},
                    Icon { icon: LdMail, width: 20, height: 20 }
                }
                NavItem { id: "trips", label: "Trips", active_tab: active_tab.clone(), to: Route::Trips {},
                    Icon { icon: LdLuggage, width: 20, height: 20 }
                }
                NavItem { id: "settings", label: "Settings", active_tab: active_tab.clone(), to: Route::Settings {},
                    Icon { icon: LdSettings, width: 20, height: 20 }
                }
            }
        }
    }
}
