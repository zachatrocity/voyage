use dioxus::document;

use crate::api::ApiError;

/// Splits a raw `From` header (e.g. `"Delta Air Lines <noreply@delta.com>"`) into
/// a clean display name and optional email address.
pub fn parse_sender(sender: &str, sender_email: &str) -> (String, Option<String>) {
    let raw = sender.trim();
    if let (Some(lt), Some(gt)) = (raw.find('<'), raw.rfind('>')) {
        if lt < gt {
            let name = raw[..lt].trim().trim_matches('"').trim();
            let email = raw[lt + 1..gt].trim();
            let display = if name.is_empty() {
                email.to_string()
            } else {
                name.to_string()
            };
            let addr = if !email.is_empty() {
                Some(email.to_string())
            } else if !sender_email.trim().is_empty() {
                Some(sender_email.trim().to_string())
            } else {
                None
            };
            return (display, addr);
        }
    }

    let addr = if !sender_email.trim().is_empty() {
        Some(sender_email.trim().to_string())
    } else if raw.contains('@') {
        Some(raw.to_string())
    } else {
        None
    };

    let display = if raw.is_empty() {
        "Unknown Sender".to_string()
    } else {
        raw.trim_matches('"').to_string()
    };

    (display, addr)
}

/// Formats an ISO-8601 or free-form date into a compact `"Mar 15"` form for lists and timelines.
pub fn format_short_date(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let date_part = trimmed.split('T').next().unwrap_or(trimmed).trim();
    let mut parts = date_part.split('-');
    if let (Some(_year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) {
        if let Some(m) = month_short(month) {
            let d = day.trim_start_matches('0');
            let d = if d.is_empty() { "0" } else { d };
            return format!("{m} {d}");
        }
    }

    // Handle pre-formatted dates like "Mar 15, 2026" -> "Mar 15"
    if let Some((before_comma, _)) = trimmed.split_once(',') {
        let candidate = before_comma.trim();
        if candidate.len() <= 12 {
            return candidate.to_string();
        }
    }

    trimmed.to_string()
}

/// Formats an ISO-8601 timestamp into two lines: `("March 15, 2026", Some("9:42 AM"))`.
pub fn format_email_date_lines(raw: &str) -> (String, Option<String>) {
    let trimmed = raw.trim();
    let (date_part, time_part) = match trimmed.split_once('T') {
        Some((d, t)) => (d, Some(t)),
        None => return (trimmed.to_string(), None),
    };

    let mut date_parts = date_part.split('-');
    let (year, month, day) = match (date_parts.next(), date_parts.next(), date_parts.next()) {
        (Some(y), Some(m), Some(d)) => (y, m, d.trim_start_matches('0')),
        _ => return (trimmed.to_string(), None),
    };

    let Some(month_name) = month_long(month) else {
        return (trimmed.to_string(), None);
    };

    let formatted_date = format!(
        "{month_name} {}, {year}",
        if day.is_empty() { "0" } else { day }
    );

    let Some(tp) = time_part else {
        return (formatted_date, None);
    };

    let time_token = tp.split(['Z', '+', '-']).next().unwrap_or("").trim();
    let mut hm = time_token.split(':');
    let (hour_str, minute_str) = match (hm.next(), hm.next()) {
        (Some(h), Some(m)) => (h, m),
        _ => return (formatted_date, None),
    };

    let Ok(hour24) = hour_str.parse::<u32>() else {
        return (formatted_date, None);
    };
    let Ok(minute) = minute_str.parse::<u32>() else {
        return (formatted_date, None);
    };
    if hour24 >= 24 || minute >= 60 {
        return (formatted_date, None);
    }

    let (hour12, meridiem) = match hour24 {
        0 => (12, "AM"),
        1..=11 => (hour24, "AM"),
        12 => (12, "PM"),
        _ => (hour24 - 12, "PM"),
    };

    (
        formatted_date,
        Some(format!("{hour12}:{minute:02} {meridiem}")),
    )
}

fn month_short(month: &str) -> Option<&'static str> {
    match month {
        "01" => Some("Jan"),
        "02" => Some("Feb"),
        "03" => Some("Mar"),
        "04" => Some("Apr"),
        "05" => Some("May"),
        "06" => Some("Jun"),
        "07" => Some("Jul"),
        "08" => Some("Aug"),
        "09" => Some("Sep"),
        "10" => Some("Oct"),
        "11" => Some("Nov"),
        "12" => Some("Dec"),
        _ => None,
    }
}

fn month_short_num(month: u32) -> Option<&'static str> {
    match month {
        1 => Some("Jan"),
        2 => Some("Feb"),
        3 => Some("Mar"),
        4 => Some("Apr"),
        5 => Some("May"),
        6 => Some("Jun"),
        7 => Some("Jul"),
        8 => Some("Aug"),
        9 => Some("Sep"),
        10 => Some("Oct"),
        11 => Some("Nov"),
        12 => Some("Dec"),
        _ => None,
    }
}

fn month_long(month: &str) -> Option<&'static str> {
    match month {
        "01" => Some("January"),
        "02" => Some("February"),
        "03" => Some("March"),
        "04" => Some("April"),
        "05" => Some("May"),
        "06" => Some("June"),
        "07" => Some("July"),
        "08" => Some("August"),
        "09" => Some("September"),
        "10" => Some("October"),
        "11" => Some("November"),
        "12" => Some("December"),
        _ => None,
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Parses an ISO date (`YYYY-MM-DD` or `YYYY-MM-DDTHH:MM...`) into `(year, month, day)`.
pub fn parse_ymd(raw: &str) -> Option<(i32, u32, u32)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let date_part = trimmed.split('T').next().unwrap_or(trimmed).trim();
    let mut parts = date_part.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    if !(1900..=2100).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    let max_day = days_in_month(year, month);
    if day == 0 || day > max_day {
        return None;
    }
    Some((year, month, day))
}

/// Computes the 3-letter weekday abbreviation (`"Sun"`..`"Sat"`) using Sakamoto's algorithm.
pub fn weekday_short(year: i32, month: u32, day: u32) -> &'static str {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let idx = (month.saturating_sub(1) as usize).min(11);
    let dow = (y + y / 4 - y / 100 + y / 400 + OFFSETS[idx] + day as i32).rem_euclid(7);
    match dow {
        0 => "Sun",
        1 => "Mon",
        2 => "Tue",
        3 => "Wed",
        4 => "Thu",
        5 => "Fri",
        _ => "Sat",
    }
}

/// Formats `YYYY-MM-DD` into a compact weekday date like `"Wed, Mar 17"`.
pub fn format_weekday_date(raw: &str) -> String {
    if let Some((y, m, d)) = parse_ymd(raw) {
        if let Some(mon) = month_short_num(m) {
            let dow = weekday_short(y, m, d);
            return format!("{dow}, {mon} {d}");
        }
    }
    format_short_date(raw)
}

/// Formats an ISO start and optional end date into `"Wed, Mar 17 – Tue, Mar 23"` or `"Wed, Mar 17"`.
pub fn format_weekday_date_range(start: &str, end: Option<&str>) -> String {
    let start_fmt = format_weekday_date(start);
    if let Some(end_raw) = end.map(str::trim).filter(|s| !s.is_empty()) {
        if end_raw != start.trim() {
            let end_fmt = format_weekday_date(end_raw);
            if !end_fmt.is_empty() && end_fmt != start_fmt {
                return format!("{start_fmt} – {end_fmt}");
            }
        }
    }
    start_fmt
}

/// Formats optional ISO start/end dates for hero headers and trip cards:
/// `"Mar 17 – Mar 23, 2027"`, `"Dec 29, 2026 – Jan 3, 2027"`, or `"Mar 17, 2027"`.
pub fn format_summary_date_range(start: Option<&str>, end: Option<&str>) -> Option<String> {
    let s = start.and_then(parse_ymd);
    let e = end.and_then(parse_ymd);
    match (s, e) {
        (Some((sy, sm, sd)), Some((ey, em, ed))) => {
            let sm_str = month_short_num(sm)?;
            let em_str = month_short_num(em)?;
            if (sy, sm, sd) == (ey, em, ed) {
                Some(format!("{sm_str} {sd}, {sy}"))
            } else if sy == ey {
                Some(format!("{sm_str} {sd} – {em_str} {ed}, {sy}"))
            } else {
                Some(format!("{sm_str} {sd}, {sy} – {em_str} {ed}, {ey}"))
            }
        }
        (Some((sy, sm, sd)), None) => {
            let sm_str = month_short_num(sm)?;
            Some(format!("{sm_str} {sd}, {sy}"))
        }
        (None, Some((ey, em, ed))) => {
            let em_str = month_short_num(em)?;
            Some(format!("Until {em_str} {ed}, {ey}"))
        }
        (None, None) => None,
    }
}

/// Formats optional ISO start/end dates into a compact span without redundant year:
/// `"Mar 20 – Mar 23"` or `"Mar 20"`.
pub fn format_compact_date_range(start: Option<&str>, end: Option<&str>) -> Option<String> {
    let s = start.and_then(parse_ymd);
    let e = end.and_then(parse_ymd);
    match (s, e) {
        (Some((sy, sm, sd)), Some((ey, em, ed))) => {
            let sm_str = month_short_num(sm)?;
            let em_str = month_short_num(em)?;
            if (sy, sm, sd) == (ey, em, ed) {
                Some(format!("{sm_str} {sd}"))
            } else {
                Some(format!("{sm_str} {sd} – {em_str} {ed}"))
            }
        }
        (Some((_, sm, sd)), None) => {
            let sm_str = month_short_num(sm)?;
            Some(format!("{sm_str} {sd}"))
        }
        (None, Some((_, em, ed))) => {
            let em_str = month_short_num(em)?;
            Some(format!("Until {em_str} {ed}"))
        }
        (None, None) => None,
    }
}

/// Compacts full traveler names to first names (e.g. `"Meredith Drew Russell"` -> `"Meredith"`),
/// automatically disambiguating collisions with last or middle initials.
pub fn compact_traveler_names(names: &[String]) -> Vec<String> {
    use std::collections::HashMap;

    let tokenized: Vec<Vec<&str>> = names
        .iter()
        .map(|n| n.split_whitespace().collect::<Vec<_>>())
        .collect();

    let mut first_counts: HashMap<String, usize> = HashMap::new();
    for tokens in &tokenized {
        if let Some(first) = tokens.first() {
            *first_counts.entry(first.to_ascii_lowercase()).or_insert(0) += 1;
        }
    }

    // For colliding first-name groups, check if `First L.` (last initial) is unique.
    let mut last_initial_counts: HashMap<(String, String), usize> = HashMap::new();
    let mut mid_initial_counts: HashMap<(String, String), usize> = HashMap::new();
    for tokens in &tokenized {
        if let Some(first) = tokens.first() {
            let fkey = first.to_ascii_lowercase();
            if first_counts.get(&fkey).copied().unwrap_or(0) > 1 {
                if tokens.len() >= 2 {
                    if let Some(li) = tokens.last().and_then(|t| t.chars().next()) {
                        *last_initial_counts
                            .entry((fkey.clone(), li.to_ascii_uppercase().to_string()))
                            .or_insert(0) += 1;
                    }
                }
                if tokens.len() >= 3 {
                    if let Some(mi) = tokens[1].chars().next() {
                        *mid_initial_counts
                            .entry((fkey, mi.to_ascii_uppercase().to_string()))
                            .or_insert(0) += 1;
                    }
                }
            }
        }
    }

    names
        .iter()
        .zip(tokenized.iter())
        .map(|(raw, tokens)| {
            let Some(first) = tokens.first() else {
                return raw.trim().to_string();
            };
            let fkey = first.to_ascii_lowercase();
            if first_counts.get(&fkey).copied().unwrap_or(0) <= 1 || tokens.len() == 1 {
                return (*first).to_string();
            }

            if let Some(last_initial) = tokens.last().and_then(|t| t.chars().next()) {
                let li = last_initial.to_ascii_uppercase().to_string();
                if last_initial_counts
                    .get(&(fkey.clone(), li.clone()))
                    .copied()
                    .unwrap_or(0)
                    == 1
                {
                    return format!("{first} {li}.");
                }
            }

            if tokens.len() >= 3 {
                if let Some(mid_initial) = tokens[1].chars().next() {
                    let mi = mid_initial.to_ascii_uppercase().to_string();
                    if mid_initial_counts
                        .get(&(fkey, mi.clone()))
                        .copied()
                        .unwrap_or(0)
                        == 1
                    {
                        return format!("{first} {mi}.");
                    }
                }
            }

            raw.trim().to_string()
        })
        .collect()
}

/// Extracts a travel confirmation / PNR / booking code from subject + body text.
/// Designed to surface airline PNRs (`XKRT72`, `(COU6MM)`) and hotel/cruise IDs
/// (`WDW-88432`, `CCL-99201`, `(#20096046)`) for one-tap copying at airport gates and counters.
pub fn extract_confirmation_code(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let anchors = [
        "confirmation number is",
        "confirmation number:",
        "confirmation code:",
        "confirmation #",
        "record locator:",
        "record locator",
        "booking reference:",
        "booking ref:",
        "booking id:",
        "booking #",
        "reservation number:",
        "reservation #",
        "reference:",
        "reference #",
        "ref:",
        "ref #",
        "pnr:",
        "conf:",
        "conf #",
        "confirmation:",
        "reservation:",
    ];

    for anchor in anchors {
        if let Some(pos) = lower.find(anchor) {
            let after = &text[pos + anchor.len()..];
            for token in after.split_whitespace().take(4) {
                let cleaned = token.trim_matches(|c: char| {
                    matches!(
                        c,
                        ':' | '#' | '.' | ',' | ';' | '(' | ')' | '[' | ']' | '"' | '\''
                    )
                });
                if is_plausible_code(cleaned) {
                    return Some(cleaned.to_ascii_uppercase());
                }
            }
        }
    }

    // Fallback: parenthetical confirmation codes such as "(COU6MM)" or "(#20096046)"
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find(')') else {
            break;
        };
        let inside = after_open[..close].trim();
        let has_hash = inside.starts_with('#');
        let cleaned = inside.trim_start_matches('#').trim();
        let all_upper_or_digit = cleaned
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
        if !cleaned.contains(char::is_whitespace)
            && (has_hash || all_upper_or_digit)
            && is_plausible_code(cleaned)
        {
            return Some(cleaned.to_ascii_uppercase());
        }
        rest = &after_open[close + 1..];
    }

    None
}

fn is_plausible_code(token: &str) -> bool {
    let len = token.len();
    if !(5..=14).contains(&len) {
        return false;
    }
    if !token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return false;
    }
    // Must contain at least one digit so ordinary English words like "confirmed" are rejected.
    let has_digit = token.chars().any(|c| c.is_ascii_digit());
    let has_alpha = token.chars().any(|c| c.is_ascii_alphabetic());
    if !has_digit {
        return false;
    }
    // Purely numeric codes must be at least 6 digits (e.g., 884321), alphanumeric >= 5.
    if !has_alpha && len < 6 {
        return false;
    }
    // Reject obvious years or dates like 2026-06-14
    if token.starts_with("202") && token.contains('-') && len == 10 {
        return false;
    }
    // Reject airline flight numbers like DL-442, AA-120, UA-1234 (2 letters + '-' + 1..4 digits)
    if let Some((prefix, suffix)) = token.split_once('-') {
        if prefix.len() == 2
            && prefix.chars().all(|c| c.is_ascii_alphabetic())
            && (1..=4).contains(&suffix.len())
            && suffix.chars().all(|c| c.is_ascii_digit())
        {
            return false;
        }
    }
    true
}

/// Strip leading/trailing emojis from server-provided classifier titles so the UI
/// stays on one crisp Lucide icon system.
pub fn strip_emoji_tokens(raw: &str) -> String {
    raw.chars()
        .filter(|&c| {
            let cp = c as u32;
            let is_emoji = (0x1F300..=0x1FAFF).contains(&cp)
                || (0x2600..=0x27BF).contains(&cp)
                || cp == 0xFE0F
                || cp == 0x200D;
            !is_emoji
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Human-friendly error message for Operate-mode banners.
pub fn friendly_api_error(err: &ApiError) -> String {
    match err {
        ApiError::Network(_) => {
            "Could not reach your Voyage server. Check your connection and server URL.".to_string()
        }
        ApiError::Decode(_) => {
            "Received an unexpected response from the Voyage server.".to_string()
        }
        ApiError::Server {
            status: 401 | 403, ..
        } => "Authentication failed. Verify your API key in Settings.".to_string(),
        ApiError::Server {
            status: 400,
            message,
        } if message.contains("not configured") => message.clone(),
        ApiError::Server { status, message } => {
            let trimmed = message.trim();
            if trimmed.is_empty() {
                format!("Server returned an error (HTTP {status}).")
            } else {
                format!("Server error ({status}): {trimmed}")
            }
        }
    }
}

/// Copies text to the clipboard via Web Clipboard API with textarea fallback.
pub async fn copy_to_clipboard(text: &str) -> bool {
    let text_js = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string());
    let mut eval = document::eval(&format!(
        r#"
        (async () => {{
            const value = {text_js};
            try {{
                if (navigator.clipboard && navigator.clipboard.writeText) {{
                    await navigator.clipboard.writeText(value);
                    dioxus.send("ok");
                    return;
                }}
            }} catch (_) {{}}
            try {{
                const ta = document.createElement("textarea");
                ta.value = value;
                ta.style.position = "fixed";
                ta.style.opacity = "0";
                document.body.appendChild(ta);
                ta.focus();
                ta.select();
                const ok = document.execCommand("copy");
                document.body.removeChild(ta);
                dioxus.send(ok ? "ok" : "err");
            }} catch (_) {{
                dioxus.send("err");
            }}
        }})();
        "#
    ));
    eval.recv::<String>().await.unwrap_or_default() == "ok"
}

/// Uses Web Share API when available, falling back to copying the share text/URL.
/// Returns `"shared"`, `"copied"`, or `"failed"`.
pub async fn share_or_copy(title: &str, text: &str, url: Option<&str>) -> String {
    let title_js = serde_json::to_string(title).unwrap_or_else(|_| "\"\"".to_string());
    let text_js = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string());
    let url_js = serde_json::to_string(url.unwrap_or("")).unwrap_or_else(|_| "\"\"".to_string());
    let mut eval = document::eval(&format!(
        r#"
        (async () => {{
            const title = {title_js};
            const text = {text_js};
            const url = {url_js};
            const fallback = url ? `${{title}}\n${{url}}` : `${{title}}\n${{text}}`;
            try {{
                if (navigator.share) {{
                    const payload = url ? {{ title, text, url }} : {{ title, text }};
                    await navigator.share(payload);
                    dioxus.send("shared");
                    return;
                }}
            }} catch (e) {{
                if (e && e.name === "AbortError") {{
                    dioxus.send("cancelled");
                    return;
                }}
            }}
            try {{
                if (navigator.clipboard && navigator.clipboard.writeText) {{
                    await navigator.clipboard.writeText(fallback);
                    dioxus.send("copied");
                    return;
                }}
            }} catch (_) {{}}
            try {{
                const ta = document.createElement("textarea");
                ta.value = fallback;
                ta.style.position = "fixed";
                ta.style.opacity = "0";
                document.body.appendChild(ta);
                ta.focus();
                ta.select();
                const ok = document.execCommand("copy");
                document.body.removeChild(ta);
                dioxus.send(ok ? "copied" : "failed");
                return;
            }} catch (_) {{}}
            dioxus.send("failed");
        }})();
        "#
    ));
    eval.recv::<String>()
        .await
        .unwrap_or_else(|_| "failed".to_string())
}

/// Cross-platform async sleep in milliseconds safe on both Web (WASM32)
/// and Native WebView (Android/Desktop) without invoking wasm-bindgen on native targets.
pub async fn sleep_ms(ms: u32) {
    #[cfg(target_arch = "wasm32")]
    {
        gloo_timers::future::TimeoutFuture::new(ms).await;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut eval = document::eval(&format!("setTimeout(() => dioxus.send(true), {ms});"));
        let _ = eval.recv::<bool>().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rfc_sender_header() {
        let (name, email) = parse_sender("Delta Air Lines <noreply@delta.com>", "");
        assert_eq!(name, "Delta Air Lines");
        assert_eq!(email.as_deref(), Some("noreply@delta.com"));
    }

    #[test]
    fn extracts_confirmation_codes_accurately() {
        assert_eq!(
            extract_confirmation_code("Your confirmation number is XKrT72. Flight DL-442"),
            Some("XKRT72".to_string())
        );
        assert_eq!(
            extract_confirmation_code("Confirmation: WDW-88432 for Polynesian"),
            Some("WDW-88432".to_string())
        );
        assert_eq!(
            extract_confirmation_code("Booking ID: CCL-99201."),
            Some("CCL-99201".to_string())
        );
        assert_eq!(
            extract_confirmation_code("Flight Confirmation: DL-442 Boise to Orlando (Ref: XKrT72)"),
            Some("XKRT72".to_string())
        );
        assert_eq!(
            extract_confirmation_code("You're going to San Diego! (COU6MM)"),
            Some("COU6MM".to_string())
        );
        assert_eq!(
            extract_confirmation_code("Disneyland Hotel Reservation (#20096046)"),
            Some("20096046".to_string())
        );
        assert_eq!(
            extract_confirmation_code("Your flight is confirmed for tomorrow (details inside)."),
            None
        );
    }

    #[test]
    fn formats_dates_cleanly() {
        assert_eq!(format_short_date("2026-06-14T08:00:00Z"), "Jun 14");
        assert_eq!(format_short_date("Mar 15, 2026"), "Mar 15");
        let (d, t) = format_email_date_lines("2026-03-15T09:42:00Z");
        assert_eq!(d, "March 15, 2026");
        assert_eq!(t.as_deref(), Some("9:42 AM"));
    }

    #[test]
    fn formats_weekday_and_summary_date_ranges() {
        assert_eq!(format_weekday_date("2027-03-17"), "Wed, Mar 17");
        assert_eq!(format_weekday_date("2027-03-23"), "Tue, Mar 23");
        assert_eq!(format_weekday_date("2026-06-14"), "Sun, Jun 14");
        assert_eq!(
            format_weekday_date_range("2027-03-17", Some("2027-03-23")),
            "Wed, Mar 17 – Tue, Mar 23"
        );
        assert_eq!(
            format_weekday_date_range("2027-03-17", Some("2027-03-17")),
            "Wed, Mar 17"
        );
        assert_eq!(
            format_summary_date_range(Some("2027-03-17"), Some("2027-03-23")).as_deref(),
            Some("Mar 17 – Mar 23, 2027")
        );
        assert_eq!(
            format_summary_date_range(Some("2026-12-29"), Some("2027-01-03")).as_deref(),
            Some("Dec 29, 2026 – Jan 3, 2027")
        );
        assert_eq!(
            format_compact_date_range(Some("2027-03-20"), Some("2027-03-23")).as_deref(),
            Some("Mar 20 – Mar 23")
        );
    }

    #[test]
    fn compacts_and_disambiguates_traveler_names() {
        let unique = vec![
            "Meredith Drew Russell".to_string(),
            "Zachary Ryan Russell".to_string(),
        ];
        assert_eq!(compact_traveler_names(&unique), vec!["Meredith", "Zachary"]);

        let different_last = vec![
            "Alex Morgan Smith".to_string(),
            "Alex Jordan Taylor".to_string(),
            "Maya Lin".to_string(),
        ];
        assert_eq!(
            compact_traveler_names(&different_last),
            vec!["Alex S.", "Alex T.", "Maya"]
        );

        let same_family = vec![
            "Alex James Russell".to_string(),
            "Alex Marie Russell".to_string(),
        ];
        assert_eq!(
            compact_traveler_names(&same_family),
            vec!["Alex J.", "Alex M."]
        );
    }

    #[test]
    fn strips_emojis_from_titles() {
        assert_eq!(strip_emoji_tokens("Flights ✈️"), "Flights");
        assert_eq!(strip_emoji_tokens("Car Rental 🚗"), "Car Rental");
    }
}
