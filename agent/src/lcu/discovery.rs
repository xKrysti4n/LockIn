use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LcuCredentials {
    pub port: u16,
    pub password: String,
    pub protocol: String,
}

const DEFAULT_LOCKFILE_PATHS: &[&str] = &[
    r"C:\Riot Games\League of Legends\lockfile",
    r"D:\Riot Games\League of Legends\lockfile",
    r"E:\Riot Games\League of Legends\lockfile",
    r"C:\Program Files\Riot Games\League of Legends\lockfile",
    r"D:\Program Files\Riot Games\League of Legends\lockfile",
];

pub fn discover_lcu(explicit_lockfile: Option<&Path>) -> Option<LcuCredentials> {
    if let Some(path) = explicit_lockfile {
        if let Some(creds) = read_lockfile(path) {
            return Some(creds);
        }
    }

    for candidate in DEFAULT_LOCKFILE_PATHS {
        if let Some(creds) = read_lockfile(Path::new(candidate)) {
            return Some(creds);
        }
    }

    discover_from_process()
}

fn read_lockfile(path: &Path) -> Option<LcuCredentials> {
    let contents = fs::read_to_string(path).ok()?;
    parse_lockfile(&contents)
}

pub fn parse_lockfile(contents: &str) -> Option<LcuCredentials> {
    // Format: LeagueClient:PID:PORT:PASSWORD:PROTOCOL
    let parts: Vec<&str> = contents.trim().split(':').collect();
    if parts.len() < 5 {
        return None;
    }
    let port = parts[2].parse::<u16>().ok()?;
    let password = parts[3].to_string();
    let protocol = parts[4].to_string();
    if password.is_empty() {
        return None;
    }
    Some(LcuCredentials {
        port,
        password,
        protocol,
    })
}

fn discover_from_process() -> Option<LcuCredentials> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );

    for process in sys.processes().values() {
        let name = process.name().to_string_lossy().to_ascii_lowercase();
        if name != "leagueclientux.exe" && name != "leagueclientux" {
            continue;
        }

        let mut port: Option<u16> = None;
        let mut token: Option<String> = None;
        let mut install_dir: Option<PathBuf> = None;

        for arg in process.cmd() {
            let s = arg.to_string_lossy();
            if let Some(v) = s.strip_prefix("--app-port=") {
                port = v.trim_matches('"').parse::<u16>().ok();
            } else if let Some(v) = s.strip_prefix("--remoting-auth-token=") {
                token = Some(v.trim_matches('"').to_string());
            } else if let Some(v) = s.strip_prefix("--install-directory=") {
                install_dir = Some(PathBuf::from(v.trim_matches('"')));
            }
        }

        if let (Some(port), Some(password)) = (port, token) {
            return Some(LcuCredentials {
                port,
                password,
                protocol: "https".to_string(),
            });
        }

        if let Some(dir) = install_dir {
            if let Some(creds) = read_lockfile(&dir.join("lockfile")) {
                return Some(creds);
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_lockfile() {
        let raw = "LeagueClient:12345:54321:superSecretToken:https";
        let creds = parse_lockfile(raw).expect("should parse");
        assert_eq!(creds.port, 54321);
        assert_eq!(creds.password, "superSecretToken");
        assert_eq!(creds.protocol, "https");
    }
}
