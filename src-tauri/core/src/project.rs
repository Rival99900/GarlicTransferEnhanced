//! Names, repositories and links of GarlicTransfer Enhanced.
use serde_json::{json, Value};

pub const PRODUCT: &str = "GarlicTransferEnhanced";
pub const DISPLAY: &str = "GarlicTransfer Enhanced";
pub const REPOSITORY: &str = "Rival99900/GarlicTransferEnhanced";
pub const UPSTREAM_REPOSITORY: &str = "earthonion/GarlicTransfer";
pub const UPSTREAM_VERSION: &str = "0.4.31";
/// Data folders of the official app, for the import of the first launch.
pub const UPSTREAM_DATA: [&str; 2] = ["garlic-transfer", "GarlicTransfer"];

const LINKS: [(&str, &str, &str, &str); 3] = [
    ("rival960", "Rival960 on Ko-fi", DISPLAY, "https://ko-fi.com/rival960"),
    ("earthonion", "earthonion on Ko-fi", "GarlicTransfer and GarlicSaves hosting", "https://ko-fi.com/earthonion"),
    ("repository", "Source code and releases", REPOSITORY, "https://github.com/Rival99900/GarlicTransferEnhanced"),
];

/// The pages of the people behind the save editors (save_editor_support.ts).
const EDITORS: [(&str, &str); 4] = [
    ("noxde", "https://ko-fi.com/R5R8106WUY"),
    ("bucanero-patreon", "https://patreon.com/dparrino"),
    ("bucanero-paypal", "https://www.paypal.me/bucanerodev"),
    // The page of Save Garage itself: its license allows no other one next to its name.
    ("nothgm", "https://savegarage.dev/support"),
];

pub fn support_link(id: &str) -> Option<&'static str> {
    if id == "issues" {
        return Some("https://github.com/Rival99900/GarlicTransferEnhanced/issues/new");
    }
    LINKS.iter().find(|link| link.0 == id).map(|link| link.3).or_else(|| EDITORS.iter().find(|link| link.0 == id).map(|link| link.1))
}

pub fn support_links() -> Value {
    LINKS.iter().map(|(id, label, detail, _)| json!({ "id": id, "label": label, "detail": detail })).collect()
}

pub fn about(version: &str) -> Value {
    json!({ "displayName": DISPLAY, "version": version, "upstreamRepository": UPSTREAM_REPOSITORY,
        "upstreamVersion": UPSTREAM_VERSION, "updateRepository": REPOSITORY })
}
