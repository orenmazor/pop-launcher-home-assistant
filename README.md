# Home Assistant for COSMIC Launcher

Press **Super**, type `ha what time is it?`, then press **Enter**. [Home Assistant Assist](https://developers.home-assistant.io/docs/intent_conversation_api/) answers in a desktop notification. Try `ha turn off the kitchen lights` when you're ready to control devices.

Typing alone doesn't read credentials or contact Home Assistant. **Enter sends the selected command immediately.** This is an independent plugin, not an official Home Assistant or System76 project.

## Requirements

- Linux with [pop-launcher](https://github.com/pop-os/launcher), desktop notifications, `busctl`, GNU `timeout`, and curl 7.82 or newer.
- [1Password CLI](https://developer.1password.com/docs/cli/app-integration/) with desktop app integration enabled for your user.
- A directly reachable Home Assistant HTTPS URL with a trusted server certificate. Prefer your local URL. The plugin doesn't follow redirects, use a proxy, or send an mTLS client certificate.
- Stable Rust and Cargo to build from source.

## Configure

1. Sign in as a dedicated **non-admin** Home Assistant user. In the user profile, go to **Security → Long-lived access tokens** and create a token for the launcher. Store it in a new 1Password item's password field. Use the token, not your Home Assistant login password.
2. Create a private config directory:

   ```sh
   config_dir="${XDG_CONFIG_HOME:-$HOME/.config}/pop-launcher-home-assistant"
   install -d -m 700 "$config_dir"
   ```

3. Save the following as `config.json` in that directory. Replace the example URL, account and [secret reference](https://developer.1password.com/docs/cli/secret-references/) with yours. Don't put the token itself in this file.

   ```json
   {
     "url": "https://ha.example.org",
     "account": "my.1password.com",
     "token_ref": "op://Private/Home Assistant Launcher Example/password",
     "agent_id": "conversation.home_assistant"
   }
   ```

4. Run `chmod 600 "$config_dir/config.json"`. The plugin reads the reference on each activation. Approve 1Password when prompted.

`agent_id` is optional and defaults to built-in Assist. Each command starts a new conversation. Other agents may send your text to external services. See [security and privacy](SECURITY.md) before using sensitive commands.

## Build and install

From the repository root:

```sh
cargo test --locked && cargo build --release --locked
dir="$HOME/.local/share/pop-launcher/plugins/home-assistant"
install -Dm755 target/release/pop-launcher-home-assistant "$dir/pop-launcher-home-assistant"
install -Dm644 plugin.ron "$dir/plugin.ron"
```

Restart the launcher backend or sign out and back in for discovery. To test without the launcher, run:

```sh
~/.local/share/pop-launcher/plugins/home-assistant/pop-launcher-home-assistant 'What time is it?'
```

The CLI sends immediately. It prints successful replies to stdout and errors to stderr. Failed or partially completed commands exit nonzero. Check what happened before retrying: some devices may already have changed state.

## Uninstall

```sh
dir="$HOME/.local/share/pop-launcher/plugins/home-assistant"
rm -- "$dir/pop-launcher-home-assistant" "$dir/plugin.ron"
rmdir -- "$dir"
```

Restart the launcher backend. Revoke the launcher's token in Home Assistant, then remove the dedicated 1Password item and local configuration if no longer needed.

## License

[MIT](LICENSE). Dependencies retain their own licenses. This repository distributes source, not bundled binaries.
