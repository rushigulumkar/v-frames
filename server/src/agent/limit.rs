//! What is left on the person's plan, and when it starts again.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::process::Program;

/// Ask Claude Code for the numbers its own `/usage` shows. No message goes to the AI, so asking
/// uses nothing up. Nothing comes back when the person pays by key, which has no such limit.
pub async fn claude(program: &Path, folder: &Path) -> Option<Vec<Value>> {
    tokio::time::timeout(Duration::from_secs(20), ask(program, folder)).await.ok()?
}

async fn ask(program: &Path, folder: &Path) -> Option<Vec<Value>> {
    let mut asked = Program::new(program, folder);
    asked.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--no-session-persistence"]);
    asked.args(["--tools", "", "--strict-mcp-config", "--setting-sources", ""]);
    let mut running = asked.start().ok()?;
    let request = |id: &str, request: Value| format!("{}\n", json!({"type": "control_request", "request_id": id, "request": request}));
    running.write(&request("start", json!({"subtype": "initialize"}))).await.ok()?;
    running.write(&request("limit", json!({"subtype": "get_usage", "skip_behaviors": true}))).await.ok()?;
    while let Some(event) = running.next().await.ok()? {
        if event["response"]["request_id"] == "limit" {
            running.wait().await;
            return read(&event["response"]["response"]);
        }
    }
    None
}

fn read(answer: &Value) -> Option<Vec<Value>> {
    let limits = answer["rate_limits"]["limits"].as_array()?.iter().filter_map(|l| {
        let used = l["percent"].as_f64()?;
        Some(json!({"kind": l["kind"], "group": l["group"], "only": l["scope"]["model"]["display_name"], "left": (100.0 - used).clamp(0.0, 100.0), "resets": l["resets_at"]}))
    });
    Some(limits.collect::<Vec<_>>()).filter(|l| !l.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_is_left_of_each_limit() {
        let week = json!({"kind": "weekly_scoped", "group": "weekly", "percent": 101, "resets_at": null, "scope": {"model": {"display_name": "Opus"}}});
        let hours = json!({"kind": "session", "group": "session", "percent": 12, "resets_at": "2026-12-24T10:20:00+00:00", "scope": null});
        assert_eq!(
            read(&json!({"rate_limits": {"limits": [hours, week]}})),
            Some(vec![
                json!({"kind": "session", "group": "session", "only": null, "left": 88.0, "resets": "2026-12-24T10:20:00+00:00"}),
                json!({"kind": "weekly_scoped", "group": "weekly", "only": "Opus", "left": 0.0, "resets": null}),
            ])
        );
        for nothing in [json!({"rate_limits": null}), json!({"rate_limits": {"limits": []}}), Value::Null] {
            assert_eq!(read(&nothing), None);
        }
    }
}
