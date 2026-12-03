use std::process::Command;

use serde::Deserialize;

#[derive(Deserialize)]
struct Status {
    #[serde(rename = "Self")]
    me: Node,
}

#[derive(Deserialize)]
struct Node {
    #[serde(rename = "DNSName")]
    dns: String,
}

pub fn host() -> Option<String> {
    let output = Command::new("tailscale").args(["status", "--json"]).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let status: Status = serde_json::from_slice(&output.stdout).ok()?;
    let host = status.me.dns.trim_end_matches('.');
    (!host.is_empty()).then(|| host.to_owned())
}
