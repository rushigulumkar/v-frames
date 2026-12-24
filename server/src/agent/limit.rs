//! What is left on the person's plan, and when it starts again.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::process::{Program, asks_within};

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

/// Ask Antigravity, which has a command for it that uses nothing up either.
pub async fn antigravity(program: &Path) -> Option<Vec<Value>> {
    // it takes about 10 seconds
    let answer = asks_within(40, program, &["usage", "--json"]).await?;
    read_antigravity(&serde_json::from_slice(&answer.stdout).ok()?)
}

fn read_antigravity(answer: &Value) -> Option<Vec<Value>> {
    let groups = answer["command"]["data"]["groups"].as_array()?;
    let limits = groups.iter().flat_map(|group| {
        // which models it is about only matters when there are several groups
        let only = if groups.len() > 1 { &group["name"] } else { &Value::Null };
        group["buckets"].as_array().into_iter().flatten().filter_map(move |l| {
            let left = l["remaining_fraction"].as_f64()?;
            let kind = if l["window"] == "5h" { "session" } else { l["window"].as_str()? };
            Some(json!({"kind": kind, "group": kind, "only": only, "left": (left * 100.0).clamp(0.0, 100.0), "resets": l["reset_time"]}))
        })
    });
    let mut limits: Vec<Value> = limits.collect();
    limits.sort_by_key(|l| l["kind"] != "session");
    Some(limits).filter(|l| !l.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_antigravitys_limits() {
        let group = |name: &str| json!({"name": name, "buckets": [
            {"id": "w", "window": "weekly", "remaining_fraction": 0.75, "reset_time": "2026-12-29T11:51:55Z"},
            {"id": "h", "window": "5h", "remaining_fraction": 0.5, "reset_time": "2026-12-24T11:02:16Z"},
        ]});
        let answer = |groups: Value| read_antigravity(&json!({"command": {"name": "usage", "data": {"groups": groups}}}));
        assert_eq!(
            answer(json!([group("Gemini Models")])),
            Some(vec![
                json!({"kind": "session", "group": "session", "only": null, "left": 50.0, "resets": "2026-12-24T11:02:16Z"}),
                json!({"kind": "weekly", "group": "weekly", "only": null, "left": 75.0, "resets": "2026-12-29T11:51:55Z"}),
            ])
        );
        assert_eq!(answer(json!([group("Gemini Models"), group("Other models")])).unwrap()[1]["only"], "Other models");
        assert_eq!(answer(json!([])), None);
        assert_eq!(read_antigravity(&json!({"status": "ERROR"})), None);
    }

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
