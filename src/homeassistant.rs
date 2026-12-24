use serde::Deserialize;
use serde_json::{Value, json};
use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    url: String,
    account: String,
    token_ref: String,
    agent_id: Option<String>,
}

impl Config {
    fn load() -> Result<Self, &'static str> {
        let base = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .ok_or("No configuration directory")?;
        let bytes = fs::read(base.join("pop-launcher-home-assistant/config.json"))
            .map_err(|_| "Cannot read pop-launcher-home-assistant/config.json")?;
        Self::parse(&bytes)
    }

    fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        let config: Self = serde_json::from_slice(bytes).map_err(|_| "Invalid config.json")?;
        if !config.url.starts_with("https://") || !config.token_ref.starts_with("op://") {
            return Err("Expected an HTTPS URL and a 1Password reference");
        }
        Ok(config)
    }

    fn token(&self) -> Result<String, &'static str> {
        let output = Command::new("timeout")
            .args([
                "45",
                "op",
                "--account",
                &self.account,
                "read",
                &self.token_ref,
            ])
            .stdin(Stdio::null())
            .output()
            .map_err(|_| "Cannot run timeout or op")?;
        if !output.status.success() {
            return Err("Cannot read the token. Check 1Password access.");
        }
        let token = String::from_utf8(output.stdout).map_err(|_| "Invalid token")?;
        let token = token.trim();
        if token.is_empty()
            || !token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err("Invalid Home Assistant token");
        }
        Ok(token.to_owned())
    }
}

fn request(token: &str, text: &str, agent: &str) -> String {
    // Quote the JSON as one curl config value. Neither token nor speech goes in curl's argv.
    let body = json!({"text": text, "agent_id": agent}).to_string();
    format!(
        "header = \"Authorization: Bearer {token}\"\njson = {}\n",
        Value::String(body)
    )
}

pub fn ask(text: &str) -> Result<String, String> {
    let config = Config::load()?;
    let url = format!(
        "{}/api/conversation/process",
        config.url.trim_end_matches('/')
    );
    let agent = config
        .agent_id
        .as_deref()
        .unwrap_or("conversation.home_assistant");
    let input = request(&config.token()?, text, agent);
    let mut curl = Command::new("curl")
        .args([
            "-q",
            "--silent",
            "--fail",
            "--globoff",
            "--proto",
            "=https",
            "--noproxy",
            "*",
            "--connect-timeout",
            "5",
            "--max-time",
            "30",
            "--max-filesize",
            "1048576",
            "--config",
            "-",
            "--url",
            &url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "Cannot start curl")?;
    let sent = curl.stdin.take().unwrap().write_all(input.as_bytes());
    let output = curl
        .wait_with_output()
        .map_err(|_| "Cannot read curl response")?;
    if sent.is_err() || !output.status.success() {
        return Err("Request failed. Check Home Assistant before retrying.".into());
    }
    let data: Value =
        serde_json::from_slice(&output.stdout).map_err(|_| "Invalid Assist response")?;
    speech(&data)
}

fn speech(data: &Value) -> Result<String, String> {
    let response = &data["response"];
    let message = response
        .pointer("/speech/plain/speech")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());
    let failed = response
        .pointer("/data/failed")
        .and_then(Value::as_array)
        .is_some_and(|targets| !targets.is_empty());

    match response["response_type"].as_str() {
        Some("error") => Err(message
            .unwrap_or("Assist could not handle the request.")
            .to_owned()),
        Some("action_done" | "query_answer") if !failed => message
            .map(str::to_owned)
            .ok_or_else(|| "No speech response. Check Home Assistant before retrying.".into()),
        Some("partial_action_done" | "action_done" | "query_answer") => Err(format!(
            "Some targets failed. {}",
            message.unwrap_or("Check Home Assistant before retrying.")
        )),
        _ => Err("Unexpected Assist response. Check Home Assistant before retrying.".into()),
    }
}

#[test]
fn config_requires_https_and_a_secret_reference() {
    let parse = |url: &str, token_ref: &str| {
        let config = json!({"url": url, "account": "example", "token_ref": token_ref});
        Config::parse(config.to_string().as_bytes())
    };
    let reference = "op://vault/item/password";
    assert!(parse("https://ha.example.org", reference).is_ok());
    assert!(parse("http://ha.example.org", reference).is_err());
    assert!(parse("https://ha.example.org", "plaintext").is_err());
    assert!(Config::parse(b"not json").is_err());
}

#[test]
fn user_text_cannot_add_curl_options() {
    let text = "quote \" and \\ \nurl = https://example.invalid";
    let input = request("test", text, "agent");
    assert_eq!(input.lines().count(), 2);
    let (_, quoted) = input.lines().nth(1).unwrap().split_once(" = ").unwrap();
    let body: String = serde_json::from_str(quoted).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["text"], text);
}

#[test]
fn assist_errors_preserve_the_spoken_reason() {
    let reply = json!({"response":{"response_type":"error", "speech":{"plain":{"speech":"No lights found"}}}});
    assert_eq!(speech(&reply).unwrap_err(), "No lights found");
    assert!(speech(&json!({"response":{"response_type":"error"}})).is_err());
}

#[test]
fn only_complete_actions_and_answers_succeed() {
    let mut reply = json!({"response":{"speech":{"plain":{"speech":"OK"}},"data":{"failed":[]}}});
    for kind in ["action_done", "query_answer"] {
        reply["response"]["response_type"] = json!(kind);
        assert_eq!(speech(&reply).unwrap(), "OK");
    }
    for kind in ["partial_action_done", "unknown"] {
        reply["response"]["response_type"] = json!(kind);
        assert!(speech(&reply).is_err());
    }
    reply["response"]["response_type"] = json!("action_done");
    reply["response"]["data"]["failed"] = json!([{"name":"Lamp"}]);
    assert!(speech(&reply).is_err());
    assert!(speech(&json!({})).is_err());
}
