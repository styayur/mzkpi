use crate::*;
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub base_url: String,
    pub model: String,
    pub key_env: String,
    pub timeout_secs: u64,
    pub max_rounds: u8,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub granite_tools: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub imagine_fallback: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4.1-mini".into(),
            key_env: "OPENAI_API_KEY".into(),
            timeout_secs: 30,
            max_rounds: 5,
            granite_tools: false,
            imagine_fallback: false,
        }
    }
}
impl Config {
    pub fn load() -> Result<Self> {
        let c: Self = match env::var_os("MZKPI_CONFIG") {
            Some(p) => {
                serde_json::from_slice(&std::fs::read(p).map_err(|_| "cannot read MZKPI_CONFIG")?)
                    .map_err(|_| "invalid configuration")?
            }
            None => Self::default(),
        };
        let u = reqwest::Url::parse(&c.base_url).map_err(|_| "invalid base URL")?;
        let local = matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if !(u.scheme() == "https" || local && u.scheme() == "http")
            || !u.username().is_empty()
            || u.password().is_some()
            || u.query().is_some()
            || u.fragment().is_some()
            || c.model.trim().is_empty()
            || c.model.contains(char::is_control)
            || !c
                .key_env
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || ((c.key_env.is_empty() || c.granite_tools) && !local)
            || !(1..=180).contains(&c.timeout_secs)
            || !(1..=12).contains(&c.max_rounds)
        {
            return Err("invalid model, endpoint, key_env or limits");
        }
        Ok(c)
    }
}
pub trait ModelProvider {
    fn granite_tools(&self) -> bool {
        false
    }
    async fn next(&self, messages: &[Value], tools: &Value) -> Result<Value>;
}
impl ModelProvider for Config {
    fn granite_tools(&self) -> bool {
        self.granite_tools
    }
    async fn next(&self, messages: &[Value], tools: &Value) -> Result<Value> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(self.timeout_secs))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| "HTTP setup failed")?;
        let expected = tools
            .as_array()
            .filter(|v| self.granite_tools && v.len() == 1)
            .and_then(|v| v[0]["function"]["name"].as_str());
        let choice = match expected {
            Some(name) => json!({"type":"function","function":{"name":name}}),
            None => json!("auto"),
        };
        let mut req = client
            .post(format!(
                "{}/chat/completions",
                self.base_url.trim_end_matches('/')
            ))
            .json(
                &json!({"model":self.model,"messages":messages,"tools":tools,"tool_choice":choice}),
            );
        if !self.key_env.is_empty() {
            let key = env::var(&self.key_env)
                .ok()
                .filter(|s| !s.trim().is_empty())
                .ok_or(
                    "missing model key environment variable, see mzkpi config or use --random",
                )?;
            req = req.bearer_auth(key);
        }
        let mut res = req.send().await.map_err(network)?;
        if !res.status().is_success() {
            return Err(match res.status().as_u16() {
                400 | 422 => "model rejected request, check Chat Completions tool support",
                401 | 403 => "model authentication failed, check key_env",
                429 => "model rate limited",
                _ => "model HTTP error",
            });
        }
        let mut body = Vec::new();
        while let Some(chunk) = res.chunk().await.map_err(network)? {
            if body.len() + chunk.len() > 1048576 {
                return Err("model response too large");
            }
            body.extend(chunk)
        }
        let v: Value = serde_json::from_slice(&body).map_err(|_| "invalid model JSON")?;
        let msg = &v["choices"][0]["message"];
        if msg["role"] != "assistant"
            || !matches!(
                v["choices"][0]["finish_reason"].as_str(),
                Some("stop" | "tool_calls")
            )
        {
            return Err("invalid or incomplete model response");
        }
        if let Some(name) = expected
            && msg["tool_calls"].is_null()
        {
            return granite::decode(msg, name);
        }
        Ok(msg.clone())
    }
}
fn network(e: reqwest::Error) -> &'static str {
    if e.is_timeout() {
        "model timeout"
    } else {
        "model connection failed"
    }
}
