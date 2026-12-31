use dioxus::prelude::*;

use crate::components::brand::CategoryIcon;
use crate::types::Category;

#[derive(Clone, PartialEq)]
pub struct FilterChip {
    pub key: String,
    pub label: String,
}

#[component]
pub fn FilterChips(
    active: String,
    filters: Vec<FilterChip>,
    on_change: EventHandler<String>,
) -> Element {
    rsx! {
        div {
            class: "flex gap-2 px-4 overflow-x-auto pb-2.5 scrollbar-hide",
            role: "tablist",
            aria_label: "Filter emails by category",
            for (idx, filter) in filters.into_iter().enumerate() {
                {
                    let is_active = active == filter.key;
                    let class = if is_active {
                        "inline-flex items-center gap-1.5 min-h-10 bg-primary text-primary-foreground rounded-full px-3.5 py-1.5 text-xs font-semibold whitespace-nowrap cursor-pointer shadow-xs transition-all active:scale-[0.97]"
                    } else {
                        "inline-flex items-center gap-1.5 min-h-10 border border-border-strong text-foreground/85 hover:border-primary/60 rounded-full px-3.5 py-1.5 text-xs font-medium bg-card whitespace-nowrap cursor-pointer transition-all active:scale-[0.97]"
                    };
                    let key = filter.key.clone();
                    let label = filter.label.clone();
                    let show_icon = key != "all";
                    let category = Category::from_key(&key);
                    rsx! {
                        button {
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{is_active}",
                            key: "{idx}-{key}",
                            class: "{class}",
                            onclick: move |_| on_change.call(key.clone()),
                            if show_icon {
                                CategoryIcon { category, size: 14 }
                            }
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
