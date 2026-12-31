#[cfg(target_os = "windows")]
use std::fs;
use std::path::PathBuf;
#[cfg(target_os = "windows")]
use std::time::Duration;

const VERSION_URL: &str = "https://github.com/torek321/orbit-ide/releases/download/latest/version.txt";
const EXE_URL: &str = "https://github.com/torek321/orbit-ide/releases/download/latest/orbit-ide.exe";

pub fn install_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        return std::env::var("LOCALAPPDATA")
            .ok()
            .map(|p| PathBuf::from(p).join("OrbitIDE"));
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

pub fn should_stage_update(local_version: &str, remote_version: &str) -> bool {
    let r = remote_version.trim();
    if r.is_empty() {
        return false;
    }
    r != local_version.trim()
}

/// Checks GitHub Releases for a newer Windows build in the background (after startup delay)
/// and stages `orbit-ide.pending.exe` so the next instant launch applies it in < 5ms.
#[cfg(target_os = "windows")]
pub fn check_and_stage_update_background() -> Option<String> {
    std::thread::sleep(Duration::from_secs(4));
    let dir = install_dir()?;
    let version_file = dir.join("version.txt");
    let pending_ver_file = dir.join("pending_version.txt");
    let temp_exe = dir.join("orbit-ide.new.exe");
    let pending_exe = dir.join("orbit-ide.pending.exe");

    let local_version = fs::read_to_string(&pending_ver_file)
        .or_else(|_| fs::read_to_string(&version_file))
        .unwrap_or_default();

    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(6))
        .timeout(Duration::from_secs(120))
        .build()
        .ok()?;

    let remote_version = client
        .get(VERSION_URL)
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .ok()?
        .trim()
        .to_string();

    if !should_stage_update(&local_version, &remote_version) {
        return None;
    }

    let _ = fs::create_dir_all(&dir);
    let mut resp = client
        .get(EXE_URL)
        .send()
        .ok()?
        .error_for_status()
        .ok()?;
    let mut out = fs::File::create(&temp_exe).ok()?;
    if std::io::copy(&mut resp, &mut out).is_err() {
        let _ = fs::remove_file(&temp_exe);
        return None;
    }
    drop(out);

    let _ = fs::rename(&temp_exe, &pending_exe);
    let _ = fs::write(&pending_ver_file, remote_version.trim());
    Some("Actualización lista — reinicia Orbit para aplicarla".to_string())
}

#[cfg(not(target_os = "windows"))]
pub fn check_and_stage_update_background() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_local_and_remote_versions() {
        assert!(!should_stage_update("abc123", "abc123"));
        assert!(!should_stage_update("abc123\n", " abc123 "));
        assert!(!should_stage_update("abc123", ""));
        assert!(should_stage_update("abc123", "def456"));
        assert!(should_stage_update("", "def456"));
    }
}
