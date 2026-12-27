# rmux

**A lightweight, no-setup alternative to tmux.** rmux splits one terminal window into panes, each running its own shell. It's one small binary for Linux and macOS, it works with the mouse out of the box, and every shortcut is a single key combination: no prefix key, no config file, nothing to learn before you can use it.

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
| Configuration | None needed | `~/.tmux.conf` |
| On-screen help | Footer lists every shortcut | `Ctrl+B ?` |

### Improvements in this version

- **Per-pane scrollback:** the wheel scrolls only the pane under the pointer, through 10,000 lines of history. In full-screen programs (`less`, `vim`, `htop`) it sends arrow keys instead, as a normal terminal does. Any key jumps back to live output.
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
- **Scripting and configuration:** tmux can be driven from scripts, rebound, themed and extended with plugins.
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

- `-s, --shell <SHELL>`: shell to run in each pane; defaults to `$SHELL` or `/bin/bash`
- `-n, --no-instructions`: hide the footer
- `-d, --debug`: show the last key event in the footer
- `--min-width <N>`: minimum pane width, default `19`
- `--min-height <N>`: minimum pane height, default `10`
- `-v, --version`: show the version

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

## Releases

Every push builds and tests rmux on Linux (x86_64 and aarch64) and macOS (`.github/workflows/build.yml`). `./package.sh` makes the same release downloads in `dist/` locally.

To make a release:

1. bump `version` in `Cargo.toml` (`rmux --version` reads it from there) and commit it
2. `git tag v<version> && git push --tags`
3. wait for `.github/workflows/release.yml`, look over the draft under "Releases", then publish it

Dependencies are checked against the RustSec advisory database weekly (`.github/workflows/audit.yml`), and Dependabot proposes updates.

---

Parts of rmux were written with AI assistance, and it is lightly tested.
