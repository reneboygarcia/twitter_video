use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const CACHE_EXPIRATION_SECONDS: u64 = 24 * 60 * 60;

#[derive(Serialize, Deserialize, Debug, Clone)]
struct CacheData {
    latest_version: String,
    last_check: u64,
}

pub struct UpdateChecker {
    current_version: String,
    cache_file: PathBuf,
}

impl UpdateChecker {
    pub fn new(current_version: &str) -> Self {
        let current_version = current_version.trim_start_matches('v').to_string();
        let cache_dir = Self::get_cache_dir();
        let cache_file = cache_dir.join("update_cache.json");
        Self {
            current_version,
            cache_file,
        }
    }

    pub fn new_with_cache_file(current_version: &str, cache_file: PathBuf) -> Self {
        let current_version = current_version.trim_start_matches('v').to_string();
        Self {
            current_version,
            cache_file,
        }
    }

    fn get_cache_dir() -> PathBuf {
        if let Some(mut cache_dir) = dirs::cache_dir() {
            cache_dir.push("twitdl");
            cache_dir
        } else {
            let mut path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
            path.push(".cache");
            path.push("twitdl");
            path
        }
    }

    fn parse_version(version_str: &str) -> Vec<u32> {
        version_str
            .trim_start_matches('v')
            .split('.')
            .map(|s| s.parse::<u32>().unwrap_or(0))
            .collect()
    }

    fn now_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    fn write_cache(&self, latest_version: &str, now: u64) {
        let cache_data = CacheData {
            latest_version: latest_version.to_string(),
            last_check: now,
        };
        if let Some(parent) = self.cache_file.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json_str) = serde_json::to_string(&cache_data) {
            let _ = fs::write(&self.cache_file, json_str);
        }
    }

    pub fn check_for_update(&self) -> Option<String> {
        let now = Self::now_secs();

        let mut cached_version: Option<String> = None;
        let mut last_check: u64 = 0;
        if self.cache_file.exists() {
            if let Ok(content) = fs::read_to_string(&self.cache_file) {
                if let Ok(cache) = serde_json::from_str::<CacheData>(&content) {
                    cached_version = Some(cache.latest_version);
                    last_check = cache.last_check;
                }
            }
        }
        if cached_version.is_none() || now.saturating_sub(last_check) > CACHE_EXPIRATION_SECONDS {
            if let Some(latest_version) = self.fetch_latest_version_from_github() {
                self.write_cache(&latest_version, now);
                cached_version = Some(latest_version);
            }
        }

        if let Some(ref version) = cached_version {
            let current = Self::parse_version(&self.current_version);
            let latest = Self::parse_version(version);
            if latest > current {
                return cached_version;
            }
        }

        None
    }

    pub fn check_for_update_live(&self) -> Result<Option<String>, String> {
        let latest_version = self
            .fetch_latest_version_from_github()
            .ok_or_else(|| "Failed to fetch latest version from GitHub".to_string())?;

        self.write_cache(&latest_version, Self::now_secs());

        let current = Self::parse_version(&self.current_version);
        let latest = Self::parse_version(&latest_version);
        if latest > current {
            Ok(Some(latest_version))
        } else {
            Ok(None)
        }
    }

    fn fetch_latest_version_from_github(&self) -> Option<String> {
        let url = "https://api.github.com/repos/reneboygarcia/twitter_video/releases/latest";

        let config = ureq::config::Config::builder()
            .timeout_global(Some(std::time::Duration::from_millis(1500)))
            .build();
        let agent: ureq::Agent = config.into();

        let response = agent.get(url).header("User-Agent", "twitdl-cli").call();

        if let Ok(mut res) = response {
            if res.status() == 200 {
                #[derive(Deserialize)]
                struct GithubRelease {
                    tag_name: String,
                }
                if let Ok(release) = res.body_mut().read_json::<GithubRelease>() {
                    return Some(release.tag_name.trim_start_matches('v').to_string());
                }
            }
        }
        None
    }

    pub fn is_installed_via_homebrew() -> bool {
        if let Ok(exe_path) = std::env::current_exe() {
            let path_str = exe_path.to_string_lossy().to_lowercase();
            if path_str.contains("/cellar/")
                || path_str.contains("/homebrew/")
                || path_str.contains("/opt/homebrew/")
            {
                return true;
            }
        }
        false
    }

    pub fn perform_brew_upgrade() -> Result<(), String> {
        let status = std::process::Command::new("brew")
            .args(["upgrade", "reneboygarcia/tap/twitdl"])
            .status()
            .or_else(|_| {
                std::process::Command::new("brew")
                    .args(["upgrade", "twitdl"])
                    .status()
            })
            .map_err(|e| format!("Failed to run brew command: {}", e))?;

        if status.success() {
            Ok(())
        } else {
            Err(format!(
                "Homebrew upgrade exited with status code: {:?}",
                status.code()
            ))
        }
    }
}
