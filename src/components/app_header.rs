use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdMoon, LdSettings, LdSun};
use dioxus_free_icons::Icon;

use crate::components::brand::VoyageLogoMark;
use crate::config::{set_theme, ThemePreference, THEME_PREF};
use crate::Route;

#[component]
pub fn AppHeader(#[props(default)] title: Option<String>) -> Element {
    let navigator = use_navigator();
    let theme = THEME_PREF();

    let on_toggle_theme = move |_| {
        let next = match THEME_PREF() {
            ThemePreference::Dark => ThemePreference::Light,
            ThemePreference::Light => ThemePreference::Dark,
            ThemePreference::System => ThemePreference::Dark,
        };
        set_theme(next);
    };

    let is_settings = title.as_deref() == Some("Settings");

    rsx! {
        header { class: "relative overflow-hidden bg-card border-b border-border rounded-b-2xl pt-safe shadow-xs",
            // Ultra-subtle dotted cartographic texture matching the original comps
            svg {
                class: "absolute inset-0 w-full h-full pointer-events-none select-none opacity-[0.07] dark:opacity-[0.12] text-primary",
                view_box: "0 0 400 72",
                preserve_aspect_ratio: "xMidYMid slice",
                xmlns: "http://www.w3.org/2000/svg",
                "aria-hidden": "true",
                defs {
                    pattern { id: "voyage-dots", width: "10", height: "10", pattern_units: "userSpaceOnUse",
                        circle { cx: "2", cy: "2", r: "1", fill: "currentColor" }
                    }
                }
                rect { width: "400", height: "72", fill: "url(#voyage-dots)" }
            }

            div { class: "relative max-w-lg mx-auto flex items-center justify-between px-4 py-3",
                button {
                    r#type: "button",
                    class: "flex items-center gap-2 text-left rounded-lg focus-visible:outline-primary",
                    aria_label: "Voyage Home",
                    onclick: move |_| {
                        navigator.push(Route::Home {});
                    },
                    VoyageLogoMark { size: 24, class: "text-primary".to_string() }
                    span { class: "text-xl font-bold tracking-[-0.02em] text-primary",
                        if let Some(t) = title {
                            "{t}"
                        } else {
                            "Voyage"
                        }
                    }
                }

                div { class: "flex items-center gap-1",
                    button {
                        r#type: "button",
                        class: "w-11 h-11 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-surface-subtle transition-colors active:scale-[0.96]",
                        aria_label: "Switch color theme",
                        title: "Toggle theme",
                        onclick: on_toggle_theme,
                        match theme {
                            ThemePreference::Dark => rsx! { Icon { icon: LdSun, width: 20, height: 20 } },
                            _ => rsx! { Icon { icon: LdMoon, width: 20, height: 20 } },
                        }
                    }
                    if !is_settings {
                        button {
                            r#type: "button",
                            class: "w-11 h-11 -mr-1.5 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-surface-subtle transition-colors active:scale-[0.96]",
                            aria_label: "Open settings",
                            onclick: move |_| {
                                navigator.push(Route::Settings {});
                            },
                            Icon { icon: LdSettings, width: 20, height: 20 }
                        }
                    }
                }
            }
        }
    }
}
