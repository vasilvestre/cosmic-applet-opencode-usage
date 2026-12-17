# COSMIC OpenCode Usage

> **Disclaimer:** This project is not built by the OpenCode team and is not affiliated with OpenCode or Anomaly Innovations, Inc. in any way. OpenCode is a trademark of Anomaly Innovations, Inc.

A COSMIC panel applet that shows your OpenCode Go quota on Pop!_OS, COSMIC, and other Linux desktops.

The panel label shows the three quota windows side by side, for example `5h 4% · 7d 93% · 30d 90%`. Click it to see each window with its progress bar and reset time:

- 5 hours (rolling)
- Week
- Month

The applet refreshes every 60 seconds and shows a warning bar when a window reaches 70 % or 90 %.

It reads the quota with `opencode api GET /api/experimental/usage/limits`, so it uses the same local OpenCode service and credentials as the `opencode` CLI. The endpoint covers the OpenCode Go subscription. Other connected accounts (GitHub Copilot, Kimi) do not expose a quota from the local server. The local endpoint does not expose a plan name such as Go, Go+, or Team, so the applet shows the Go badge and the workspace name.

## Install

Build and install the applet with `just`:

```sh
just build-release
sudo just install
```

Then add the applet in **Settings > Desktop > Panel > Add applet**, choose **COSMIC Applet OpenCode Usage**, and place it in the panel.

To install for one user without `sudo`, copy the binary and desktop files into `~/.local`:

```sh
just build-release
install -Dm0755 target/release/cosmic-applet-opencode-usage ~/.local/bin/cosmic-applet-opencode-usage
install -Dm0644 res/com.vasilvestre.CosmicAppletOpencodeUsage.desktop ~/.local/share/applications/com.vasilvestre.CosmicAppletOpencodeUsage.desktop
for size in res/icons/hicolor/*/apps; do
  install -Dm0644 "$size/com.vasilvestre.CosmicAppletOpencodeUsage.svg" \
    "$HOME/.local/share/icons/hicolor/$(basename "$(dirname "$size")")/apps/com.vasilvestre.CosmicAppletOpencodeUsage.svg"
done
```

The applet runs `opencode` from `PATH`. Make sure `opencode` is available in the panel environment, for example through a symlink in `~/.local/bin`.

## Development

```sh
just build-debug
just check
just fmt
cargo test
```

## License

GPL-3.0-only.

Next:

```sh
just build-release
sudo just install
```
