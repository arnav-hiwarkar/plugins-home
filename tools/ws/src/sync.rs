use crate::cmd::git_run;
use crate::envfile;
use crate::repos::{discover, facts, render_map, UpstreamPush};
use serde_json::{Map, Value};
use std::path::Path;

pub const MAP: &str = "docs/repos.md";
pub const SETTINGS_LOCAL: &str = ".claude/settings.local.json";
pub const MEMORY_DIR: &str = ".claude/memory";

pub struct Report {
    pub map_changed: bool,
    pub notes: Vec<String>,
}

pub fn quick(root: &Path) -> Result<bool, String> {
    let repos = discover(root);
    let map = render_map(&repos);
    let path = root.join(MAP);
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    if current == map {
        return Ok(false);
    }
    std::fs::write(&path, map).map_err(|e| format!("write {MAP}: {e}"))?;
    Ok(true)
}

pub fn full(root: &Path) -> Result<Report, String> {
    let mut notes = Vec::new();
    for repo in discover(root) {
        let f = facts(&repo);
        if let UpstreamPush::Live(url) = &f.upstream_push {
            git_run(
                &repo.path,
                &[
                    "remote",
                    "set-url",
                    "--push",
                    "upstream",
                    "DISABLED-storytold-is-read-only",
                ],
            )?;
            notes.push(format!(
                "{}: upstream push URL was {url}; now disabled",
                repo.name
            ));
        }
        for kind in ["agents", "skills", "agent-memory"] {
            if repo.path.join(".claude").join(kind).is_dir() {
                notes.push(format!(
                    "{}: has .claude/{kind}; it does not load from the workspace root. Copy what you want into .claude/{kind}/{}--<name>",
                    repo.name, repo.name
                ));
            }
        }
        if let Some(hooks) = repo_hooks(&repo.path) {
            notes.push(format!(
                "{}: .claude/settings.json defines hooks ({hooks}); they do not run from the root",
                repo.name
            ));
        }
    }
    write_local_settings(root)?;
    let map_changed = quick(root)?;
    Ok(Report { map_changed, notes })
}

fn repo_hooks(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(".claude/settings.json")).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    let hooks = value.get("hooks")?.as_object()?;
    (!hooks.is_empty()).then(|| hooks.keys().cloned().collect::<Vec<_>>().join(", "))
}

pub fn write_local_settings(root: &Path) -> Result<(), String> {
    let path = root.join(SETTINGS_LOCAL);
    let mut doc: Map<String, Value> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let mut env = doc
        .get("env")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for (key, value) in envfile::load(root) {
        env.insert(key, Value::String(value));
    }
    env.insert(
        "WS_ROOT".to_string(),
        Value::String(root.to_string_lossy().to_string()),
    );
    doc.insert("env".to_string(), Value::Object(env));
    doc.insert(
        "autoMemoryDirectory".to_string(),
        Value::String(root.join(MEMORY_DIR).to_string_lossy().to_string()),
    );
    let text =
        serde_json::to_string_pretty(&Value::Object(doc)).map_err(|e| format!("settings: {e}"))?;
    std::fs::write(&path, format!("{text}\n")).map_err(|e| format!("write {SETTINGS_LOCAL}: {e}"))
}
