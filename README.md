# Link Router

Android-style URL and link router for Linux desktops and multi-profile Chrome setups.

## Build

Requires Rust, GTK 4 (`>= 4.14`), and libadwaita (`>= 1.6`).

```bash
cargo build --release
```

## Install

```bash
./target/release/link-router install
```

This copies the binary to `~/.local/bin/link-router` and writes the `.desktop` file and icon. The desktop entry and the Chrome Native Messaging host run that copy, so `cargo clean` does not break routing. After a rebuild, run `./target/release/link-router install` again to update the copy. Pass `--binary-path <PATH>` to register a binary in place without copying it.

The commands below assume `~/.local/bin` is on your `PATH`.

## Quick start

1. Check discovered targets and test a URL without changing system defaults:

```bash
link-router targets
link-router test https://acme.atlassian.net/browse/TM-123
```

2. Open the GTK4 manager to configure your fallback browser and rules:

```bash
link-router manager
```

3. Example `~/.config/link-router/config.toml` for routing work Jira URLs to a specific Chrome profile:

```toml
fallback_target = "chrome:Default"
unwrap_redirects = true
strip_tracking_params = false
detect_self_loop = false
bypass_query_params = []

[[rules]]
id = "work-jira"
name = "Work Jira"
enabled = true
host = "*.atlassian.net"
action = "always"
target = "chrome:Profile 1"
```

- `link_router=browser` in a URL query string keeps the link out of apps and opens it in a browser. Rules whose target is a browser profile (`chrome:`, `chrome-incognito:`, `firefox:`) still apply, so a bypassed link can land in the right profile. Without such a rule, the link opens in the fallback browser, or stays in the current Chrome profile when the extension sees it. Add custom query parameters or `key=value` pairs to `bypass_query_params` for apps that append their own bypass markers.
- Set `detect_self_loop = true` to detect when a target app invokes Link Router itself and fall back to the browser instead of looping.

4. Register as the desktop `http`/`https` handler:

```bash
link-router install --register-default
```

## Chrome extension setup

1. Open `chrome://extensions` in each Chrome profile where you want links intercepted.
2. Enable **Developer mode** and click **Load unpacked**, selecting `extension/`.
3. Copy the unpacked extension ID and register the Native Messaging host. Each Chrome profile can show a different ID, so run this once per profile (or pass `--extension-id` several times). IDs already registered stay allowed:

```bash
link-router install --extension-id <EXTENSION_ID>
```

4. Click the Link Router toolbar icon in each Chrome profile and select which profile that window belongs to (or let it auto-match by signed-in email).
5. Hold `Alt` while clicking a link to bypass routing once, or use the pause switch in the popup.

## Uninstall

```bash
link-router uninstall
```

## License

MIT. See [LICENSE](LICENSE).
