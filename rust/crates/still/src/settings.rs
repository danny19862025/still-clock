//! Starts and talks to the Settings process. It exists only while a Settings or About window is open.
use crate::{app::{Command, Sender}, ipc::{self, State, ToClock, ToSettings}, platform};
use std::{io::BufReader, process::{Child, ChildStdin, Stdio}};

pub struct SettingsProcess { child: Child, input: ChildStdin, last: Option<State> }

impl SettingsProcess {
    pub fn start(sender: Sender) -> Option<Self> {
        let mut child = std::process::Command::new(platform::executable()).arg("--settings-ui").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
        let (input, output) = (child.stdin.take()?, child.stdout.take()?);
        let id = child.id();
        crate::small_thread("settings", move || {
            ipc::receive(BufReader::new(output), |m: ToClock| sender.send(Command::FromSettings(m)));
            sender.send(Command::SettingsClosed(id));
        }).ok()?;
        Some(SettingsProcess { child, input, last: None })
    }
    pub fn id(&self) -> u32 { self.child.id() }
    pub fn send(&mut self, message: &ToSettings) -> bool { ipc::send(&mut self.input, message) }
    /// Sends what changed; an identical state is not repeated.
    pub fn show(&mut self, state: State) {
        if self.last.as_ref() != Some(&state) {
            self.send(&ToSettings::State(Box::new(state.clone())));
            self.last = Some(state);
        }
    }
    /// Closes the pipe, which ends the process, and waits for it.
    pub fn finish(self) {
        let SettingsProcess { mut child, input, .. } = self;
        drop(input);
        let _ = crate::small_thread("settings-exit", move || { let _ = child.wait(); });
    }
}
