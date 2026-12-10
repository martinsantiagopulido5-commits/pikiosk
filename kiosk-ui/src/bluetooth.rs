//! Bluetooth controls for the ParlanteOS Settings page.
use std::process::Command;

#[derive(Clone, Debug, Default)]
pub(crate) struct Device {
    pub address: String,
    pub name: String,
    pub connected: bool,
}

#[derive(Default)]
pub(crate) struct State {
    pub powered: bool,
    pub discoverable: bool,
    pub devices: Vec<Device>,
    pub notice: String,
    last_refresh: f64,
}

impl State {
    fn run(args: &[&str]) -> Result<String, String> {
        let out = Command::new("/bin/sh")
            .arg("/usr/libexec/kiosk/parlante-bt")
            .args(args)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() { format!("Bluetooth command failed ({})", out.status) } else { err })
        }
    }

    pub(crate) fn command(&mut self, args: &[&str]) {
        self.notice = match Self::run(args) {
            Ok(_) => "Command sent".into(),
            Err(e) => e,
        };
        self.last_refresh = f64::NEG_INFINITY;
    }

    pub(crate) fn refresh(&mut self, time: f64, active: bool) {
        if !active || time - self.last_refresh < 2.0 {
            return;
        }
        self.last_refresh = time;
        let Ok(output) = Self::run(&["status"]) else {
            self.powered = false;
            self.discoverable = false;
            self.devices.clear();
            self.notice = "Bluetooth service unavailable".into();
            return;
        };
        let mut section = "";
        self.devices.clear();
        for line in output.lines() {
            let line = line.trim();
            match line {
                "--PAIRED--" => { section = "paired"; continue; }
                "--CONNECTED--" => { section = "connected"; continue; }
                _ => {}
            }
            if let Some(v) = line.strip_prefix("Powered:") {
                self.powered = v.trim() == "yes";
            } else if let Some(v) = line.strip_prefix("Discoverable:") {
                self.discoverable = v.trim() == "yes";
            } else if let Some(rest) = line.strip_prefix("Device ") {
                let Some((address, name)) = rest.split_once(' ') else { continue };
                if section == "paired" {
                    self.devices.push(Device {
                        address: address.to_string(),
                        name: name.to_string(),
                        connected: false,
                    });
                } else if section == "connected" {
                    if let Some(device) = self.devices.iter_mut().find(|d| d.address == address) {
                        device.connected = true;
                    }
                }
            }
        }
        self.notice.clear();
    }
}
