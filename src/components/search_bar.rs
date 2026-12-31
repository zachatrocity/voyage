use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{LdCircleHelp, LdSearch, LdX};
use dioxus_free_icons::Icon;

#[component]
pub fn SearchBar(
    value: String,
    on_change: EventHandler<String>,
    #[props(default = "Search travel emails...".to_string())] placeholder: String,
) -> Element {
    let mut show_help = use_signal(|| false);
    let has_value = !value.is_empty();

    rsx! {
        div { class: "px-4 pt-3 pb-2.5",
            div { class: "flex items-center gap-2 bg-surface-subtle rounded-full pl-3.5 pr-1.5 min-h-11 border border-border focus-within:border-primary focus-within:bg-card transition-colors",
                Icon { icon: LdSearch, width: 17, height: 17, class: "text-muted shrink-0" }
                input {
                    r#type: "search",
                    class: "flex-1 min-w-0 bg-transparent text-sm text-foreground placeholder:text-muted outline-none py-2",
                    placeholder: "{placeholder}",
                    aria_label: "Search travel emails",
                    value: "{value}",
                    oninput: move |e| on_change.call(e.value()),
                }

                if has_value {
                    button {
                        r#type: "button",
                        class: "w-9 h-9 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-border/40 transition-colors shrink-0",
                        aria_label: "Clear search",
                        onclick: move |_| on_change.call(String::new()),
                        Icon { icon: LdX, width: 16, height: 16 }
                    }
                }

                button {
                    r#type: "button",
                    class: if show_help() {
                        "w-9 h-9 rounded-full flex items-center justify-center text-primary bg-primary/14 transition-colors shrink-0"
                    } else {
                        "w-9 h-9 rounded-full flex items-center justify-center text-muted hover:text-foreground hover:bg-border/40 transition-colors shrink-0"
                    },
                    aria_label: "Search syntax tips",
                    aria_expanded: "{show_help()}",
                    onclick: move |_| show_help.set(!show_help()),
                    Icon { icon: LdCircleHelp, width: 17, height: 17 }
                }
            }

            if show_help() {
                div { class: "mt-2 rounded-2xl border border-border bg-card px-3.5 py-3 text-xs text-muted shadow-sm animate-fade-in",
                    div { class: "flex items-center justify-between mb-1.5",
                        span { class: "font-semibold text-foreground", "Search syntax tips" }
                        button {
                            r#type: "button",
                            class: "text-xs font-medium text-primary hover:underline",
                            onclick: move |_| show_help.set(false),
                            "Done"
                        }
                    }
                    div { class: "flex flex-wrap gap-1.5 mt-1",
                        for example in [
                            "from:delta",
                            "subject:\"flight\"",
                            "category:hotel",
                            "tag:unread",
                            "date:2026-04-01..2026-04-30",
                        ] {
                            button {
                                r#type: "button",
                                class: "font-mono text-[11px] px-2.5 py-1 rounded-full bg-surface-subtle text-foreground hover:border-primary border border-border transition-colors",
                                onclick: move |_| {
                                    on_change.call(example.to_string());
                                    show_help.set(false);
                                },
                                "{example}"
                            }
                        }
                    }
                }
            }
        }
    }
}
