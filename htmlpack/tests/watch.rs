// standard
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

// The debouncer waits 500 ms; the deadline leaves room for a loaded CI host.
const DEADLINE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(50);

struct Watcher {
    child: Child,
    stderr: Arc<Mutex<String>>,
}

impl Drop for Watcher {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start_watch(dir: &Path) -> Watcher {
    fs::write(dir.join("config.yaml"), "pack:\n  css:\n    - ./style.css\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_histos"))
        .args(["config.yaml", "--output", "out.html", "--watch"])
        .current_dir(dir)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&stderr);
    let mut pipe = child.stderr.take().unwrap();
    thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok(n) = pipe.read(&mut buf) {
            if n == 0 {
                break;
            }
            sink.lock().unwrap().push_str(&String::from_utf8_lossy(&buf[..n]));
        }
    });
    Watcher { child, stderr }
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < DEADLINE, "timed out waiting for {what}");
        thread::sleep(POLL);
    }
}

fn output_contains(path: &PathBuf, needle: &str) -> bool {
    fs::read_to_string(path).is_ok_and(|html| html.contains(needle))
}

#[test]
fn watch_rebuilds_after_watched_file_changes() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.html");
    fs::write(dir.path().join("style.css"), "body { color: red; }").unwrap();
    let mut watcher = start_watch(dir.path());

    wait_until("first build", || output_contains(&out, "color: red"));
    fs::write(dir.path().join("style.css"), "body { color: blue; }").unwrap();
    wait_until("rebuild", || output_contains(&out, "color: blue"));

    assert!(watcher.child.try_wait().unwrap().is_none(), "watch process exited");
}

#[test]
fn watch_survives_failed_rebuild() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.html");
    fs::write(dir.path().join("style.css"), "body { color: red; }").unwrap();
    let mut watcher = start_watch(dir.path());

    wait_until("first build", || output_contains(&out, "color: red"));
    fs::remove_file(dir.path().join("style.css")).unwrap();
    let stderr = Arc::clone(&watcher.stderr);
    wait_until("rebuild failure", || stderr.lock().unwrap().contains("rebuild failed"));

    assert!(watcher.child.try_wait().unwrap().is_none(), "watch process exited");
}
