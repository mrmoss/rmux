//! End-to-end tests: run the real rmux binary in a pseudo-terminal, like a terminal window would,
//! and check what it draws. Each test uses its own settings folder, so your own isn't touched.
#![cfg(unix)]

use portable_pty::{native_pty_system, Child, CommandBuilder, PtySize};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Rmux {
    child: Box<dyn Child + Send + Sync>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    screen: Arc<Mutex<Vec<u8>>>,
    _dir: TempDir,
}

/// A scratch folder, deleted afterwards.
struct TempDir(PathBuf);
impl TempDir {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("rmux-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("rmux")).unwrap();
        TempDir(p)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

impl Rmux {
    /// Start rmux at 100x24 with `settings` as its rmux.conf (None: no file yet) and `args`.
    fn start(name: &str, settings: Option<&str>, args: &[&str]) -> Rmux {
        let dir = TempDir::new(name);
        if let Some(s) = settings {
            std::fs::write(dir.0.join("rmux/rmux.conf"), s).unwrap();
        }
        let pair = native_pty_system()
            .openpty(PtySize { rows: 24, cols: 100, pixel_width: 0, pixel_height: 0 })
            .unwrap();
        let mut cmd = CommandBuilder::new(env!("CARGO_BIN_EXE_rmux"));
        cmd.args(args);
        cmd.env("XDG_CONFIG_HOME", &dir.0);
        cmd.env("TERM", "xterm-256color");
        let child = pair.slave.spawn_command(cmd).unwrap();
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().unwrap();
        let writer = Arc::new(Mutex::new(pair.master.take_writer().unwrap()));
        let screen = Arc::new(Mutex::new(Vec::new()));
        let s = screen.clone();
        std::thread::spawn(move || {
            let _master = pair.master; // keep the terminal open while reading
            let mut buf = [0u8; 65536];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 { break; }
                s.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        Rmux { child, writer, screen, _dir: dir }
    }

    fn settings_dir(&self) -> PathBuf { self._dir.0.join("rmux") }

    fn send(&self, bytes: &[u8]) {
        let w = self.writer.clone();
        let bytes = bytes.to_vec();
        // From a thread: a big write blocks until rmux has read it.
        std::thread::spawn(move || { let mut w = w.lock().unwrap(); let _ = w.write_all(&bytes); let _ = w.flush(); });
    }

    fn output(&self) -> Vec<u8> { self.screen.lock().unwrap().clone() }

    fn saw(&self, needle: &[u8]) -> bool { self.output().windows(needle.len()).any(|w| w == needle) }

    fn wait_for(&self, needle: &[u8], secs: u64) -> bool {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if self.saw(needle) { return true; }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    /// Wait for rmux to exit on its own; its exit code.
    fn wait_exit(&mut self, secs: u64) -> Option<u32> {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if let Ok(Some(status)) = self.child.try_wait() { return Some(status.exit_code()); }
            std::thread::sleep(Duration::from_millis(50));
        }
        None
    }

    fn running(&mut self) -> bool { matches!(self.child.try_wait(), Ok(None)) }
}

impl Drop for Rmux {
    fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); }
}

/// A shell script for a pane to run (rmux runs the `shell` setting with no arguments).
fn script(dir: &std::path::Path, body: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let p = dir.join("pane.sh");
    std::fs::write(&p, format!("#!/bin/sh\n{body}\nexec sleep 60\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p.display().to_string()
}

#[test]
fn draws_a_pane_and_the_footer() {
    let r = Rmux::start("draws", Some("shell = /bin/cat\n"), &[]);
    assert!(r.wait_for(b"PID:", 10), "pane title never drawn");
    assert!(r.wait_for(b"Split V", 10), "footer never drawn");
}

#[test]
fn hostile_escape_sequences_do_not_reach_the_real_terminal() {
    let dir = TempDir::new("hostile-script");
    let pane = script(&dir.0, concat!(
        r"printf 'SAFE-MARKER'",
        r"printf '\033]52;c;ZXZpbA==\007'",             // OSC 52: set the clipboard
        r"printf '\033]52;c;?\007'",                    // OSC 52: read the clipboard back
        r"printf '\033]0;pwned-title\007'",             // window title
        r"printf '\033[21t\033[14t\033[6n\033[c'",      // reports that would type into the input
        r"printf '\033P+q544e\033\\'",                  // DCS query
        r"printf '\033]8;;http://evil.example\033\\link\033]8;;\033\\'", // hidden hyperlink
        r"printf '\342\200\256evil\342\200\254'",       // U+202E right-to-left override
    ).replace("printf '", "\nprintf '").as_str());
    let r = Rmux::start("hostile", Some(&format!("shell = {pane}\n")), &[]);
    assert!(r.wait_for(b"SAFE-MARKER", 10), "pane output never drawn");
    std::thread::sleep(Duration::from_millis(500));
    for (what, seq) in [
        ("OSC 52 set", &b"\x1b]52;c;ZXZp"[..]),
        ("OSC 52 query", b"\x1b]52;c;?"),
        ("window title", b"pwned-title"),
        ("title report", b"\x1b[21t"),
        ("size report", b"\x1b[14t"),
        ("cursor report", b"\x1b[6n"),
        ("DCS query", b"\x1bP+q"),
        ("hyperlink", b"evil.example"),
        ("RTL override", "\u{202E}".as_bytes()),
    ] {
        assert!(!r.saw(seq), "{what} passed through to the real terminal");
    }
    assert!(r.saw(b"evil"), "the visible text itself is still drawn");
}

#[test]
fn a_huge_paste_into_a_busy_pane_does_not_freeze_rmux() {
    let r = Rmux::start("paste", Some("shell = /bin/cat\n"), &[]);
    assert!(r.wait_for(b"PID:", 10));
    let mut paste = b"\x1b[200~".to_vec();
    for _ in 0..12_500 { paste.extend_from_slice(&[b'a'; 79]); paste.push(b'\n'); }
    paste.extend_from_slice(b"\x1b[201~");
    r.send(&paste); // 1 MB
    std::thread::sleep(Duration::from_millis(500));
    r.send(b"TYPED-AFTER-PASTE\r");
    assert!(r.wait_for(b"TYPED-AFTER-PASTE", 30), "rmux stopped responding after a 1 MB paste");
    assert!(r.wait_for(b"Pasted 1000000 chars", 10), "no Pasted status");
}

#[test]
fn floods_of_output_and_random_bytes_do_not_crash_rmux() {
    // A crude fuzz test: about 2 MB of pseudo-random bytes, heavy on escape characters and
    // sequence starters, then a marker. rmux must survive and still draw the marker.
    let dir = TempDir::new("fuzz-script");
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let alphabet: &[u8] = b"\x1b\x1b\x1b[[]]P\\;:?0123456789mHJKhlr\x07\x08\x09\x0a\x0d\x00\x7f\x9b\x9d\xc3\xa9\xe2\x80\xae\xf0\x9f\x98\x80 abcXYZ";
    let mut data = Vec::with_capacity(2 << 20);
    while data.len() < 2 << 20 {
        state ^= state << 13; state ^= state >> 7; state ^= state << 17; // xorshift, fixed seed
        data.push(alphabet[(state % alphabet.len() as u64) as usize]);
    }
    let file = dir.0.join("noise.bin");
    std::fs::write(&file, &data).unwrap();
    // reset the terminal state the noise left behind, then print the marker
    let pane = script(&dir.0, &format!("cat '{}'\nprintf '\\033c\\033[0m\\nFUZZ-SURVIVED'", file.display()));
    let mut r = Rmux::start("fuzz", Some(&format!("shell = {pane}\n")), &[]);
    assert!(r.wait_for(b"FUZZ-SURVIVED", 60), "marker never drawn after the noise");
    assert!(r.running(), "rmux exited");
}

#[test]
fn a_failed_start_restores_the_terminal() {
    let mut r = Rmux::start("badshell", Some("shell = /nonexistent/zhs\n"), &[]);
    let code = r.wait_exit(10).expect("rmux did not exit");
    assert_ne!(code, 0);
    let out = r.output();
    let after = |seq: &[u8]| out.windows(seq.len()).rposition(|w| w == seq);
    let entered = after(b"\x1b[?1049h").expect("never entered the alternate screen");
    assert!(after(b"\x1b[?1049l").is_some_and(|left| left > entered), "alternate screen not left");
    assert!(r.saw(b"\x1b[?1000l"), "mouse capture not turned off");
    assert!(r.wait_for(b"failed to initialize rmux", 5), "no error message");
}

#[test]
fn first_run_writes_the_settings_file_and_settings_apply() {
    let r = Rmux::start("firstrun", None, &["-s", "/bin/cat"]);
    assert!(r.wait_for(b"PID:", 10));
    let conf = std::fs::read_to_string(r.settings_dir().join("rmux.conf")).expect("rmux.conf not written");
    assert!(conf.contains("mouse = on") && conf.contains("scrollback_mb = 32"), "{conf}");
    drop(r);

    let r = Rmux::start("settings", Some("shell = /bin/cat\nfooter = off\nmouse = off\n"), &[]);
    assert!(r.wait_for(b"PID:", 10));
    std::thread::sleep(Duration::from_millis(500));
    assert!(!r.saw(b"Split V"), "footer = off ignored");
    assert!(!r.saw(b"\x1b[?1000h"), "mouse = off ignored");
}
