//! tmux-godspeed-whip — inject keep-going godspeed into agent panes.
//! Pure Rust. Shells out to `tmux` only. No Python.

use clap::Parser;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DEFAULT_INTERVAL_SECS: u64 = 119;
const DEFAULT_SESSION: &str = "Work";
const MSG: &str = "keep going | godspeed — do not idle or wait for me. \
Continue the active mission: next concrete step now. \
If blocked, unblock or document the blocker and take the next viable action. \
Local-first; ship when ready. | godspeed";

#[derive(Parser, Debug)]
#[command(
    name = "tmux-godspeed-whip",
    about = "Inject keep-going godspeed into tmux agent panes (Rust)",
    version
)]
struct Args {
    /// Seconds between loops (ignored with --once)
    #[arg(long, default_value_t = DEFAULT_INTERVAL_SECS)]
    interval: u64,

    /// Run one cycle and exit
    #[arg(long)]
    once: bool,

    /// tmux session name
    #[arg(long, default_value = DEFAULT_SESSION)]
    session: String,
}

fn log_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".local/state/tmux-godspeed-whip.log")
}

fn stamp() -> String {
    if let Ok(out) = Command::new("date")
        .args(["+%Y-%m-%d %H:%M:%S"])
        .output()
    {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout).trim().to_string();
        }
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{secs}")
}

fn log_line(line: &str) {
    let text = format!("[{}] {line}\n", stamp());
    print!("{text}");
    let _ = std::io::stdout().flush();
    let path = log_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = f.write_all(text.as_bytes());
    }
}

/// Run `tmux` with soft timeout via coreutils `timeout` when present.
fn tmux_run(args: &[&str], timeout_secs: u64) -> (i32, String, String) {
    let use_timeout = Command::new("timeout")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    let output = if use_timeout {
        Command::new("timeout")
            .arg(format!("{timeout_secs}s"))
            .arg("tmux")
            .args(args)
            .output()
    } else {
        Command::new("tmux").args(args).output()
    };

    match output {
        Ok(o) => {
            let code = o.status.code().unwrap_or(if o.status.success() { 0 } else { 1 });
            (
                code,
                String::from_utf8_lossy(&o.stdout).into_owned(),
                String::from_utf8_lossy(&o.stderr).into_owned(),
            )
        }
        Err(e) => {
            log_line(&format!("tmux run failed: {e}"));
            (127, String::new(), e.to_string())
        }
    }
}

fn list_windows(session: &str) -> Vec<(String, String)> {
    let (code, stdout, _) = tmux_run(
        &[
            "list-windows",
            "-t",
            session,
            "-F",
            "#{window_index}:#{window_name}",
        ],
        8,
    );
    if code != 0 {
        return vec![];
    }
    let mut out = Vec::new();
    for line in stdout.lines() {
        if let Some((idx, name)) = line.split_once(':') {
            out.push((idx.to_string(), name.to_string()));
        }
    }
    out
}

fn skip_window(name: &str) -> bool {
    name == "shell" || name.starts_with("shell")
}

fn whip(session: &str, idx: &str, name: &str) {
    let target = format!("{session}:{idx}");
    let (c1, _, _) = tmux_run(&["send-keys", "-t", &target, "C-u"], 5);
    let (c2, _, _) = tmux_run(&["send-keys", "-t", &target, "-l", MSG], 10);
    let (c3, _, _) = tmux_run(&["send-keys", "-t", &target, "Enter"], 5);
    if c1 != 0 || c2 != 0 || c3 != 0 {
        log_line(&format!(
            "FAIL {target} ({name}): send-keys codes {c1}/{c2}/{c3}"
        ));
    } else {
        log_line(&format!("whipped {target} ({name})"));
    }
}

fn once(session: &str) -> usize {
    let wins = list_windows(session);
    if wins.is_empty() {
        log_line(&format!("no session {session} or no windows"));
        return 0;
    }
    let mut n = 0usize;
    for (idx, name) in wins {
        if skip_window(&name) {
            log_line(&format!("skip {session}:{idx} ({name})"));
            continue;
        }
        whip(session, &idx, &name);
        n += 1;
    }
    log_line(&format!("cycle done — whipped {n} panes"));
    n
}

fn main() -> ExitCode {
    let args = Args::parse();
    let session = args.session;

    if args.once {
        once(&session);
        return ExitCode::SUCCESS;
    }

    log_line(&format!(
        "start whip loop interval={}s session={session} skip=[shell*] (rust)",
        args.interval
    ));
    loop {
        once(&session);
        thread::sleep(Duration::from_secs(args.interval.max(1)));
    }
}
