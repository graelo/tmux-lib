# `tmux-lib`

[![crate](https://img.shields.io/crates/v/tmux-lib.svg)](https://crates.io/crates/tmux-lib)
[![documentation](https://docs.rs/tmux-lib/badge.svg)](https://docs.rs/tmux-lib)
[![minimum rustc 1.95](https://img.shields.io/badge/rustc-1.95+-red.svg)](https://rust-lang.github.io/rfcs/2495-min-rust-version.html)
[![build status](https://github.com/graelo/tmux-lib/actions/workflows/ci-essentials.yml/badge.svg)](https://github.com/graelo/tmux-lib/actions)

Read or manipulate tmux.

## Compatibility

| `tmux-lib`          | tmux   | Rust   |
| ------------------- | ------ | ------ |
| 0.8                 | 3.8+   | 1.95+  |
| 0.7                 | 3.4+   | 1.95+  |

Install the latest published release:

```toml
[dependencies]
tmux-lib = "0.8"
```

## Getting started

Every operation hangs off a `Tmux` handle, which owns how the crate reaches
tmux:

```rust
use tmux_lib::{Result, Tmux};

fn main() -> Result<()> {
    // The default server. `Tmux::spawning_on(Server::socket_name("work"))`
    // talks to `tmux -L work` instead.
    let tmux = Tmux::spawning();

    for session in tmux.available_sessions()? {
        println!("{} in {}", session.name, session.dirpath.display());
    }

    for pane in tmux.available_panes()? {
        let contents = tmux.capture_pane(&pane.id)?;
        println!("{} running {}: {} bytes", pane.id, pane.command,
                 contents.len());
    }

    Ok(())
}
```

The handle is `Send + Sync + Clone`. Clones share the same control connection.
Its methods block; from an async caller, bridge with your runtime's blocking
helper, such as `smol::unblock(move || tmux.available_panes())`.

## Migrating from 0.7

Import resources and their IDs from `tmux_lib::state`. For example, replace
`tmux_lib::{pane::Pane, pane_id::PaneId}` with
`tmux_lib::state::pane::{Pane, PaneId}`. The same grouping applies to
`state::session` and `state::window`; `Client` lives in `state::client`.
`Tmux`, `Server`, and `Result` are still at the crate root.

Creation methods take the values they use, not snapshots:

| 0.7 call                                     | New call                                                       |
| -------------------------------------------- | -------------------------------------------------------------- |
| `new_session(&session, &window, &pane, cmd)` | `new_session(&session.name, &window.name, &pane.dirpath, cmd)` |
| `new_window(&session, &window, &pane, cmd)`  | `new_window(&session.id, &window.name, &pane.dirpath, cmd)`    |
| `new_pane(&pane, cmd, &window.id)`           | `new_pane(&window.id, &pane.dirpath, cmd)`                     |

To create a window from scratch, pass a name such as `"logs"` and a
directory such as `Path::new("/tmp")` directly. The same IDs are returned
as before.

Use `window.pane_ids()?` to propagate a layout parse error. Replace direct
`PaneId` construction with `"%3".parse::<PaneId>()?` and field access with
`id.as_str()`.

## Choosing a transport

`Tmux::spawning()` forks a `tmux` client per command. It costs nothing to
construct, cannot fail, attaches no client, and needs no session to exist.

`Tmux::control()` keeps one `tmux -C` client attached. A command on that
connection costs a round trip on an open pipe rather than starting a new
process. It pays for itself over many commands, and it needs a
session to attach to:

```rust
use tmux_lib::Tmux;

// There is no constructor that falls back on your behalf: which transport you
// ended up with changes what the handle costs, so write it where it shows.
let tmux = Tmux::control().unwrap_or_else(|_| Tmux::spawning());
```

A control handle is not a different API. Every operation exists on both, and
the ones a control connection cannot carry fork a client themselves: anything
creating a pane, window or session, anything about the calling client, and
killing a session. Captures do travel the connection, so captures from several
threads take turns on it. Two consequences are worth knowing:

- an attached control client is visible. It bumps `#{session_attached}` and
  fires the `client-attached` and `client-detached` hooks. Call
  `Tmux::disconnect` to release it;

- while any control client is attached — this crate's, or another tool's —
  tmux resolves "the current client" to it for a caller that is not itself
  inside a tmux client. `current_client` and `current_client_name` report no
  client in that case rather than naming it. If you need the calling client
  and a control handle, ask for the client first, on a spawning handle, and
  attach afterwards:

    ```rust
    let client = Tmux::spawning().current_client()?;
    let tmux = Tmux::control().unwrap_or_else(|_| Tmux::spawning());
    ```

    This keeps your own connection out of the answer. It cannot keep out
    another tool's.

## Caveats

- This is a beta version

## Development

See [Architecture](ARCHITECTURE.md) for the command path, reply formats, and
where they live in the source.

For local verification, read the [`Makefile`](Makefile) for the canonical task
definitions, or run `make help` to list them: run `make check` before pushing
and `make check-all` before opening a pull request.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
