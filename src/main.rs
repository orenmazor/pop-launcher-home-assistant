mod homeassistant;

use pop_launcher::{PluginResponse, PluginSearchResult, Request};
use std::io::{self, BufRead, Write};
use std::process::{Command, ExitCode};

fn send(response: PluginResponse) -> io::Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &response)?;
    writeln!(out)?;
    out.flush()
}

fn notify(message: &str) -> io::Result<()> {
    let body = message
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let status = Command::new("busctl")
        .args([
            "--user",
            "--quiet",
            "--timeout=5",
            "--",
            "call",
            "org.freedesktop.Notifications",
            "/org/freedesktop/Notifications",
            "org.freedesktop.Notifications",
            "Notify",
            "susssasa{sv}i",
            "Home Assistant",
            "0",
            "go-home",
            "Home Assistant",
            &body,
            "0",
            "0",
            "-1",
        ])
        .status()?;
    if !status.success() {
        return Err(io::Error::other("Cannot send desktop notification"));
    }
    Ok(())
}

#[derive(Default)]
struct Selection {
    id: u32,
    text: Option<String>,
}

impl Selection {
    fn search(&mut self, query: &str) -> Option<PluginSearchResult> {
        self.id = self.id.wrapping_add(1);
        self.text = query
            .strip_prefix("ha ")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        Some(PluginSearchResult {
            id: self.id,
            name: self.text.clone()?,
            description: "Home Assistant · Enter to send".into(),
            ..Default::default()
        })
    }

    fn activate(&mut self, id: u32) -> Option<String> {
        if id != self.id {
            return None;
        }
        self.text.take()
    }
}

fn main() -> io::Result<ExitCode> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() {
        run_launcher()?;
        Ok(ExitCode::SUCCESS)
    } else {
        run_cli(&args.join(" "))
    }
}

fn run_cli(input: &str) -> io::Result<ExitCode> {
    if input.trim().is_empty() || input.starts_with('-') {
        return Err(io::Error::other(
            "Usage: pop-launcher-home-assistant 'question or command'",
        ));
    }
    match homeassistant::ask(input.trim()) {
        Ok(answer) => {
            println!("{answer}");
            Ok(ExitCode::SUCCESS)
        }
        Err(reason) => {
            eprintln!("{reason}");
            Ok(ExitCode::FAILURE)
        }
    }
}

fn run_launcher() -> io::Result<()> {
    let mut selection = Selection::default();
    for line in io::stdin().lock().lines() {
        match serde_json::from_str::<Request>(&line?)? {
            Request::Search(query) => {
                if let Some(result) = selection.search(&query) {
                    send(PluginResponse::Append(result))?;
                }
                send(PluginResponse::Finished)?;
            }
            Request::Activate(id) => {
                if let Some(text) = selection.activate(id) {
                    send(PluginResponse::Close)?;
                    let message = homeassistant::ask(&text)
                        .unwrap_or_else(|reason| format!("Assist error: {reason}"));
                    if let Err(error) = notify(&message) {
                        eprintln!("Home Assistant notification failed: {error}");
                    }
                }
            }
            Request::Close | Request::Interrupt => selection.text = None,
            Request::Exit => break,
            _ => {}
        }
    }
    Ok(())
}

#[test]
fn only_the_current_result_can_be_sent_once() {
    let mut s = Selection::default();
    assert!(s.search("ha   ").is_none());
    assert!(s.search("hall lights").is_none());
    let old = s.search("ha kitchen").unwrap();
    let current = s.search("ha   kitchen lights? ").unwrap();
    assert!(s.activate(old.id).is_none());
    assert_eq!(s.activate(current.id).as_deref(), Some("kitchen lights?"));
    assert!(s.activate(current.id).is_none());
}
