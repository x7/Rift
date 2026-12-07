use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{Result, bail};
use md5::{Digest, Md5};
use serde_json::Value;

use crate::app::store;
use crate::client::Os;
use crate::roblox::http;

#[derive(Clone, Default)]
pub struct Progress {
    pub label: String,
    pub completed: u64,
    pub total: u64,
}

pub type SharedProgress = Arc<Mutex<Progress>>;

pub fn set_label(progress: &SharedProgress, label: impl Into<String>) {
    progress.lock().unwrap().label = label.into();
}

fn set_total(progress: &SharedProgress, total: u64) {
    progress.lock().unwrap().total = total;
}

fn add_progress(progress: &SharedProgress, count: u64) {
    progress.lock().unwrap().completed += count;
}

#[derive(Debug, PartialEq)]
pub struct Package {
    pub name: String,
    pub md5: String,
    pub packed_size: u64,
}

const PACKAGE_DIRS: &[(&str, &str)] = &[
    ("RobloxApp.zip", ""),
    ("Libraries.zip", ""),
    ("redist.zip", ""),
    ("WebView2.zip", ""),
    ("shaders.zip", "shaders"),
    ("ssl.zip", "ssl"),
    ("content-avatar.zip", "content/avatar"),
    ("content-configs.zip", "content/configs"),
    ("content-fonts.zip", "content/fonts"),
    ("content-sky.zip", "content/sky"),
    ("content-sounds.zip", "content/sounds"),
    ("content-textures2.zip", "content/textures"),
    ("content-models.zip", "content/models"),
    ("content-textures3.zip", "PlatformContent/pc/textures"),
    ("content-terrain.zip", "PlatformContent/pc/terrain"),
    ("content-platform-fonts.zip", "PlatformContent/pc/fonts"),
    ("content-platform-dictionaries.zip", "PlatformContent/pc/shared_compression_dictionaries"),
    ("extracontent-luapackages.zip", "ExtraContent/LuaPackages"),
    ("extracontent-translations.zip", "ExtraContent/translations"),
    ("extracontent-models.zip", "ExtraContent/models"),
    ("extracontent-textures.zip", "ExtraContent/textures"),
    ("extracontent-places.zip", "ExtraContent/places"),
];

const APP_SETTINGS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Settings>\r\n\t<ContentFolder>content</ContentFolder>\r\n\t<BaseUrl>http://www.roblox.com</BaseUrl>\r\n</Settings>\r\n";

pub fn parse_manifest(text: &str) -> Result<Vec<Package>> {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    if lines.first() != Some(&"v0") {
        bail!("Roblox changed its package format, Rift needs an update");
    }

    lines[1..]
        .chunks_exact(4)
        .map(|chunk| Ok(Package { name: chunk[0].to_string(), md5: chunk[1].to_ascii_lowercase(), packed_size: chunk[2].parse()? }))
        .collect()
}

pub fn folder_for(name: &str) -> Option<&'static str> {
    PACKAGE_DIRS.iter().find(|(package, _)| *package == name).map(|(_, directory)| *directory)
}

pub fn install_windows(upload: &str, progress: &SharedProgress) -> Result<PathBuf> {
    set_label(progress, "Reading the package list");
    let manifest = http::get_text(&format!("https://setup.rbxcdn.com/{upload}-rbxPkgManifest.txt"))?;
    let packages: Vec<Package> = parse_manifest(&manifest)?.into_iter().filter(|package| folder_for(&package.name).is_some()).collect();
    set_total(progress, packages.iter().map(|package| package.packed_size).sum());

    let directory = store::versions_directory().join(upload);
    let partial = staging_directory(&directory)?;

    for (index, package) in packages.iter().enumerate() {
        set_label(progress, format!("Downloading {} ({}/{})", package.name, index + 1, packages.len()));
        let zip_path = fetch_package(upload, package, progress)?;
        extract_zip(&zip_path, &partial.join(folder_for(&package.name).unwrap_or_default()))?;
    }

    fs::write(partial.join("AppSettings.xml"), APP_SETTINGS)?;
    let keep: Vec<String> = packages.iter().map(|package| package.md5.clone()).collect();
    clean_downloads(&keep);

    finish_install(&partial, &directory)
}

pub fn install_mac(upload: &str, progress: &SharedProgress) -> Result<PathBuf> {
    let directory = store::versions_directory().join(upload);
    let partial = staging_directory(&directory)?;
    let zip_path = store::downloads_directory().join(format!("{upload}-RobloxPlayer.zip"));
    fs::create_dir_all(store::downloads_directory())?;

    set_label(progress, "Downloading Roblox for macOS");
    http::download(&format!("https://setup.rbxcdn.com/mac/{upload}-RobloxPlayer.zip"), &zip_path, |downloaded, total| {
        let mut progress_state = progress.lock().unwrap();
        progress_state.total = total;
        progress_state.completed += downloaded;
    })?;

    set_label(progress, "Unpacking");
    extract_zip(&zip_path, &partial)?;
    let _ = fs::remove_file(&zip_path);

    finish_install(&partial, &directory)
}

fn fetch_package(upload: &str, package: &Package, progress: &SharedProgress) -> Result<PathBuf> {
    let cached = store::downloads_directory().join(&package.md5);
    if cached.exists() && md5_of(&cached)? == package.md5 {
        add_progress(progress, package.packed_size);
        return Ok(cached);
    }

    fs::create_dir_all(store::downloads_directory())?;
    let part = cached.with_extension("part");
    http::download(&format!("https://setup.rbxcdn.com/{upload}-{}", package.name), &part, |downloaded, _| add_progress(progress, downloaded))?;

    if md5_of(&part)? != package.md5 {
        let _ = fs::remove_file(&part);
        bail!("{} came down corrupted, try again", package.name);
    }

    fs::rename(&part, &cached)?;

    Ok(cached)
}

fn staging_directory(directory: &Path) -> Result<PathBuf> {
    let partial = directory.with_extension("partial");
    if partial.exists() {
        fs::remove_dir_all(&partial)?;
    }

    fs::create_dir_all(&partial)?;

    Ok(partial)
}

fn finish_install(partial: &Path, directory: &Path) -> Result<PathBuf> {
    if directory.exists() {
        fs::remove_dir_all(directory)?;
    }

    fs::rename(partial, directory)?;

    Ok(directory.to_path_buf())
}

fn clean_downloads(keep: &[String]) {
    for entry in fs::read_dir(store::downloads_directory()).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !keep.contains(&name) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

pub fn prune_versions(keep: &str) {
    for entry in fs::read_dir(store::versions_directory()).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy() != keep {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

pub fn extract_zip(zip_path: &Path, into: &Path) -> Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(zip_path)?)?;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        write_entry(&mut entry, into)?;
    }

    Ok(())
}

fn write_entry<R: Read>(entry: &mut zip::read::ZipFile<'_, R>, into: &Path) -> Result<()> {
    let relative = match safe_path(entry.name()) {
        Some(relative) => relative,
        None => return Ok(()),
    };
    let out = into.join(relative);
    if entry.is_dir() || entry.name().ends_with('\\') {
        fs::create_dir_all(&out)?;
        return Ok(());
    }

    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }

    if entry.is_symlink() {
        let mut target = String::new();
        entry.read_to_string(&mut target)?;
        return make_symlink(&target, &out);
    }

    let mut file = File::create(&out)?;
    io::copy(entry, &mut file)?;
    set_file_mode(&out, entry.unix_mode());

    Ok(())
}

pub fn safe_path(name: &str) -> Option<PathBuf> {
    let mut out = PathBuf::new();

    for part in name.split(['/', '\\']) {
        if part.is_empty() || part == "." {
            continue;
        }

        if part == ".." || part.contains(':') {
            return None;
        }

        out.push(part);
    }

    if out.as_os_str().is_empty() {
        return None;
    }

    Some(out)
}

fn md5_of(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Md5::new();
    io::copy(&mut file, &mut hasher)?;

    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(unix)]
fn set_file_mode(path: &Path, mode: Option<u32>) {
    use std::os::unix::fs::PermissionsExt;

    if let Some(mode) = mode {
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode & 0o755));
    }
}

#[cfg(not(unix))]
fn set_file_mode(_path: &Path, _mode: Option<u32>) {}

#[cfg(unix)]
fn make_symlink(target: &str, out: &Path) -> Result<()> {
    let _ = fs::remove_file(out);
    std::os::unix::fs::symlink(target, out)?;

    Ok(())
}

#[cfg(not(unix))]
fn make_symlink(target: &str, out: &Path) -> Result<()> {
    fs::write(out, target)?;

    Ok(())
}

pub fn flags_file(client: &Path, os: Os) -> PathBuf {
    let base = match os {
        Os::Mac => client.join("RobloxPlayer.app/Contents/MacOS"),
        _ => client.to_path_buf(),
    };

    base.join("ClientSettings").join("ClientAppSettings.json")
}

pub fn write_flags(client: &Path, os: Os, flags: &BTreeMap<String, Value>) -> Result<()> {
    let path = flags_file(client, os);
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }

    fs::write(path, serde_json::to_string_pretty(flags)?)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_manifest() {
        let text = "v0\r\nRobloxApp.zip\r\nABCDEF\r\n100\r\n200\r\nssl.zip\r\n123abc\r\n5\r\n9\r\n";
        let packages = parse_manifest(text).unwrap();

        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0], Package { name: "RobloxApp.zip".into(), md5: "abcdef".into(), packed_size: 100 });
        assert!(parse_manifest("v9\nfoo").is_err());
    }

    #[test]
    fn keeps_zip_paths_inside() {
        assert_eq!(safe_path("content\\fonts\\a.ttf"), Some(PathBuf::from("content/fonts/a.ttf")));
        assert_eq!(safe_path("../../etc/passwd"), None);
        assert_eq!(safe_path("C:\\Windows\\x.dll"), None);
        assert_eq!(safe_path("./"), None);
    }

    static SERIAL: Mutex<()> = Mutex::new(());

    fn real_install(os: Os) -> PathBuf {
        let _one_at_a_time = SERIAL.lock().unwrap();
        let latest = crate::roblox::deploy::client_version(os.channel()).unwrap();
        let progress = SharedProgress::default();
        let directory = match os {
            Os::Mac => install_mac(&latest.upload, &progress).unwrap(),
            _ => install_windows(&latest.upload, &progress).unwrap(),
        };
        let progress_state = progress.lock().unwrap();
        assert!(progress_state.completed > 0 && progress_state.completed >= progress_state.total, "{} of {}", progress_state.completed, progress_state.total);

        directory
    }

    #[test]
    #[ignore = "downloads the real windows client"]
    fn installs_windows_client() {
        let directory = real_install(Os::Windows);

        for file in ["RobloxPlayerBeta.exe", "AppSettings.xml", "content/fonts", "PlatformContent/pc/textures", "shaders", "ssl"] {
            assert!(directory.join(file).exists(), "{file} missing");
        }
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "downloads the real mac client"]
    fn installs_mac_client() {
        use std::os::unix::fs::PermissionsExt;

        let directory = real_install(Os::Mac);
        let executable = directory.join("RobloxPlayer.app/Contents/MacOS/RobloxPlayer");

        assert!(executable.exists());
        assert!(fs::metadata(&executable).unwrap().permissions().mode() & 0o111 != 0);
    }

    #[test]
    fn maps_packages() {
        assert_eq!(folder_for("RobloxApp.zip"), Some(""));
        assert_eq!(folder_for("content-textures3.zip"), Some("PlatformContent/pc/textures"));
        assert_eq!(folder_for("RobloxPlayerInstaller.exe"), None);
        assert_eq!(folder_for("WebView2RuntimeInstaller.zip"), None);
    }
}
