# Home Assistant for COSMIC Launcher

Press **Super**, type a command and press **Enter**:

```text
ha what time is it?
ha turn off the kitchen lights
ha is the garage door open?
```

[Home Assistant Assist](https://developers.home-assistant.io/docs/intent_conversation_api/) replies in a desktop notification. Nothing goes to Home Assistant while you type. Pressing Enter sends the command without further confirmation.

## Requirements

- Linux with [pop-launcher](https://github.com/pop-os/launcher), desktop notifications, `busctl`, GNU `timeout`, curl 7.82+, Git and stable Rust with Cargo.
- [1Password CLI](https://developer.1password.com/docs/cli/app-integration/) with desktop app integration enabled.
- A direct Home Assistant HTTPS URL with a trusted certificate. Prefer the local URL. The plugin doesn't use a proxy, follow redirects or supply an mTLS client certificate.

## Install

```sh
(
  set -e
  git clone https://github.com/orenmazor/pop-launcher-home-assistant.git
  cd pop-launcher-home-assistant
  cargo test --locked
  cargo build --release --locked
  dir="$HOME/.local/share/pop-launcher/plugins/home-assistant"
  install -Dm755 target/release/pop-launcher-home-assistant "$dir/pop-launcher-home-assistant"
  install -Dm644 plugin.ron "$dir/plugin.ron"
)
```

## Configure

In a dedicated **non-admin** Home Assistant user's profile, open **Security → Long-lived access tokens**. Create a launcher token and save it in a new 1Password item's password field. Use a [secret reference](https://developer.1password.com/docs/cli/secret-references/) in the config, never the token or your login password.

```sh
config_dir="${XDG_CONFIG_HOME:-$HOME/.config}/pop-launcher-home-assistant"
install -d -m 700 "$config_dir"
```

Save this as `config.json` in that directory with your URL, account and item reference. Run `chmod 600 "$config_dir/config.json"`.

```json
{
  "url": "https://ha.example.org",
  "account": "my.1password.com",
  "token_ref": "op://Private/Home Assistant Launcher Example/password",
  "agent_id": "conversation.home_assistant"
}
```

`agent_id` defaults to built-in Assist. Each command starts a new conversation and reads the token from 1Password. Other agents may send text to external services. See [security and privacy](SECURITY.md).

Restart the launcher backend or sign out and back in. To test directly, run `~/.local/share/pop-launcher/plugins/home-assistant/pop-launcher-home-assistant 'What time is it?'`.

The CLI prints replies to stdout and errors to stderr. Failed or partial commands exit nonzero. Check device state before retrying.

## Uninstall

Remove `pop-launcher-home-assistant` and `plugin.ron` from `~/.local/share/pop-launcher/plugins/home-assistant/`, then restart the launcher backend. Revoke the launcher token in Home Assistant. Remove the dedicated 1Password item and config if no longer needed.

[MIT](LICENSE). This independent plugin is not an official Home Assistant or System76 project. Dependencies retain their own licenses.
