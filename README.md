# tmux-godspeed-whip

Rust replacement for `tmux-godspeed-whip.py`. Injects a keep-going godspeed line into non-shell windows of a tmux session.

**No Python.** Shells out to `tmux` only.

## Install

```bash
cargo install --path . --root "$HOME/.local" --force
# binary: ~/.local/bin/tmux-godspeed-whip
```

## Usage

```bash
tmux-godspeed-whip --once                  # one cycle on session Work
tmux-godspeed-whip --session Work --once
tmux-godspeed-whip --interval 119          # loop (default 119s)
```

Skips windows named `shell` or starting with `shell`.

Log: `~/.local/state/tmux-godspeed-whip.log`

## Why

Host language lock: agents and host tooling prefer Rust. The old `.py` whip is retired so a system Python nuke cannot kill godspeed keep-alive.
