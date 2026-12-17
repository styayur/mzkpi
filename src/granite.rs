//! Opt-in loopback dialect for Granite servers returning a JSON call array
//! instead of Chat Completions tool_calls. Never extract JSON from prose.
use crate::*;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    name: String,
    arguments: Arguments,
}
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Arguments {
    Query { query: String },
    Empty {},
}

fn empty(name: &str) -> bool {
    matches!(
        name,
        "get_player_status" | "pause_music" | "resume_music" | "stop_music"
    )
}

pub fn prepare(name: &str, schema: &mut Value, system: &mut String) {
    let mut params = json!({"type":"object","properties":{},"required":[]});
    if !empty(name) {
        params["properties"] = json!({"query":{"type":"string"}});
        params["required"] = json!(["query"]);
    }
    *schema = json!([{"type":"function","function":{"name":name,"description":"Music action","parameters":params}}]);
    *system = format!(
        "Call {name} with only the literal music search term or title in its original language, without punctuation or quotes."
    );
}

pub fn decode(msg: &Value, expected: &str) -> Result<Value> {
    if !msg["tool_calls"].is_null() || !msg["function_call"].is_null() || !msg["refusal"].is_null()
    {
        return Err("conflicting Granite response");
    }
    let body = msg["content"]
        .as_str()
        .filter(|s| s.len() <= 4096)
        .ok_or("missing Granite call")?;
    let [call]: [Call; 1] = serde_json::from_str(body).map_err(|_| "invalid Granite call array")?;
    if call.name != expected {
        return Err("unexpected Granite tool");
    }
    let args = match call.arguments {
        Arguments::Empty {} if empty(expected) => json!({}),
        Arguments::Query { query } if !empty(expected) && !query.trim().is_empty() => {
            json!({"query":query})
        }
        _ => return Err("invalid Granite arguments"),
    };
    Ok(json!({"role":"assistant","tool_calls":[{"function":{"name":expected,"arguments":args}}]}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_one_exact_array() {
        let body = r#"[{"name":"play_track","arguments":{"query":"月"}}]"#;
        let parse = |s: &str| decode(&json!({"content":s}), "play_track");
        assert!(parse(body).is_ok());
        for bad in [
            format!("Here: {body}"),
            format!("{body}{body}"),
            body.replace("play_track", "stop_music"),
            body.replace("\"月\"", "\"月\",\"artist\":\"any\""),
            body.replace("\"月\"", "\"月\",\"query\":\"风\""),
            "[]".into(),
            format!("[{0},{0}]", &body[1..body.len() - 1]),
        ] {
            assert!(parse(&bad).is_err())
        }
        assert!(decode(&json!({"content":body,"tool_calls":[]}), "play_track").is_err());
    }
}
