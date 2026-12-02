use std::path::Path;

pub fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let line = line.strip_prefix("export ").unwrap_or(line);
            let (key, value) = line.split_once('=')?;
            let key = key.trim();
            let valid =
                !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            valid.then(|| (key.to_string(), unquote(value.trim()).to_string()))
        })
        .collect()
}

fn unquote(value: &str) -> &str {
    for q in ['"', '\''] {
        if let Some(inner) = value.strip_prefix(q).and_then(|v| v.strip_suffix(q)) {
            return inner;
        }
    }
    value
}

pub fn load(root: &Path) -> Vec<(String, String)> {
    let mut merged: Vec<(String, String)> = Vec::new();
    for name in [".claude/ws.env", ".claude/ws.local.env"] {
        let Ok(text) = std::fs::read_to_string(root.join(name)) else {
            continue;
        };
        for (key, value) in parse(&text) {
            merged.retain(|(k, _)| k != &key);
            merged.push((key, value));
        }
    }
    merged
}

pub fn get(root: &Path, key: &str) -> Option<String> {
    std::env::var(key).ok().or_else(|| {
        load(root)
            .into_iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    })
}
