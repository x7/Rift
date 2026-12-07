pub mod install;
pub mod linux;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Result, bail};

use crate::app::store::{self, Installed, Store};
use crate::roblox::deploy;
use self::install::{SharedProgress, set_label};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Os {
    Windows,
    Mac,
    Linux,
}

pub fn current_os() -> Os {
    match std::env::consts::OS {
        "windows" => Os::Windows,
        "macos" => Os::Mac,
        _ => Os::Linux,
    }
}

impl Os {
    pub fn name(self) -> &'static str {
        match self {
            Os::Windows => "Windows",
            Os::Mac => "macOS",
            Os::Linux => "Linux",
        }
    }

    pub fn channel(self) -> &'static str {
        match self {
            Os::Mac => "MacPlayer",
            _ => "WindowsPlayer",
        }
    }
}

pub fn client_directory(upload: &str) -> PathBuf {
    store::versions_directory().join(upload)
}

fn is_client_installed(os: Os, directory: &Path) -> bool {
    match os {
        Os::Windows => directory.join("RobloxPlayerBeta.exe").exists(),
        Os::Mac => directory.join("RobloxPlayer.app").exists(),
        Os::Linux => true,
    }
}

pub fn ensure_client(os: Os, store: &Store, force: bool, progress: &SharedProgress) -> Result<Installed> {
    set_label(progress, "Checking for Roblox updates");
    let latest = deploy::client_version(os.channel())?;
    let directory = client_directory(&latest.upload);
    let current = store.installed.as_ref().is_some_and(|installed| installed.upload == latest.upload);

    if force || !current || !is_client_installed(os, &directory) {
        match os {
            Os::Mac => install::install_mac(&latest.upload, progress)?,
            _ => install::install_windows(&latest.upload, progress)?,
        };
        install::prune_versions(&latest.upload);
    }

    install::write_flags(&directory, os, &store.fast_flags)?;
    if os == Os::Windows {
        register_links()?;
    }

    Ok(Installed { upload: latest.upload, version: latest.version })
}

pub fn launch(os: Os, upload: Option<&str>, link: Option<&str>) -> Result<()> {
    match os {
        Os::Linux => linux::launch_sober(link),
        Os::Windows => launch_windows(&client_directory(upload.unwrap_or_default()), link),
        Os::Mac => launch_mac(&client_directory(upload.unwrap_or_default()), link),
    }
}

fn launch_windows(directory: &Path, link: Option<&str>) -> Result<()> {
    let mut command = Command::new(directory.join("RobloxPlayerBeta.exe"));
    command.current_dir(directory).args(link);
    detach(&mut command).spawn()?;

    Ok(())
}

fn launch_mac(directory: &Path, link: Option<&str>) -> Result<()> {
    let mut command = Command::new("open");
    command.arg("-a").arg(directory.join("RobloxPlayer.app")).args(link);
    detach(&mut command).spawn()?;

    Ok(())
}

pub fn open_studio(os: Os) -> Result<()> {
    if os == Os::Linux {
        return linux::launch_vinegar();
    }

    open::that_detached("roblox-studio:")?;

    Ok(())
}

pub fn detach(command: &mut Command) -> &mut Command {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    hide_console(command);

    command
}

#[cfg(windows)]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    command.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_console(_command: &mut Command) {}

fn register_links() -> Result<()> {
    let executable = std::env::current_exe()?;
    let command = format!("\"{}\" \"%1\"", executable.display());

    for scheme in ["roblox", "roblox-player"] {
        let key = format!(r"HKCU\Software\Classes\{scheme}");
        run_reg(&["add", &key, "/ve", "/d", &format!("URL: {scheme} protocol"), "/f"])?;
        run_reg(&["add", &key, "/v", "URL Protocol", "/d", "", "/f"])?;
        run_reg(&["add", &format!(r"{key}\shell\open\command"), "/ve", "/d", &command, "/f"])?;
    }

    Ok(())
}

fn run_reg(args: &[&str]) -> Result<()> {
    let mut command = Command::new("reg");
    command.args(args);

    if !detach(&mut command).status()?.success() {
        bail!("couldn't register Roblox links in the registry");
    }

    Ok(())
}
