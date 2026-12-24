use std::collections::BTreeSet;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Skill(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a skill's name is empty")]
pub struct EmptySkill;

impl Skill {
    pub fn new(name: impl Into<String>) -> Result<Self, EmptySkill> {
        let name = name.into();
        if name.is_empty() {
            Err(EmptySkill)
        } else {
            Ok(Self(name))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Skill {
    type Err = EmptySkill;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::new(name)
    }
}

impl fmt::Display for Skill {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct StopPayload {
    #[serde(default)]
    pub cwd: Option<PathBuf>,
    #[serde(default)]
    pub transcript_path: Option<PathBuf>,
    #[serde(default)]
    pub stop_hook_active: bool,
}

impl StopPayload {
    pub fn block_already_fired(&self) -> bool {
        self.stop_hook_active
    }
}

pub fn skills_invoked(transcript: &str) -> BTreeSet<Skill> {
    transcript
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .flat_map(|value| invocations(&value))
        .collect()
}

fn invocations(value: &Value) -> BTreeSet<Skill> {
    match value {
        Value::Object(map) => {
            let invoked = if map.get("type") == Some(&Value::String("tool_use".into()))
                && map.get("name") == Some(&Value::String("Skill".into()))
                && let Some(Value::String(name)) =
                    map.get("input").and_then(|input| input.get("skill"))
                && let Ok(skill) = Skill::new(name.as_str())
            {
                Some(skill)
            } else {
                None
            };
            invoked
                .into_iter()
                .chain(map.values().flat_map(invocations))
                .collect()
        }
        Value::Array(items) => items.iter().flat_map(invocations).collect(),
        _ => BTreeSet::new(),
    }
}

pub fn missing<'a>(required: &'a [Skill], invoked: &BTreeSet<Skill>) -> Vec<&'a Skill> {
    required
        .iter()
        .filter(|skill| !invoked.contains(*skill))
        .collect()
}

pub fn block_reason(missing: &[&Skill], changed: &[String]) -> String {
    let list = |lines: &[&str]| {
        lines
            .iter()
            .map(|line| format!("  {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let missing: Vec<&str> = missing.iter().map(|skill| skill.as_str()).collect();
    let changed: Vec<&str> = changed.iter().map(String::as_str).collect();
    format!(
        "Prose changed in this session, and these skills were never invoked:\n{}\n\n\
         Changed:\n{}\n\n\
         The project requires each of them before a first draft. Invoke what is missing with the \
         Skill tool and take the prose through its rules, or say plainly that the change carries \
         no prose — a ticked checkbox, a rename, a path.",
        list(&missing),
        list(&changed),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_first_stop_of_a_turn_has_fired_no_block() {
        let payload: StopPayload =
            serde_json::from_str(r#"{"stop_hook_active": false}"#).expect("a payload");
        assert!(!payload.block_already_fired());
    }

    #[test]
    fn a_stop_that_follows_a_block_has_fired_one() {
        let payload: StopPayload =
            serde_json::from_str(r#"{"stop_hook_active": true}"#).expect("a payload");
        assert!(payload.block_already_fired());
    }

    #[test]
    fn a_payload_that_omits_the_field_has_fired_no_block() {
        let payload: StopPayload = serde_json::from_str("{}").expect("a payload");
        assert!(!payload.block_already_fired());
    }

    #[test]
    fn a_skill_with_an_empty_name_is_refused() {
        assert_eq!("".parse::<Skill>(), Err(EmptySkill));
    }

    #[test]
    fn a_skill_keeps_the_name_it_was_given() {
        assert_eq!(
            "technical-writing"
                .parse::<Skill>()
                .map(|skill| skill.to_string()),
            Ok("technical-writing".to_string())
        );
    }
}
