use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub server_url: String,
    pub api_key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePreference {
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemePreference::System => "system",
            ThemePreference::Light => "light",
            ThemePreference::Dark => "dark",
        }
    }

    pub fn from_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "light" => ThemePreference::Light,
            "dark" => ThemePreference::Dark,
            _ => ThemePreference::System,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ThemePreference::System => "System",
            ThemePreference::Light => "Light",
            ThemePreference::Dark => "Dark",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum ConnectionStatus {
    #[default]
    Unknown,
    Connected,
    Offline(String),
    Unconfigured,
}

pub static APP_CONFIG: GlobalSignal<AppConfig> = Signal::global(AppConfig::default);
pub static CONFIG_LOADED: GlobalSignal<bool> = Signal::global(|| false);
pub static THEME_PREF: GlobalSignal<ThemePreference> = Signal::global(ThemePreference::default);
pub static CONNECTION_STATUS: GlobalSignal<ConnectionStatus> =
    Signal::global(ConnectionStatus::default);

#[cfg(all(target_os = "android", feature = "mobile"))]
fn sync_android_system_bars(is_dark: bool) {
    use dioxus::mobile::wry::prelude::dispatch;

    dispatch(move |env, activity, _webview| {
        const FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS: i32 = 0x8000_0000u32 as i32;
        const FLAG_TRANSLUCENT_BARS: i32 = 0x0400_0000 | 0x0800_0000;
        const APPEARANCE_LIGHT_STATUS_BARS: i32 = 0x0000_0008;
        const APPEARANCE_LIGHT_NAVIGATION_BARS: i32 = 0x0000_0010;
        const SYSTEM_UI_FLAG_LIGHT_STATUS_BAR: i32 = 0x0000_2000;
        const SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR: i32 = 0x0000_0010;

        let bar_color: i32 = if is_dark {
            0xFF16_2333u32 as i32
        } else {
            0xFFFF_FFFFu32 as i32
        };

        if let Ok(window_val) =
            env.call_method(activity, "getWindow", "()Landroid/view/Window;", &[])
        {
            if let Ok(window) = window_val.l() {
                if !window.as_raw().is_null() {
                    let _ = env.call_method(
                        &window,
                        "addFlags",
                        "(I)V",
                        &[FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS.into()],
                    );
                    let _ = env.call_method(
                        &window,
                        "clearFlags",
                        "(I)V",
                        &[FLAG_TRANSLUCENT_BARS.into()],
                    );
                    let _ = env.call_method(
                        &window,
                        "setStatusBarColor",
                        "(I)V",
                        &[bar_color.into()],
                    );
                    let _ = env.call_method(
                        &window,
                        "setNavigationBarColor",
                        "(I)V",
                        &[bar_color.into()],
                    );

                    let sdk_int = env
                        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
                        .ok()
                        .and_then(|v| v.i().ok())
                        .unwrap_or(0);

                    if sdk_int >= 30 {
                        if let Ok(ctrl_val) = env.call_method(
                            &window,
                            "getInsetsController",
                            "()Landroid/view/WindowInsetsController;",
                            &[],
                        ) {
                            if let Ok(controller) = ctrl_val.l() {
                                if !controller.as_raw().is_null() {
                                    let mask = APPEARANCE_LIGHT_STATUS_BARS
                                        | APPEARANCE_LIGHT_NAVIGATION_BARS;
                                    let appearance = if is_dark { 0 } else { mask };
                                    let _ = env.call_method(
                                        &controller,
                                        "setSystemBarsAppearance",
                                        "(II)V",
                                        &[appearance.into(), mask.into()],
                                    );
                                }
                            }
                        }
                    } else if let Ok(decor_val) =
                        env.call_method(&window, "getDecorView", "()Landroid/view/View;", &[])
                    {
                        if let Ok(decor) = decor_val.l() {
                            if !decor.as_raw().is_null() {
                                if let Ok(vis_val) =
                                    env.call_method(&decor, "getSystemUiVisibility", "()I", &[])
                                {
                                    if let Ok(mut vis) = vis_val.i() {
                                        let light_flags = if sdk_int >= 26 {
                                            SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
                                                | SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
                                        } else {
                                            SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
                                        };
                                        if is_dark {
                                            vis &= !light_flags;
                                        } else {
                                            vis |= light_flags;
                                        }
                                        let _ = env.call_method(
                                            &decor,
                                            "setSystemUiVisibility",
                                            "(I)V",
                                            &[vis.into()],
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
    });
}

#[cfg(not(all(target_os = "android", feature = "mobile")))]
fn sync_android_system_bars(_is_dark: bool) {}

pub fn apply_theme_to_dom(pref: ThemePreference) {
    match pref {
        ThemePreference::Dark => sync_android_system_bars(true),
        ThemePreference::Light => sync_android_system_bars(false),
        ThemePreference::System => {}
    }

    let mode = pref.as_str();
    let js = format!(
        r##"
        (() => {{
            const pref = "{mode}";
            const root = document.documentElement;
            const mq = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)");

            const apply = (mode) => {{
                root.classList.remove("dark", "light");
                let isDark = false;
                if (mode === "dark") {{
                    root.classList.add("dark");
                    isDark = true;
                }} else if (mode === "light") {{
                    root.classList.add("light");
                    isDark = false;
                }} else {{
                    isDark = !!(mq && mq.matches);
                    if (isDark) {{
                        root.classList.add("dark");
                    }}
                }}
                root.setAttribute("data-theme", isDark ? "dark" : "light");

                let meta = document.querySelector('meta[name="theme-color"]');
                if (!meta) {{
                    meta = document.createElement("meta");
                    meta.name = "theme-color";
                    document.head.appendChild(meta);
                }}
                meta.content = isDark ? "#162333" : "#FFFFFF";
                return isDark;
            }};

            window.__voyageThemePref = pref;
            const resolvedDark = apply(pref);
            dioxus.send(resolvedDark);

            if (mq && !window.__voyageThemeBound) {{
                window.__voyageThemeBound = true;
                const onChange = () => {{
                    if (window.__voyageThemePref === "system") {{
                        apply("system");
                    }}
                }};
                if (mq.addEventListener) {{
                    mq.addEventListener("change", onChange);
                }} else if (mq.addListener) {{
                    mq.addListener(onChange);
                }}
            }}
        }})();
        "##
    );
    let mut eval = document::eval(&js);
    spawn(async move {
        if let Ok(is_dark) = eval.recv::<bool>().await {
            sync_android_system_bars(is_dark);
        }
    });
}

pub async fn load_theme() {
    let mut eval = document::eval(
        r#"
        const raw = localStorage.getItem("voyage_theme") || "system";
        dioxus.send(raw);
        "#,
    );
    let pref = match eval.recv::<String>().await {
        Ok(val) => ThemePreference::from_key(&val),
        Err(_) => ThemePreference::System,
    };
    *THEME_PREF.write() = pref;
    apply_theme_to_dom(pref);
}

pub fn set_theme(pref: ThemePreference) {
    *THEME_PREF.write() = pref;
    let mode = pref.as_str();
    let js = format!(r#"try {{ localStorage.setItem("voyage_theme", "{mode}"); }} catch (_) {{}}"#);
    document::eval(&js);
    apply_theme_to_dom(pref);
}

pub async fn load_config() {
    let mut eval = document::eval(
        r#"
        let raw = localStorage.getItem("voyage_config");
        dioxus.send(raw || "");
        "#,
    );
    if let Ok(val) = eval.recv::<String>().await {
        if !val.is_empty() {
            if let Ok(config) = serde_json::from_str::<AppConfig>(&val) {
                let has_url = !config.server_url.trim().is_empty();
                *APP_CONFIG.write() = config;
                if !has_url {
                    *CONNECTION_STATUS.write() = ConnectionStatus::Unconfigured;
                }
            }
        } else {
            *CONNECTION_STATUS.write() = ConnectionStatus::Unconfigured;
        }
    }
    *CONFIG_LOADED.write() = true;
}

pub async fn save_config(url: &str, key: &str) {
    let config = AppConfig {
        server_url: url.trim().trim_end_matches('/').to_string(),
        api_key: key.trim().to_string(),
    };
    if let Ok(json) = serde_json::to_string(&config) {
        let js = format!(
            r#"localStorage.setItem("voyage_config", {});"#,
            serde_json::to_string(&json).unwrap_or_default()
        );
        document::eval(&js);
    }
    *APP_CONFIG.write() = config;
    *CONNECTION_STATUS.write() = ConnectionStatus::Connected;
}

pub async fn validate_server(url: &str, key: &str) -> Result<(), String> {
    let url_json = serde_json::to_string(url.trim().trim_end_matches('/'))
        .unwrap_or_else(|_| "\"\"".to_string());
    let key_json = serde_json::to_string(key.trim()).unwrap_or_else(|_| "\"\"".to_string());
    let js = format!(
        r#"
        (async () => {{
            try {{
                const base = {url_json};
                const key = {key_json};
                const headers = key ? {{ "X-API-Key": key }} : {{}};
                const resp = await fetch(base + "/api/v1/trips", {{ headers }});
                if (resp.ok) {{
                    dioxus.send("ok");
                }} else {{
                    dioxus.send("error:HTTP " + resp.status);
                }}
            }} catch (e) {{
                dioxus.send("error:" + (e?.message || "Network error"));
            }}
        }})();
        "#
    );
    let mut eval = document::eval(&js);
    match eval.recv::<String>().await {
        Ok(result) if result == "ok" => {
            *CONNECTION_STATUS.write() = ConnectionStatus::Connected;
            Ok(())
        }
        Ok(result) => {
            let msg = result.strip_prefix("error:").unwrap_or(&result).to_string();
            *CONNECTION_STATUS.write() = ConnectionStatus::Offline(msg.clone());
            Err(msg)
        }
        Err(_) => {
            let msg = "Could not reach server".to_string();
            *CONNECTION_STATUS.write() = ConnectionStatus::Offline(msg.clone());
            Err(msg)
        }
    }
}
