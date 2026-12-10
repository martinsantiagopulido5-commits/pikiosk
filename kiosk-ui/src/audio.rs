//! Audio output selection for the Raspberry Pi's analogue and HDMI routes.
use std::process::Command;

#[derive(Default)]
pub(crate) struct State {
    pub output: String,
    pub notice: String,
    last_refresh: f64,
}

impl State {
    fn run(args: &[&str]) -> Result<String, String> {
        let out = Command::new("/usr/libexec/kiosk/parlante-audio")
            .args(args)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() { format!("Audio command failed ({})", out.status) } else { err })
        }
    }

    pub(crate) fn command(&mut self, output: &str) {
        self.notice = match Self::run(&["set", output]) {
            Ok(_) => String::new(),
            Err(e) => e,
        };
        self.last_refresh = f64::NEG_INFINITY;
    }

    pub(crate) fn refresh(&mut self, time: f64, active: bool) {
        if !active || time - self.last_refresh < 2.0 {
            return;
        }
        self.last_refresh = time;
        match Self::run(&["status"]) {
            Ok(status) => {
                self.output = status.lines().find_map(|line| line.strip_prefix("Output: ").map(str::to_string)).unwrap_or_default();
                self.notice.clear();
            }
            Err(e) => self.notice = e,
        }
    }
}
