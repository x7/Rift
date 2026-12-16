use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Map, Value};

use crate::client::detach;

pub const SOBER: &str = "org.vinegarhq.Sober";
pub const VINEGAR: &str = "org.vinegarhq.Vinegar";
const FLATHUB_REPO: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";

#[derive(Clone, Debug, Default)]
pub struct Status {
    pub flatpak_installed: bool,
    pub sober_version: Option<String>,
    pub vinegar_version: Option<String>,
}

pub fn detect_status() -> Status {
    Status {
        flatpak_installed: Command::new("flatpak").arg("--version").output().is_ok_and(|output| output.status.success()),
        sober_version: flatpak_version(SOBER),
        vinegar_version: flatpak_version(VINEGAR),
    }
}

fn flatpak_version(app: &str) -> Option<String> {
    let out = Command::new("flatpak").args(["info", app]).output().ok()?;
    if !out.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let version = text.lines().find_map(|line| line.trim().strip_prefix("Version:")).map(|raw_version| raw_version.trim().to_string());

    Some(version.unwrap_or_else(|| "installed".into()))
}

pub fn launch_sober(link: Option<&str>) -> Result<()> {
    let mut args = vec!["--command=sober", SOBER];
    if let Some(link) = link {
        args.extend(["--", link]);
    }

    run_flatpak_app(&args, "Sober")
}

pub fn open_sober_settings() -> Result<()> {
    run_flatpak_app(&["--command=sober", SOBER, "config"], "Sober")
}

pub fn launch_vinegar() -> Result<()> {
    run_flatpak_app(&[VINEGAR], "Vinegar")
}

fn run_flatpak_app(args: &[&str], action: &str) -> Result<()> {
    let mut command = Command::new("flatpak");
    command.arg("run").args(args);
    detach(&mut command).spawn().with_context(|| format!("couldn't start {action}"))?;

    Ok(())
}

pub fn install_app(app: &str) -> Result<()> {
    run_flatpak(&["remote-add", "--user", "--if-not-exists", "flathub", FLATHUB_REPO])?;

    run_flatpak(&["install", "--user", "-y", "--noninteractive", "flathub", app])
}

pub fn update_app(app: &str) -> Result<()> {
    run_flatpak(&["update", "-y", "--noninteractive", app])
}

fn run_flatpak(args: &[&str]) -> Result<()> {
    let out = Command::new("flatpak").args(args).output().context("Flatpak isn't installed")?;
    if out.status.success() {
        return Ok(());
    }

    let error = String::from_utf8_lossy(&out.stderr);
    let line = error.lines().rev().find(|error_line| !error_line.trim().is_empty()).unwrap_or("flatpak failed");

    bail!("{}", line.trim())
}

pub fn config_path() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(".var/app/org.vinegarhq.Sober/config/sober/config.json")
}

#[derive(Clone, Debug)]
pub struct SoberConfig {
    header: String,
    pub data: Map<String, Value>,
}

impl SoberConfig {
    pub fn load() -> Option<Self> {
        Self::parse(&fs::read_to_string(config_path()).ok()?)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let header: Vec<&str> = text.lines().take_while(|line| line.trim_start().starts_with("//")).collect();
        let body: Vec<&str> = text.lines().skip(header.len()).collect();
        let data = serde_json::from_str::<Value>(&body.join("\n")).ok()?.as_object()?.clone();

        Some(Self { header: header.join("\n"), data })
    }

    pub fn render(&self) -> Result<String> {
        let mut parts = Vec::new();
        if !self.header.is_empty() {
            parts.push(self.header.clone());
        }

        parts.push(serde_json::to_string_pretty(&self.data)?);

        Ok(parts.join("\n") + "\n")
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path();
        let temp_path = path.with_extension("json.rift");
        fs::write(&temp_path, self.render()?)?;
        fs::rename(&temp_path, &path)?;

        Ok(())
    }

    pub fn edit(&mut self, change: impl FnOnce(&mut Self)) -> Result<()> {
        if let Some(latest) = Self::load() {
            *self = latest;
        }

        change(self);

        self.save()
    }

    pub fn toggle_state(&self, key: &str) -> Option<bool> {
        self.data.get(key)?.as_bool()
    }

    pub fn set_toggle(&mut self, key: &str, enabled: bool) {
        self.data.insert(key.to_string(), Value::Bool(enabled));
    }

    pub fn fast_flags(&self) -> BTreeMap<String, Value> {
        let flags = self.data.get("fflags").and_then(Value::as_object);

        flags.map(|object| object.iter().map(|(key, value)| (key.clone(), value.clone())).collect()).unwrap_or_default()
    }

    pub fn set_fast_flags(&mut self, flags: &BTreeMap<String, Value>) {
        let map: Map<String, Value> = flags.iter().map(|(key, value)| (key.clone(), value.clone())).collect();
        self.data.insert("fflags".into(), Value::Object(map));
    }
}

pub fn require_sober(status: &Status) -> Result<()> {
    if status.sober_version.is_some() {
        return Ok(());
    }

    Err(anyhow!("Sober isn't installed yet, grab it in Settings"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "// !!! STOP !!!\n// don't edit by hand\n{\n  \"discord_rpc_enabled\": true,\n  \"fflags\": {\"DFIntTaskSchedulerTargetFps\": 144},\n  \"use_opengl\": false\n}\n";

    #[test]
    fn keeps_the_header_and_edits_values() {
        let mut config = SoberConfig::parse(SAMPLE).unwrap();
        assert_eq!(config.toggle_state("discord_rpc_enabled"), Some(true));
        assert_eq!(config.fast_flags().get("DFIntTaskSchedulerTargetFps"), Some(&Value::from(144)));

        config.set_toggle("use_opengl", true);
        config.set_fast_flags(&BTreeMap::from([("FFlagDebugGraphicsPreferVulkan".to_string(), Value::Bool(true))]));
        let out = config.render().unwrap();

        assert!(out.starts_with("// !!! STOP !!!\n// don't edit by hand\n{"));
        let again = SoberConfig::parse(&out).unwrap();
        assert_eq!(again.toggle_state("use_opengl"), Some(true));
        assert_eq!(again.fast_flags().len(), 1);
    }
}
