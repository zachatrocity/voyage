use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

static NEXT_NOTIFICATION_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, PartialEq)]
pub enum NotificationKind {
    Error,
    Success,
    Info,
}

#[derive(Clone, PartialEq)]
pub struct AppNotification {
    pub id: u64,
    pub message: String,
    pub kind: NotificationKind,
}

pub static NOTIFICATION: GlobalSignal<Option<AppNotification>> = Signal::global(|| None);

fn push_notification(msg: impl Into<String>, kind: NotificationKind) {
    let id = NEXT_NOTIFICATION_ID.fetch_add(1, Ordering::Relaxed);
    *NOTIFICATION.write() = Some(AppNotification {
        id,
        message: msg.into(),
        kind,
    });
}

pub fn notify_error(msg: impl Into<String>) {
    push_notification(msg, NotificationKind::Error);
}

pub fn notify_success(msg: impl Into<String>) {
    push_notification(msg, NotificationKind::Success);
}

pub fn notify_info(msg: impl Into<String>) {
    push_notification(msg, NotificationKind::Info);
}
