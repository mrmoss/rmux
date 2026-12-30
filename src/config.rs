//! ~/.config/rmux/rmux.conf: one simple `key = value` file. rmux writes it with every
//! setting at its default the first time it runs; edit it in any text editor and
//! restart rmux. Command-line options override it.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

pub struct Key {
    pub name: &'static str,
    pub default: &'static str,
    pub help: &'static str,
}

pub const KEYS: &[Key] = &[
    Key { name: "shell", default: "", help: "program to run in each pane; empty = $SHELL, or /bin/bash  (-s)" },
    Key { name: "footer", default: "on", help: "on | off  (the two lines of key help at the bottom; -n turns it off)" },
    Key { name: "mouse", default: "on", help: "on | off  (off leaves the mouse to your terminal: its own scrolling and selection)" },
    Key { name: "scrollback_lines", default: "10000", help: "lines of history each pane keeps for the scroll wheel" },
    Key { name: "scrollback_mb", default: "32", help: "most memory, in MB, each pane's history may use; very wide panes keep fewer lines" },
    Key { name: "scroll_lines", default: "3", help: "lines scrolled per notch of the scroll wheel" },
    Key { name: "min_pane_width", default: "19", help: "smallest pane width, in columns  (--min-width)" },
    Key { name: "min_pane_height", default: "10", help: "smallest pane height, in rows  (--min-height)" },
    Key { name: "osc52", default: "on", help: "on | off  (also copy through the terminal with OSC 52, which works over SSH)" },
    Key { name: "clipboard_tools", default: "on", help: "on | off  (if the system clipboard can't be set, try wl-copy, xclip or xsel from your PATH)" },
    Key { name: "status_seconds", default: "2", help: "how long \"Copied\" / \"Pasted\" stays on the pane border" },
    Key { name: "debug", default: "off", help: "on | off  (show the last key pressed in the footer; -d)" },
];

/// $XDG_CONFIG_HOME, else ~/.config (on macOS too). None with no usable home folder.
fn config_home() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|h| h.join(".config"))
        })
}

pub fn path() -> Option<PathBuf> {
    config_home().map(|d| d.join("rmux").join("rmux.conf"))
}

pub struct Config {
    values: BTreeMap<String, String>,
    /// Problems found while reading, to show the user.
    pub warnings: Vec<String>,
}

impl Config {
    /// Read the settings file, writing it with the defaults first if it doesn't exist.
    pub fn load() -> Config {
        let mut cfg = Config { values: BTreeMap::new(), warnings: Vec::new() };
        let Some(path) = path() else { return cfg; };
        if !path.exists() {
            if let Err(e) = write_defaults(&path) {
                cfg.warnings.push(format!("could not create {}: {e}", path.display()));
            }
            return cfg;
        }
        match fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text, &path.display().to_string()),
            Err(e) => {
                cfg.warnings.push(format!("could not read {}: {e}", path.display()));
                cfg
            }
        }
    }

    /// Parse the text of a settings file; `name` labels the warnings.
    pub fn parse(text: &str, name: &str) -> Config {
        let mut cfg = Config { values: BTreeMap::new(), warnings: Vec::new() };
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            match line.split_once('=') {
                Some((k, v)) if KEYS.iter().any(|x| x.name == k.trim()) => {
                    cfg.values.insert(k.trim().to_string(), v.trim().to_string());
                }
                Some((k, _)) => cfg.warnings.push(format!("{}:{}: unknown setting '{}'", name, n + 1, k.trim())),
                None => cfg.warnings.push(format!("{}:{}: expected 'name = value'", name, n + 1)),
            }
        }
        cfg
    }

    fn default_of(key: &str) -> &'static str {
        KEYS.iter().find(|k| k.name == key).map(|k| k.default).unwrap_or("")
    }

    pub fn get(&self, key: &str) -> String {
        self.values.get(key).cloned().unwrap_or_else(|| Self::default_of(key).to_string())
    }

    pub fn on(&mut self, key: &str) -> bool {
        match self.get(key).to_lowercase().as_str() {
            "on" | "true" | "yes" | "1" => true,
            "off" | "false" | "no" | "0" => false,
            other => {
                self.warnings.push(format!("{key} = {other}: expected on or off; using {}", Self::default_of(key)));
                Self::default_of(key) == "on"
            }
        }
    }

    pub fn num(&mut self, key: &str) -> usize {
        let v = self.get(key);
        v.parse().unwrap_or_else(|_| {
            self.warnings.push(format!("{key} = {v}: expected a whole number; using {}", Self::default_of(key)));
            Self::default_of(key).parse().unwrap_or(0)
        })
    }
}

/// The file rmux writes on first run: every setting at its default, each with its help.
pub fn defaults_text() -> String {
    let mut out = String::from("# rmux settings: edit, then restart rmux. Command-line options override these.\n\n");
    for k in KEYS {
        out.push_str(&format!("# {}\n{} = {}\n\n", k.help, k.name, k.default));
    }
    out
}

fn write_defaults(path: &std::path::Path) -> std::io::Result<()> {
    let out = defaults_text();
    if let Some(dir) = path.parent() { fs::create_dir_all(dir)?; }
    // Write to a temp file and rename, so a half-written file is never left behind.
    let tmp = path.with_extension("conf.tmp");
    fs::write(&tmp, out)?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_file_lists_every_setting_and_parses_cleanly() {
        let text = defaults_text();
        let mut cfg = Config::parse(&text, "defaults");
        assert!(cfg.warnings.is_empty(), "{:?}", cfg.warnings);
        for k in KEYS {
            assert!(text.contains(&format!("\n{} = {}\n", k.name, k.default)), "{} missing", k.name);
            assert!(text.contains(k.help), "{} help missing", k.name);
        }
        assert!(cfg.on("mouse"));
        assert_eq!(cfg.num("scrollback_lines"), 10_000);
    }

    #[test]
    fn values_comments_and_spacing() {
        let mut cfg = Config::parse("# comment\n\n  mouse=off  \nscroll_lines =  7\nshell = /bin/zsh -l\n", "t");
        assert!(cfg.warnings.is_empty(), "{:?}", cfg.warnings);
        assert!(!cfg.on("mouse"));
        assert_eq!(cfg.num("scroll_lines"), 7);
        assert_eq!(cfg.get("shell"), "/bin/zsh -l");
        assert_eq!(cfg.get("footer"), "on", "unset keys use their default");
    }

    #[test]
    fn mistakes_warn_and_fall_back_to_defaults() {
        let mut cfg = Config::parse("colour = red\njunk\nmouse = maybe\nscroll_lines = lots\n", "t");
        assert!(cfg.on("mouse"), "bad on/off uses the default");
        assert_eq!(cfg.num("scroll_lines"), 3, "bad number uses the default");
        let w = cfg.warnings.join("\n");
        assert!(w.contains("t:1: unknown setting 'colour'"), "{w}");
        assert!(w.contains("t:2: expected 'name = value'"), "{w}");
        assert!(w.contains("mouse = maybe"), "{w}");
        assert!(w.contains("scroll_lines = lots"), "{w}");
    }
}
