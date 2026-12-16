use crate::{state::items, Value};
use serde_json::json;
use std::{
    collections::{BTreeMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
};

pub const AGENTS: [&str; 3] = ["claude", "codex", "copilot"];
fn var(k: &str) -> Option<String> {
    env::var(k).ok().filter(|s| !s.is_empty())
}
pub fn detect() -> String {
    if let Some(v) = var("DT_AGENT").filter(|v| AGENTS.contains(&v.as_str())) {
        return v;
    }
    let has = |prefix: &str| env::vars_os().any(|(k, _)| k.to_string_lossy().starts_with(prefix));
    if [
        "CLAUDECODE",
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDE_CODE_ENTRYPOINT",
    ]
    .iter()
    .any(|k| var(k).is_some())
    {
        "claude"
    } else if has("CODEX_") {
        "codex"
    } else if has("COPILOT_") || has("GITHUB_COPILOT") {
        "copilot"
    } else {
        "unknown"
    }
    .into()
}
pub fn session() -> Option<String> {
    [
        "DT_SESSION_ID",
        "CLAUDE_CODE_SESSION_ID",
        "CODEX_SESSION_ID",
        "COPILOT_SESSION_ID",
    ]
    .iter()
    .find_map(|k| var(k))
}
pub fn mark(s: &mut Value, agent: &str, at: &str) -> Result<bool, String> {
    let Some(id) = session() else {
        return Ok(false);
    };
    if items(&s["sessions"]).iter().any(|x| x["id"] == id) {
        return Ok(false);
    }
    if s["sessions"].is_null() {
        s["sessions"] = json!([])
    }
    s["sessions"]
        .as_array_mut()
        .ok_or("sessions must be an array")?
        .push(json!({"id":id,"agent":agent,"since":at}));
    Ok(true)
}
/// Skills by name under a folder: the frontmatter `name` of each SKILL.md, else its folder name.
pub fn skills_in(dir: &Path) -> BTreeMap<String, PathBuf> {
    let mut found = BTreeMap::new();
    scan(dir, 0, &mut HashSet::new(), &mut found);
    found
}
fn scan(dir: &Path, depth: u8, seen: &mut HashSet<PathBuf>, found: &mut BTreeMap<String, PathBuf>) {
    let Ok(canonical) = dir.canonicalize() else {
        return;
    };
    if !seen.insert(canonical) {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if name == "SKILL.md" {
            let Ok(body) = fs::read_to_string(path) else {
                continue;
            };
            let skill = frontmatter(&body, "name")
                .or_else(|| dir.file_name()?.to_str())
                .unwrap_or("");
            // A plugin may publish a skill as "<plugin>:<name>"; the flow only needs the bare name.
            let skill = skill.rsplit(':').next().unwrap_or("");
            found.entry(skill.into()).or_insert_with(|| dir.into());
        } else if depth < 7 && name != ".git" && name != "node_modules" && path.is_dir() {
            scan(&path, depth + 1, seen, found)
        }
    }
}
pub fn frontmatter<'a>(body: &'a str, field: &str) -> Option<&'a str> {
    let mut lines = body.lines();
    (lines.next() == Some("---")).then_some(())?;
    let value = lines
        .take_while(|l| *l != "---")
        .find_map(|l| l.strip_prefix(field)?.strip_prefix(':'))?;
    Some(value.trim().trim_matches(['\'', '"']))
}
pub fn home() -> Result<PathBuf, String> {
    var("DT_HOME")
        .map(PathBuf::from)
        .or_else(env::home_dir)
        .ok_or_else(|| "Missing home directory".into())
}
/// The companions the flow needs: the first column of the table in reference/companion-skills.md.
pub fn required(root: &Path) -> Result<Vec<String>, String> {
    let doc = fs::read_to_string(root.join("reference/companion-skills.md"))
        .map_err(|e| e.to_string())?;
    let required: Vec<_> = doc
        .lines()
        .skip_while(|l| !l.starts_with("| Skill"))
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .filter_map(|l| Some(l.split('|').nth(1)?.split('`').nth(1)?.into()))
        .collect();
    if required.is_empty() {
        return Err("Missing companion skill table".into());
    }
    Ok(required)
}
pub struct Companions {
    pub lines: Vec<String>,
    pub missing: Vec<String>,
    /// No skill folder exists at all, so `missing` lists everything although nothing was searched.
    pub unverified: bool,
}
/// The companions `agent` finds in its user folders under `home` and its project folders under `project`.
pub fn companions(
    root: &Path,
    cfg: &Value,
    agent: &str,
    home: &Path,
    project: &Path,
) -> Result<Companions, String> {
    let required = required(root)?;
    let mut dirs = vec![];
    for name in AGENTS {
        if name != agent && agent != "unknown" {
            continue;
        }
        let (user, own): (&[&str], &[&str]) = match name {
            "claude" => (&[".claude/skills", ".claude/plugins"], &[".claude/skills"]),
            "codex" => (
                &[".agents/skills", ".codex/skills", ".codex/plugins"],
                &[".agents/skills"],
            ),
            _ => (
                &[
                    ".copilot/skills",
                    ".agents/skills",
                    ".copilot/plugins",
                    ".copilot/installed-plugins",
                ],
                &[".github/skills", ".agents/skills", ".claude/skills"],
            ),
        };
        dirs.extend(user.iter().map(|p| home.join(p)));
        dirs.extend(own.iter().map(|p| project.join(p)));
        for extra in items(&cfg["companions"]["roots"][name])
            .iter()
            .filter_map(Value::as_str)
        {
            let in_home = extra
                .strip_prefix("~/")
                .or_else(|| extra.strip_prefix("~\\"));
            dirs.push(in_home.map_or_else(|| project.join(extra), |p| home.join(p)));
        }
    }
    let mut found = BTreeMap::new();
    let mut seen = HashSet::new();
    for dir in dirs {
        scan(&dir, 0, &mut seen, &mut found)
    }
    let unverified = seen.is_empty();
    let count = required.len();
    let missing: Vec<_> = required
        .into_iter()
        .filter(|n| !found.contains_key(n))
        .collect();
    let lines = if unverified {
        vec![format!(
            "COMPANION UNVERIFIED: no skill folder found for agent {agent}"
        )]
    } else if missing.is_empty() {
        vec![format!("COMPANIONS OK ({count})")]
    } else {
        missing
            .iter()
            .map(|n| format!("COMPANION MISSING {n}"))
            .collect()
    };
    Ok(Companions {
        lines,
        missing,
        unverified,
    })
}
