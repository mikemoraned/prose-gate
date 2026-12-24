#![allow(clippy::expect_used, reason = "a test reports failure by panicking")]

use prose_gate::{Skill, missing, skills_invoked};
use serde_json::{Value, json};

const WRITING: &str = "softaworks-agent-toolkit-writing-clearly-and-concisely";
const TECHNICAL: &str = "technical-writing";

fn skill(name: &str) -> Skill {
    Skill::new(name).expect("a skill's name is not empty")
}

fn required() -> Vec<Skill> {
    vec![skill(WRITING), skill(TECHNICAL)]
}

fn line(value: Value) -> String {
    value.to_string()
}

fn transcript_line_invoking(name: &str) -> String {
    line(json!({
        "type": "assistant",
        "message": {
            "role": "assistant",
            "content": [{
                "type": "tool_use",
                "id": "toolu_01",
                "name": "Skill",
                "input": { "skill": name },
                "caller": { "type": "direct" }
            }]
        }
    }))
}

#[test]
fn an_invocation_is_found_however_deeply_it_nests() {
    let found = skills_invoked(&transcript_line_invoking(WRITING));
    assert_eq!(
        found.iter().map(Skill::as_str).collect::<Vec<_>>(),
        [WRITING]
    );
}

#[test]
fn every_invocation_of_a_session_is_found() {
    let transcript = format!(
        "{}\n{}\n",
        transcript_line_invoking(WRITING),
        transcript_line_invoking(TECHNICAL)
    );
    assert!(missing(&required(), &skills_invoked(&transcript)).is_empty());
}

#[test]
fn a_skill_never_invoked_is_reported_alone() {
    let found = skills_invoked(&transcript_line_invoking(WRITING));
    assert_eq!(
        missing(&required(), &found)
            .into_iter()
            .map(Skill::as_str)
            .collect::<Vec<_>>(),
        [TECHNICAL]
    );
}

#[test]
fn the_definition_of_the_skill_tool_is_not_an_invocation() {
    let definition = line(json!({
        "type": "attachment",
        "attachment": {
            "tools": [{
                "name": "Skill",
                "description": "Invoke a skill.",
                "input_schema": {
                    "type": "object",
                    "properties": {
                        "skill": { "type": "string", "description": "The name of a skill" }
                    }
                }
            }]
        }
    }));
    assert!(skills_invoked(&definition).is_empty());
}

#[test]
fn naming_a_skill_in_prose_is_not_an_invocation() {
    let read_of_claude_md = line(json!({
        "type": "user",
        "message": {
            "content": [{
                "type": "tool_result",
                "content": format!("- `{WRITING}` carries the general principles")
            }]
        }
    }));
    assert!(skills_invoked(&read_of_claude_md).is_empty());
}

#[test]
fn an_unparseable_line_leaves_the_rest_readable() {
    let transcript = format!(
        "not json\n{}\n{{\"type\":\"assis",
        transcript_line_invoking(TECHNICAL)
    );
    assert_eq!(
        skills_invoked(&transcript)
            .iter()
            .map(Skill::as_str)
            .collect::<Vec<_>>(),
        [TECHNICAL]
    );
}

#[test]
fn an_empty_transcript_records_no_invocation() {
    assert!(skills_invoked("").is_empty());
}

#[test]
fn a_tool_that_merely_mentions_a_skill_is_not_an_invocation() {
    let bash = line(json!({
        "type": "tool_use",
        "name": "Bash",
        "input": { "command": format!("echo {WRITING}") }
    }));
    assert!(skills_invoked(&bash).is_empty());
}
