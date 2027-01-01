use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons::{
    LdChevronDown, LdChevronUp, LdEye, LdEyeOff, LdMonitor, LdMoon, LdPlus, LdRefreshCw, LdSun,
    LdTrash2, LdWifi, LdWifiOff, LdX,
};
use dioxus_free_icons::Icon;

use crate::api::{
    get_classifiers, reset_classifiers, update_classifiers, CategoryRule, ClassifiersConfig,
};
use crate::components::app_header::AppHeader;
use crate::components::brand::CategoryIcon;
use crate::components::dialogs::ConfirmDialog;
use crate::config::{
    save_config, set_theme, validate_server, ConnectionStatus, ThemePreference, APP_CONFIG,
    CONNECTION_STATUS, THEME_PREF,
};
use crate::notification::{notify_error, notify_success};
use crate::types::Category;
use crate::utils::{friendly_api_error, strip_emoji_tokens};
use crate::CLASSIFIERS;

#[derive(Clone, PartialEq)]
enum PendingSettingsConfirm {
    RemoveCategory(String),
    ResetClassifiers,
}

#[component]
pub fn Settings() -> Element {
    let config = APP_CONFIG();
    let mut server_url = use_signal(|| config.server_url.clone());
    let mut api_key = use_signal(|| config.api_key.clone());
    let mut show_api_key = use_signal(|| false);
    let mut connecting = use_signal(|| false);

    let mut classifier_loading = use_signal(|| true);
    let mut classifier_saving = use_signal(|| false);
    let mut classifiers = use_signal(|| ClassifiersConfig {
        categories: HashMap::new(),
        category_titles: HashMap::new(),
    });
    let mut expanded_category = use_signal(|| Option::<String>::None);
    let mut new_category = use_signal(String::new);
    let mut draft_domain = use_signal(String::new);
    let mut draft_keyword = use_signal(String::new);
    let mut pending_confirm = use_signal(|| Option::<PendingSettingsConfirm>::None);

    // Sync inputs if config finishes loading from localStorage after mount
    use_effect(move || {
        let cfg = APP_CONFIG();
        if server_url.peek().is_empty() && !cfg.server_url.is_empty() {
            server_url.set(cfg.server_url.clone());
            api_key.set(cfg.api_key.clone());
        }
    });

    // Load classifiers & check server status when configured
    use_effect(move || {
        let cfg = APP_CONFIG();
        if cfg.server_url.trim().is_empty() {
            classifier_loading.set(false);
            return;
        }
        spawn(async move {
            match get_classifiers().await {
                Ok(loaded) => {
                    *CONNECTION_STATUS.write() = ConnectionStatus::Connected;
                    *CLASSIFIERS.write() = Some(loaded.clone());
                    classifiers.set(loaded);
                }
                Err(e) => {
                    *CONNECTION_STATUS.write() = ConnectionStatus::Offline(friendly_api_error(&e));
                }
            }
            classifier_loading.set(false);
        });
    });

    let on_save_connection = move |_| {
        spawn(async move {
            let url = server_url().trim().to_string();
            let key = api_key().trim().to_string();
            if url.is_empty() {
                notify_error("Server URL is required");
                return;
            }
            connecting.set(true);
            match validate_server(&url, &key).await {
                Ok(()) => {
                    save_config(&url, &key).await;
                    notify_success("Connected to Voyage server");
                    if let Ok(loaded) = get_classifiers().await {
                        *CLASSIFIERS.write() = Some(loaded.clone());
                        classifiers.set(loaded);
                        classifier_loading.set(false);
                    }
                }
                Err(e) => notify_error(format!("Connection failed: {e}")),
            }
            connecting.set(false);
        });
    };

    let on_save_classifiers = move |_| {
        spawn(async move {
            classifier_saving.set(true);
            let cfg = classifiers();
            match update_classifiers(&cfg).await {
                Ok(saved) => {
                    *CLASSIFIERS.write() = Some(saved.clone());
                    classifiers.set(saved);
                    notify_success("Classifier rules saved");
                }
                Err(e) => notify_error(friendly_api_error(&e)),
            }
            classifier_saving.set(false);
        });
    };

    let on_confirm_dialog = move |_| {
        let Some(action) = pending_confirm() else {
            return;
        };
        match action {
            PendingSettingsConfirm::RemoveCategory(cat) => {
                let mut cfg = classifiers();
                cfg.categories.remove(&cat);
                cfg.category_titles.remove(&cat);
                classifiers.set(cfg);
                if expanded_category().as_deref() == Some(cat.as_str()) {
                    expanded_category.set(None);
                }
                pending_confirm.set(None);
                notify_success("Category removed (tap Save to apply)");
            }
            PendingSettingsConfirm::ResetClassifiers => {
                pending_confirm.set(None);
                spawn(async move {
                    classifier_saving.set(true);
                    match reset_classifiers().await {
                        Ok(defaults) => {
                            *CLASSIFIERS.write() = Some(defaults.clone());
                            classifiers.set(defaults);
                            notify_success("Classifiers reset to defaults");
                        }
                        Err(e) => notify_error(friendly_api_error(&e)),
                    }
                    classifier_saving.set(false);
                });
            }
        }
    };

    let current_theme = THEME_PREF();
    let status = CONNECTION_STATUS();

    let (confirm_title, confirm_msg, confirm_cta) = match pending_confirm() {
        Some(PendingSettingsConfirm::RemoveCategory(ref cat)) => (
            "Remove category?".to_string(),
            format!(
                "Remove \"{}\" and its matching rules? You can still undo before tapping Save.",
                cat.replace('_', " ")
            ),
            "Remove".to_string(),
        ),
        Some(PendingSettingsConfirm::ResetClassifiers) => (
            "Reset classifiers to defaults?".to_string(),
            "All custom domains and subject keywords will be replaced with Voyage's built-in travel rules."
                .to_string(),
            "Reset Rules".to_string(),
        ),
        None => (String::new(), String::new(), String::new()),
    };

    rsx! {
        div { class: "flex flex-col min-h-full bg-background",
            AppHeader { title: Some("Settings".to_string()) }

            div { class: "w-full max-w-lg mx-auto px-4 pt-5 pb-8 space-y-5",
                // 1. Appearance (System / Light / Dark segmented control)
                section { class: "voyage-card rounded-2xl p-4",
                    div { class: "mb-3",
                        h2 { class: "text-base font-bold text-foreground", "Appearance" }
                        p { class: "text-xs text-muted mt-0.5", "Follow your device theme or lock Light or Dark mode" }
                    }

                    div {
                        class: "grid grid-cols-3 gap-1.5 p-1 rounded-xl bg-surface-subtle border border-border",
                        role: "radiogroup",
                        aria_label: "Theme appearance",
                        for pref in [ThemePreference::System, ThemePreference::Light, ThemePreference::Dark] {
                            {
                                let active = current_theme == pref;
                                let btn_class = if active {
                                    "min-h-11 rounded-lg bg-card text-primary font-semibold shadow-xs border border-border flex items-center justify-center gap-1.5 text-xs transition-all"
                                } else {
                                    "min-h-11 rounded-lg text-muted hover:text-foreground font-medium flex items-center justify-center gap-1.5 text-xs transition-colors"
                                };
                                rsx! {
                                    button {
                                        key: "{pref.as_str()}",
                                        r#type: "button",
                                        role: "radio",
                                        aria_checked: "{active}",
                                        class: "{btn_class}",
                                        onclick: move |_| set_theme(pref),
                                        match pref {
                                            ThemePreference::System => rsx! { Icon { icon: LdMonitor, width: 15, height: 15 } },
                                            ThemePreference::Light => rsx! { Icon { icon: LdSun, width: 15, height: 15 } },
                                            ThemePreference::Dark => rsx! { Icon { icon: LdMoon, width: 15, height: 15 } },
                                        }
                                        span { "{pref.label()}" }
                                    }
                                }
                            }
                        }
                    }
                }

                // 2. Server Connection with live status badge
                section { class: "voyage-card rounded-2xl p-4",
                    div { class: "flex items-center justify-between gap-2 mb-4",
                        div {
                            h2 { class: "text-base font-bold text-foreground", "Server Connection" }
                            p { class: "text-xs text-muted mt-0.5", "Self-hosted Voyage backend API" }
                        }

                        match &status {
                            ConnectionStatus::Connected => rsx! {
                                span { class: "inline-flex items-center gap-1.5 rounded-full bg-success/15 text-success px-2.5 py-1 text-xs font-semibold shrink-0",
                                    Icon { icon: LdWifi, width: 13, height: 13 }
                                    "Connected"
                                }
                            },
                            ConnectionStatus::Offline(_) => rsx! {
                                span { class: "inline-flex items-center gap-1.5 rounded-full bg-danger-surface border border-danger-border text-danger px-2.5 py-1 text-xs font-semibold shrink-0",
                                    Icon { icon: LdWifiOff, width: 13, height: 13 }
                                    "Offline"
                                }
                            },
                            ConnectionStatus::Unconfigured => rsx! {
                                span { class: "inline-flex items-center rounded-full bg-surface-subtle text-muted px-2.5 py-1 text-xs font-medium shrink-0",
                                    "Not configured"
                                }
                            },
                            ConnectionStatus::Unknown => rsx! {},
                        }
                    }

                    div { class: "space-y-3.5",
                        div {
                            label { class: "block text-xs font-semibold text-foreground mb-1.5",
                                "Server URL"
                            }
                            input {
                                r#type: "url",
                                class: "input",
                                placeholder: "https://voyage.example.com",
                                value: "{server_url}",
                                oninput: move |e: FormEvent| server_url.set(e.value()),
                            }
                        }

                        div {
                            label { class: "block text-xs font-semibold text-foreground mb-1.5",
                                "API Key"
                            }
                            div { class: "relative flex items-center",
                                input {
                                    r#type: if show_api_key() { "text" } else { "password" },
                                    class: "input pr-12",
                                    placeholder: "Optional server API key",
                                    value: "{api_key}",
                                    oninput: move |e: FormEvent| api_key.set(e.value()),
                                }
                                button {
                                    r#type: "button",
                                    class: "absolute right-1 w-10 h-10 rounded-lg flex items-center justify-center text-muted hover:text-foreground transition-colors",
                                    aria_label: if show_api_key() { "Hide API key" } else { "Show API key" },
                                    onclick: move |_| show_api_key.set(!show_api_key()),
                                    if show_api_key() {
                                        Icon { icon: LdEyeOff, width: 17, height: 17 }
                                    } else {
                                        Icon { icon: LdEye, width: 17, height: 17 }
                                    }
                                }
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "mt-4 w-full min-h-12 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground font-semibold text-sm shadow-xs transition-all active:scale-[0.98] disabled:opacity-55",
                        disabled: connecting(),
                        onclick: on_save_connection,
                        if connecting() { "Connecting..." } else { "Save & Connect" }
                    }
                }

                // 3. Email Classifiers (collapsible accordion rows + interactive token chip editors)
                section { class: "voyage-card rounded-2xl p-4",
                    div { class: "mb-4",
                        h2 { class: "text-base font-bold text-foreground", "Email Classifiers" }
                        p { class: "text-xs text-muted mt-0.5",
                            "Customize sender domains and subject keywords used to detect travel emails"
                        }
                    }

                    if classifier_loading() {
                        div { class: "space-y-2.5 animate-pulse",
                            for i in 0..3 {
                                div {
                                    key: "cls-skel-{i}",
                                    class: "h-14 rounded-xl bg-surface-subtle",
                                }
                            }
                        }
                    } else if classifiers().categories.is_empty() && config.server_url.trim().is_empty() {
                        p { class: "text-sm text-muted py-2",
                            "Connect your Voyage server above to manage classifier rules."
                        }
                    } else {
                        {
                            let mut category_names = classifiers().categories.keys().cloned().collect::<Vec<_>>();
                            category_names.sort();
                            rsx! {
                                div { class: "divide-y divide-border rounded-xl border border-border overflow-hidden bg-background/40",
                                    for category in category_names {
                                        {
                                            let cfg_snapshot = classifiers();
                                            let rule = cfg_snapshot
                                                .categories
                                                .get(&category)
                                                .cloned()
                                                .unwrap_or(CategoryRule {
                                                    domains: vec![],
                                                    subject_keywords: vec![],
                                                });
                                            let clean_title = cfg_snapshot
                                                .category_titles
                                                .get(&category)
                                                .map(|s| strip_emoji_tokens(s))
                                                .filter(|s| !s.is_empty())
                                                .unwrap_or_else(|| {
                                                    let s = category.replace('_', " ");
                                                    let mut chars = s.chars();
                                                    match chars.next() {
                                                        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                                                        None => s,
                                                    }
                                                });
                                            let is_expanded = expanded_category().as_deref() == Some(category.as_str());
                                            let cat_toggle = category.clone();
                                            let cat_remove = category.clone();
                                            let cat_add_domain = category.clone();
                                            let cat_add_kw = category.clone();
                                            let domain_count = rule.domains.len();
                                            let kw_count = rule.subject_keywords.len();
                                            let cat_enum = Category::from_key(&category);
                                            let cat_pill_cls = cat_enum.pill_class();

                                            rsx! {
                                                div { key: "{category}",
                                                    // Accordion header row
                                                    button {
                                                        r#type: "button",
                                                        class: "w-full min-h-14 px-3.5 py-3 flex items-center gap-3 text-left hover:bg-surface-subtle/60 transition-colors",
                                                        aria_expanded: "{is_expanded}",
                                                        onclick: move |_| {
                                                            draft_domain.set(String::new());
                                                            draft_keyword.set(String::new());
                                                            if expanded_category().as_deref() == Some(cat_toggle.as_str()) {
                                                                expanded_category.set(None);
                                                            } else {
                                                                expanded_category.set(Some(cat_toggle.clone()));
                                                            }
                                                        },
                                                        div { class: "w-8 h-8 rounded-full flex items-center justify-center shrink-0 {cat_pill_cls}",
                                                            CategoryIcon { category: cat_enum, size: 15 }
                                                        }
                                                        div { class: "flex-1 min-w-0",
                                                            p { class: "text-sm font-semibold text-foreground truncate", "{clean_title}" }
                                                            p { class: "text-xs text-muted tabular-nums",
                                                                "{domain_count} domains · {kw_count} keywords"
                                                            }
                                                        }
                                                        if is_expanded {
                                                            Icon { icon: LdChevronUp, width: 18, height: 18, class: "text-muted shrink-0" }
                                                        } else {
                                                            Icon { icon: LdChevronDown, width: 18, height: 18, class: "text-muted shrink-0" }
                                                        }
                                                    }

                                                    // Expanded interactive chip editor
                                                    if is_expanded {
                                                        div { class: "px-3.5 pb-4 pt-2 bg-card space-y-4 border-t border-border",
                                                            // Domains token chips
                                                            div {
                                                                label { class: "block text-xs font-semibold text-foreground mb-2",
                                                                    "Sender domains"
                                                                }
                                                                div { class: "flex flex-wrap gap-1.5 mb-2",
                                                                    for (idx, dom) in rule.domains.iter().enumerate() {
                                                                        {
                                                                            let dom_val = dom.clone();
                                                                            let cat_del = category.clone();
                                                                            rsx! {
                                                                                span {
                                                                                    key: "dom-{idx}-{dom}",
                                                                                    class: "inline-flex items-center gap-1 rounded-full bg-surface-subtle border border-border px-2.5 py-1 text-xs font-medium text-foreground",
                                                                                    span { "{dom}" }
                                                                                    button {
                                                                                        r#type: "button",
                                                                                        class: "w-5 h-5 rounded-full flex items-center justify-center text-muted hover:text-danger transition-colors",
                                                                                        aria_label: "Remove domain {dom}",
                                                                                        onclick: move |_| {
                                                                                            let mut cfg = classifiers();
                                                                                            if let Some(entry) = cfg.categories.get_mut(&cat_del) {
                                                                                                entry.domains.retain(|d| d != &dom_val);
                                                                                            }
                                                                                            classifiers.set(cfg);
                                                                                        },
                                                                                        Icon { icon: LdX, width: 12, height: 12 }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                div { class: "flex gap-2",
                                                                    input {
                                                                        r#type: "text",
                                                                        class: "input text-xs",
                                                                        placeholder: "Add domain (e.g. delta.com)",
                                                                        value: "{draft_domain}",
                                                                        oninput: move |e| draft_domain.set(e.value()),
                                                                    }
                                                                    button {
                                                                        r#type: "button",
                                                                        class: "min-h-11 px-3.5 rounded-xl border border-border-strong bg-surface-subtle text-foreground text-xs font-semibold hover:border-primary shrink-0",
                                                                        onclick: move |_| {
                                                                            let val = draft_domain().trim().to_ascii_lowercase();
                                                                            if val.is_empty() { return; }
                                                                            let mut cfg = classifiers();
                                                                            let entry = cfg.categories.entry(cat_add_domain.clone()).or_insert(CategoryRule { domains: vec![], subject_keywords: vec![] });
                                                                            if !entry.domains.contains(&val) {
                                                                                entry.domains.push(val);
                                                                            }
                                                                            classifiers.set(cfg);
                                                                            draft_domain.set(String::new());
                                                                        },
                                                                        "Add"
                                                                    }
                                                                }
                                                            }

                                                            // Keywords token chips
                                                            div {
                                                                label { class: "block text-xs font-semibold text-foreground mb-2",
                                                                    "Subject keywords"
                                                                }
                                                                div { class: "flex flex-wrap gap-1.5 mb-2",
                                                                    for (idx, kw) in rule.subject_keywords.iter().enumerate() {
                                                                        {
                                                                            let kw_val = kw.clone();
                                                                            let cat_del = category.clone();
                                                                            rsx! {
                                                                                span {
                                                                                    key: "kw-{idx}-{kw}",
                                                                                    class: "inline-flex items-center gap-1 rounded-full bg-surface-subtle border border-border px-2.5 py-1 text-xs font-medium text-foreground",
                                                                                    span { "{kw}" }
                                                                                    button {
                                                                                        r#type: "button",
                                                                                        class: "w-5 h-5 rounded-full flex items-center justify-center text-muted hover:text-danger transition-colors",
                                                                                        aria_label: "Remove keyword {kw}",
                                                                                        onclick: move |_| {
                                                                                            let mut cfg = classifiers();
                                                                                            if let Some(entry) = cfg.categories.get_mut(&cat_del) {
                                                                                                entry.subject_keywords.retain(|k| k != &kw_val);
                                                                                            }
                                                                                            classifiers.set(cfg);
                                                                                        },
                                                                                        Icon { icon: LdX, width: 12, height: 12 }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                div { class: "flex gap-2",
                                                                    input {
                                                                        r#type: "text",
                                                                        class: "input text-xs",
                                                                        placeholder: "Add keyword (e.g. boarding pass)",
                                                                        value: "{draft_keyword}",
                                                                        oninput: move |e| draft_keyword.set(e.value()),
                                                                    }
                                                                    button {
                                                                        r#type: "button",
                                                                        class: "min-h-11 px-3.5 rounded-xl border border-border-strong bg-surface-subtle text-foreground text-xs font-semibold hover:border-primary shrink-0",
                                                                        onclick: move |_| {
                                                                            let val = draft_keyword().trim().to_string();
                                                                            if val.is_empty() { return; }
                                                                            let mut cfg = classifiers();
                                                                            let entry = cfg.categories.entry(cat_add_kw.clone()).or_insert(CategoryRule { domains: vec![], subject_keywords: vec![] });
                                                                            if !entry.subject_keywords.contains(&val) {
                                                                                entry.subject_keywords.push(val);
                                                                            }
                                                                            classifiers.set(cfg);
                                                                            draft_keyword.set(String::new());
                                                                        },
                                                                        "Add"
                                                                    }
                                                                }
                                                            }

                                                            // Protected Remove button
                                                            div { class: "pt-2 border-t border-border flex justify-end",
                                                                button {
                                                                    r#type: "button",
                                                                    class: "inline-flex items-center gap-1.5 min-h-10 px-3 rounded-full text-xs font-semibold text-danger hover:bg-danger-surface transition-colors",
                                                                    onclick: move |_| {
                                                                        pending_confirm.set(Some(PendingSettingsConfirm::RemoveCategory(cat_remove.clone())));
                                                                    },
                                                                    Icon { icon: LdTrash2, width: 14, height: 14 }
                                                                    "Remove category"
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
                        }

                        // Add new category row
                        div { class: "mt-4 pt-4 border-t border-border",
                            label { class: "block text-xs font-semibold text-foreground mb-1.5",
                                "Add custom category"
                            }
                            div { class: "flex gap-2",
                                input {
                                    r#type: "text",
                                    class: "input",
                                    placeholder: "e.g. train",
                                    value: "{new_category}",
                                    oninput: move |e: FormEvent| new_category.set(e.value()),
                                }
                                button {
                                    r#type: "button",
                                    class: "inline-flex items-center gap-1 min-h-11 px-4 rounded-xl border border-border-strong bg-surface-subtle text-foreground text-xs font-semibold hover:border-primary shrink-0",
                                    onclick: move |_| {
                                        let name = new_category().trim().to_lowercase().replace(' ', "_");
                                        if name.is_empty() {
                                            return;
                                        }
                                        let mut cfg = classifiers();
                                        cfg.categories.entry(name.clone()).or_insert(CategoryRule {
                                            domains: vec![],
                                            subject_keywords: vec![],
                                        });
                                        classifiers.set(cfg);
                                        expanded_category.set(Some(name));
                                        new_category.set(String::new());
                                    },
                                    Icon { icon: LdPlus, width: 14, height: 14 }
                                    "Add"
                                }
                            }
                        }

                        // Save & Reset actions
                        div { class: "mt-4 flex gap-2.5",
                            button {
                                r#type: "button",
                                class: "flex-1 min-h-12 rounded-full bg-cta hover:bg-cta-hover text-cta-foreground font-semibold text-sm shadow-xs transition-all active:scale-[0.98] disabled:opacity-55",
                                disabled: classifier_saving(),
                                onclick: on_save_classifiers,
                                if classifier_saving() { "Saving..." } else { "Save Classifiers" }
                            }
                            button {
                                r#type: "button",
                                class: "inline-flex items-center justify-center gap-1.5 min-h-12 px-4 rounded-full border border-border-strong bg-card text-foreground hover:bg-surface-subtle font-semibold text-sm transition-colors disabled:opacity-55",
                                disabled: classifier_saving(),
                                onclick: move |_| {
                                    pending_confirm.set(Some(PendingSettingsConfirm::ResetClassifiers));
                                },
                                Icon { icon: LdRefreshCw, width: 15, height: 15 }
                                "Reset"
                            }
                        }
                    }
                }
            }

            ConfirmDialog {
                open: pending_confirm().is_some(),
                title: confirm_title,
                message: confirm_msg,
                confirm_label: confirm_cta,
                busy: classifier_saving(),
                on_cancel: move |_| pending_confirm.set(None),
                on_confirm: on_confirm_dialog,
            }
        }
    }
}
