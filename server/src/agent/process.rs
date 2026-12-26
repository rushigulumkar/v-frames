//! Starting another program, reading its lines and making sure nothing of it stays behind.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Output, Stdio};
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::task::JoinHandle;

use crate::error::{AppError, Result};

pub struct Program(Command);

impl Program {
    pub fn new(program: &Path, folder: &Path) -> Self {
        let mut command = plain(program);
        command.current_dir(folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        command.process_group(0);
        Self(command)
    }

    pub fn env(&mut self, name: &str, value: impl AsRef<OsStr>) -> &mut Self {
        self.0.env(name, value);
        self
    }

    pub fn arg(&mut self, arg: impl AsRef<OsStr>) -> &mut Self {
        self.0.arg(arg);
        self
    }

    pub fn args<'a>(&mut self, args: impl IntoIterator<Item = &'a str>) -> &mut Self {
        self.0.args(args);
        self
    }

    pub fn start(mut self) -> Result<Running> {
        let mut child = self.0.spawn()?;
        let nothing = || AppError::internal("The program gave no output");
        let output = child.stdout.take().ok_or_else(nothing)?;
        let mut errors = child.stderr.take().ok_or_else(nothing)?;
        let problems = tokio::spawn(async move {
            let mut kept = Vec::new();
            let mut part = [0u8; 4096];
            while let Ok(n @ 1..) = errors.read(&mut part).await {
                kept.extend_from_slice(&part[..n]);
                let extra = kept.len().saturating_sub(4000);
                kept.drain(..extra);
            }
            String::from_utf8_lossy(&kept).trim().to_string()
        });
        Ok(Running { input: child.stdin.take(), lines: BufReader::new(output).lines(), problems: Some(problems), child, ended: false })
    }
}

fn plain(program: &Path) -> Command {
    let mut command = Command::new(program);
    // so that Claude Code started from inside another Claude Code still works
    command.env_remove("CLAUDECODE").env_remove("CLAUDE_CODE_ENTRYPOINT").kill_on_drop(true);
    command
}

/// Ask a program a short question.
pub async fn asks(program: &Path, args: &[&str]) -> Option<Output> {
    asks_within(15, program, args).await
}

/// The same for a question that needs more time.
pub async fn asks_within(seconds: u64, program: &Path, args: &[&str]) -> Option<Output> {
    let asked = plain(program).args(args).stdin(Stdio::null()).output();
    tokio::time::timeout(Duration::from_secs(seconds), asked).await.ok()?.ok()
}

pub struct Running {
    child: Child,
    input: Option<ChildStdin>,
    lines: Lines<BufReader<ChildStdout>>,
    problems: Option<JoinHandle<String>>,
    ended: bool,
}

impl Running {
    pub async fn write(&mut self, text: &str) -> Result<()> {
        if let Some(input) = &mut self.input {
            input.write_all(text.as_bytes()).await?;
            input.flush().await?;
        }
        Ok(())
    }

    pub fn finish_writing(&mut self) {
        self.input = None;
    }

    /// The next line that is JSON. Tools also print plain text now and then.
    pub async fn next(&mut self) -> Result<Option<Value>> {
        while let Some(line) = self.lines.next_line().await? {
            if let Ok(event) = serde_json::from_str(&line) {
                return Ok(Some(event));
            }
        }
        Ok(None)
    }

    /// Let it finish by itself after its answer, but not for long.
    pub async fn wait(&mut self) {
        self.finish_writing();
        self.ended = tokio::time::timeout(Duration::from_secs(10), self.child.wait()).await.is_ok_and(|w| w.is_ok());
    }

    pub async fn why_it_ended(&mut self, name: &str) -> String {
        self.wait().await;
        let said = match self.problems.take() {
            Some(problems) => tokio::time::timeout(Duration::from_secs(2), problems).await.ok().and_then(std::result::Result::ok).unwrap_or_default(),
            None => String::new(),
        };
        match said.lines().rev().find(|l| !l.trim().is_empty()) {
            Some(last) => format!("{name} stopped: {last}"),
            None => format!("{name} stopped without an answer"),
        }
    }
}

impl Drop for Running {
    /// These tools often start a second program. Stopping only the first would leave it running.
    fn drop(&mut self) {
        let Some(id) = self.child.id().filter(|_| !self.ended) else { return };
        let mut stop = if cfg!(windows) {
            let mut c = std::process::Command::new("taskkill");
            c.args(["/PID", &id.to_string(), "/T", "/F"]);
            c
        } else {
            let mut c = std::process::Command::new("kill");
            c.args(["-KILL", "--", &format!("-{id}")]);
            c
        };
        let _ = stop.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}
