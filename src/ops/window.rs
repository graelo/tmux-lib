//! Window-level operations.

use std::path::Path;

use nom::{Parser, character::complete::char, combinator::all_consuming};

use crate::{
    Result,
    error::{Error, map_add_intent, map_byte_parse_error},
    state::{
        pane::{PaneId, parse_pane_id},
        session::SessionId,
        window::{Window, WindowId, parse_window_id},
    },
    tmux::Tmux,
    wire::{
        decode_all,
        formats::{
            NEW_WINDOW_FORMAT, NEW_WINDOW_INTENT, WINDOW_FIELDS, WINDOW_FORMAT, WINDOW_INTENT,
        },
    },
};

impl Tmux {
    /// Return every `Window` from every session.
    pub fn available_windows(&self) -> Result<Vec<Window>> {
        let output = self
            .run(&["list-windows", "-a", "-F", WINDOW_FORMAT.as_str()])?
            .output("list-windows")?;
        decode_all(&output, WINDOW_FIELDS, Window::decode)
            .map_err(|e| map_byte_parse_error("Window", WINDOW_INTENT.as_str(), e))
    }

    /// Create a named window and return its ID and the ID of its first pane.
    ///
    /// Start the pane in `cwd` (which must be valid UTF-8). If `command`
    /// is `None`, use tmux's default command.
    pub fn new_window(
        &self,
        session_id: &SessionId,
        name: &str,
        cwd: &Path,
        command: Option<&str>,
    ) -> Result<(WindowId, PaneId)> {
        let dirpath = cwd.to_str().ok_or(Error::TmuxConfig(
            "pane working directory is not valid UTF-8",
        ))?;

        let mut args = vec![
            "new-window",
            "-d",
            "-c",
            dirpath,
            "-n",
            name,
            "-t",
            session_id.as_str(),
            "-P",
            "-F",
            NEW_WINDOW_FORMAT,
        ];
        if let Some(command) = command {
            args.push(command);
        }

        // Forks a client: the window name and the working directory are not
        // this crate's to vouch for, and the control connection takes one
        // command per line.
        //
        // The reply is checked before parsing, so that a failing tmux does
        // not surface as a confusing parse error over whatever it printed.
        let output = self.run_spawned(&args)?.output("new-window")?;

        let buffer = String::from_utf8(output)?;
        let buffer = buffer.trim_end();

        let (_, (new_window_id, _, new_pane_id)) =
            all_consuming((parse_window_id, char(':'), parse_pane_id))
                .parse(buffer)
                .map_err(|e| map_add_intent("new-window", NEW_WINDOW_INTENT, e))?;

        Ok((new_window_id, new_pane_id))
    }

    /// Apply `layout` to the window with `window_id`.
    pub fn set_layout(&self, layout: &str, window_id: &WindowId) -> Result<()> {
        self.run(&["select-layout", "-t", window_id.as_str(), layout])?
            .no_output("select-layout")
    }

    /// Select (make active) the window with `window_id`.
    pub fn select_window(&self, window_id: &WindowId) -> Result<()> {
        self.run(&["select-window", "-t", window_id.as_str()])?
            .no_output("select-window")
    }
}
