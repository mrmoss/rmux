# rmux

**A lightweight, no-setup alternative to tmux.** rmux splits one terminal window into panes, each running its own shell. It's one small binary for Linux and macOS, it works with the mouse out of the box, and every shortcut is a single key combination: no prefix key, no config to write, nothing to learn before you can use it.

```bash
rmux
```

Press `Ctrl+V` to split side by side, `Ctrl+H` to split top and bottom, then click a pane to work in it. The footer lists the keys.

## Why rmux instead of tmux?

| | rmux | tmux |
|---|---|---|
| Shortcuts | Direct: `Ctrl+V` splits, `Ctrl+Arrow` moves | A prefix first (`Ctrl+B`, then a key) |
| Mouse | On by default: scroll, click, select, resize, rearrange | Off until you `set -g mouse on` |
| Scrolling a pane | Mouse wheel, straight away | Copy mode (`Ctrl+B [`), or the mouse once it's enabled |
| Copying text | Drag, then `Ctrl+Shift+C`; straight to the system clipboard | Copy mode, then OSC 52 (`set-clipboard`) or piping to `xclip`/`pbcopy` |
| Block (rectangular) selection | `Ctrl` + drag | Copy mode, then `Space` and `v` (vi keys) |
| Rearranging panes | Drag a pane's title bar onto another | `swap-pane` commands or shortcuts |
| Typing into every pane at once | `Ctrl+B` (broadcast mode) | `setw synchronize-panes on` |
| Configuration | Optional: one plain `key = value` file, created for you with every setting explained | `~/.tmux.conf`, written from scratch |
| On-screen help | Footer lists every shortcut | `Ctrl+B ?` |

### Improvements in this version

- **Per-pane scrollback:** the wheel scrolls only the pane under the pointer, through 10,000 lines of history (capped at 32 MB per pane, so very wide panes keep fewer). In full-screen programs (`less`, `vim`, `htop`) it sends arrow keys instead, as a normal terminal does. Any key jumps back to live output.
- **Click to focus:** click any pane to make it active.
- **Text selection that stays inside the pane:** dragging never picks up borders or the pane next to it. `Ctrl` + drag selects a rectangle, for columns of output.
- **Real clipboard integration:** `Ctrl+Shift+C` copies the highlighted text to the system clipboard (macOS pasteboard, Wayland or X11) with no helper programs to install. It also sends OSC 52, so copying works over SSH in terminals that support it (kitty, Ghostty, WezTerm, Alacritty, foot, iTerm2, Windows Terminal…). While text is highlighted, `Ctrl+C` copies rather than interrupting the program.
- **Bracketed paste:** multi-line pastes arrive as one block, so a pasted script doesn't run line by line in shells that support it. In broadcast mode a paste goes to every pane.
- **Copied/Pasted status:** a short message on the pane's border confirms each copy or paste, and says so when copying failed.
- **Drag-and-drop rearranging:** drag a pane by its title bar and drop it on another to swap them; the target lights up while you drag.
- **Mouse resizing:** drag a pane's left, right or bottom border to move that split.
- **Flicker-free drawing:** each frame is drawn off-screen and sent in one go, inside a synchronized update, so borders don't flash while scrolling or resizing.

### What tmux does that rmux doesn't

rmux is deliberately small. If you need any of these, stay with tmux:

- **Detach and reattach:** tmux sessions keep running after you close the terminal or lose an SSH connection, and you can reattach later. rmux's panes end when rmux exits.
- **Windows/tabs:** tmux has several windows per session; rmux has one screen of panes.
- **Scripting and deep configuration:** tmux can be driven from scripts, rebound, themed and extended with plugins. rmux has a handful of simple settings.
- **Copy-mode search** and other keyboard-only text navigation.
- **Sharing a session** between several terminals or people.

## Install

Download a release from the [Releases](https://github.com/mrmoss/rmux/releases) page:

- **Ubuntu / Debian:** `sudo apt install ./rmux_<version>_amd64.deb` (or `arm64`)
- **Other Linux:** unpack `rmux-<version>-linux-<cpu>.tar.gz` and put `rmux` somewhere on your `PATH`, such as `~/.local/bin`
- **macOS:** unpack `rmux-<version>-macos-universal.tar.gz` (Apple Silicon and Intel). The binary isn't signed by Apple, so allow it once with `xattr -d com.apple.quarantine rmux`

Check downloads against `SHA256SUMS`, or verify where they were built with `gh attestation verify FILE --repo mrmoss/rmux`.

### From source

Requires a Rust toolchain with Cargo.

```bash
cargo build --release
./target/release/rmux
```

For a fully static Linux binary: `cargo build --release --target x86_64-unknown-linux-musl`.

## Usage

```bash
rmux [options]
```

Options:

- `-s, --shell <SHELL>`: shell to run in each pane (overrides the `shell` setting)
- `-n, --no-instructions`: hide the footer
- `-d, --debug`: show the last key event in the footer
- `--min-width <N>`: minimum pane width (overrides `min_pane_width`)
- `--min-height <N>`: minimum pane height (overrides `min_pane_height`)
- `-v, --version`: show the version

### Settings

rmux keeps its settings in `~/.config/rmux/rmux.conf` (or `$XDG_CONFIG_HOME/rmux/rmux.conf`), on Linux and macOS. The first time it runs it creates the file with every setting at its default and a comment explaining each one, so you only need to change a value and restart rmux. Command-line options override the file.

| Setting | Default | What it does |
|---|---|---|
| `shell` | (empty) | Program to run in each pane; empty means `$SHELL`, or `/bin/bash` |
| `footer` | `on` | The two lines of key help at the bottom |
| `mouse` | `on` | `off` leaves the mouse to your terminal (its own scrolling and selection) |
| `scrollback_lines` | `10000` | Lines of history each pane keeps |
| `scrollback_mb` | `32` | Most memory each pane's history may use; very wide panes keep fewer lines |
| `scroll_lines` | `3` | Lines per notch of the scroll wheel |
| `min_pane_width` | `19` | Smallest pane width, in columns |
| `min_pane_height` | `10` | Smallest pane height, in rows |
| `osc52` | `on` | Also copy through the terminal with OSC 52 (works over SSH) |
| `clipboard_tools` | `on` | If the system clipboard can't be set, try `wl-copy`, `xclip` or `xsel` from your `PATH` |
| `status_seconds` | `2` | How long "Copied" / "Pasted" stays on the pane border |
| `debug` | `off` | Show the last key pressed in the footer |

A mistake in the file (an unknown setting, or `mouse = maybe`) is reported when rmux starts, and the default is used instead.

### Keys

| Key | Action |
|---|---|
| `Ctrl+V` | Split side by side |
| `Ctrl+H` | Split top and bottom |
| `Ctrl+Space` | Zoom the active pane (toggle) |
| `Ctrl+B` | Broadcast mode: type into every pane (toggle) |
| `Ctrl+Arrow` | Move to the neighbouring pane |
| `Ctrl+Shift+Arrow` | Resize the active pane |
| `Alt+Shift+Arrow` | Swap with the neighbouring pane |
| `Ctrl+Shift+C` | Copy the highlighted text |

### Mouse

| Action | Result |
|---|---|
| Scroll wheel | Scroll the pane under the pointer |
| Click | Make that pane active |
| Drag inside a pane | Highlight text |
| `Ctrl` + drag | Highlight a rectangle |
| Drag a pane's top border | Move it; drop it on another pane to swap |
| Drag a left, right or bottom border | Resize |
| `Shift` + drag (Linux), `Option`/`Fn` + drag (macOS) | Use the terminal's own selection instead |

### Terminal notes

- Some terminals keep `Ctrl+Shift+Arrow` for their own split panes (Terminator does, as `resize_up`/`down`/`left`/`right`). Unbind them in the terminal's settings so the keys reach rmux.
- Terminals send `Ctrl+C` and `Ctrl+Shift+C` as the same key, which is why `Ctrl+C` copies while text is highlighted. With nothing highlighted, it interrupts as usual.
- macOS Terminal.app turns `Ctrl` + click into a right-click, so block selection needs a terminal such as iTerm2, kitty or Ghostty there.

## How it works

Each pane owns a pseudo-terminal running its own shell. rmux keeps the raw output of each pane and feeds it through a terminal emulator ([vt100](https://crates.io/crates/vt100)), so a pane can be redrawn at any size: when you resize, zoom or swap panes, its screen is rebuilt from that history. rmux started as a Rust port of a Python multiplexer, `mmux`, and keeps the same design.

Programs in panes can't reach your real terminal: rmux only draws the text they print, so escape sequences that would set your clipboard, change the window title, ask the terminal to type a reply, or hide a link are dropped, and so are the invisible characters that reverse the direction of text.

When a pane's shell exits, or you quit rmux, the shell is hung up (`SIGHUP`, then killed if it doesn't exit), like closing a terminal window; the shell passes the hangup on to its jobs. Programs started with `nohup`, `disown` or `setsid` keep running, as they would after closing a terminal.

## Releases

Every push builds and tests rmux on Linux (x86_64 and aarch64) and macOS (`.github/workflows/build.yml`). `cargo test` runs unit tests and end-to-end tests that start the real rmux in a pseudo-terminal (`tests/pty.rs`): hostile escape sequences, a 1 MB paste into a busy pane, about 2 MB of random bytes, a failed start, and the settings file. `./package.sh` makes the same release downloads in `dist/` locally.

To make a release:

1. bump `version` in `Cargo.toml` (`rmux --version` reads it from there) and commit it
2. `git tag v<version> && git push --tags`
3. wait for `.github/workflows/release.yml`, look over the draft under "Releases", then publish it

Dependencies are checked against the RustSec advisory database weekly (`.github/workflows/audit.yml`), and Dependabot proposes updates.

---

Parts of rmux were written with AI assistance, and it is lightly tested.
