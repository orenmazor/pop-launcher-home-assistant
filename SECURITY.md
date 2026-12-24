# Reporting security issues

[Report a vulnerability privately](https://github.com/orenmazor/pop-launcher-home-assistant/security/advisories/new).
Include the commit, OS, launcher version and steps to reproduce using fake credentials.
Do not include tokens, private URLs, vault references, or real household commands.
If a token leaks, revoke it in the Home Assistant user profile before replacing it.

## Trust boundaries

- The plugin runs as your desktop user. It trusts your configuration, the programs on
  your PATH and the configured HTTPS server. Anyone who can change the URL can
  redirect the next authenticated request. Use a private config directory.
- Use a dedicated non-admin Home Assistant user. A token inherits that user's
  permissions. Hiding entities from Assist does not restrict the token's API access.
- Launcher searches stay local to the launcher and plugin. Activating a result sends
  the command immediately, without a second confirmation. The CLI also sends immediately.
- Requests use curl's standard TLS checks, with no redirects or automatic retries.
  The plugin passes the token to curl through stdin, not command-line arguments.
- CLI commands can appear in shell history and process listings. Notification text
  passes through busctl arguments and may be visible to local users, in notification
  history or on the lock screen. Home Assistant and any configured conversation
  provider may retain commands.
