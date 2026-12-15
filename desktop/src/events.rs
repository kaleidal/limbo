use sabine::{AppEvent, SabineWindow};
use serde::Serialize;
use specta::Type;

use crate::api::approval::{ApprovalExpired, TorrentApprovalRequest};
use crate::api::pairing::DeviceSummary;
use crate::store::schema::{Download, LibraryItem, TorrentInfo};

#[derive(Debug, Clone, Serialize, Type)]
pub struct Removed {
    pub id: String,
}

pub const DOWNLOAD_UPDATED: AppEvent<Download> = AppEvent::new("download.updated");
pub const DOWNLOAD_REMOVED: AppEvent<Removed> = AppEvent::new("download.removed");
pub const TORRENT_UPDATED: AppEvent<TorrentInfo> = AppEvent::new("torrent.updated");
pub const TORRENT_REMOVED: AppEvent<Removed> = AppEvent::new("torrent.removed");
pub const LIBRARY_UPDATED: AppEvent<Vec<LibraryItem>> = AppEvent::new("library.updated");
pub const CLIPBOARD_LINKS: AppEvent<Vec<String>> = AppEvent::new("clipboard.links");
pub const APPROVAL_REQUESTED: AppEvent<TorrentApprovalRequest> =
    AppEvent::new("approval.requested");
pub const APPROVAL_EXPIRED: AppEvent<ApprovalExpired> = AppEvent::new("approval.expired");
pub const DEVICES_UPDATED: AppEvent<Vec<DeviceSummary>> = AppEvent::new("devices.updated");

pub fn declare(window: SabineWindow) -> SabineWindow {
    window
        .bridge_event(&DOWNLOAD_UPDATED)
        .bridge_event(&DOWNLOAD_REMOVED)
        .bridge_event(&TORRENT_UPDATED)
        .bridge_event(&TORRENT_REMOVED)
        .bridge_event(&LIBRARY_UPDATED)
        .bridge_event(&CLIPBOARD_LINKS)
        .bridge_event(&APPROVAL_REQUESTED)
        .bridge_event(&APPROVAL_EXPIRED)
        .bridge_event(&DEVICES_UPDATED)
}
