use std::path::PathBuf;
use anyhow::Context;
use std::env;

pub fn get_gemini_dir() -> anyhow::Result<PathBuf> {
    if let Ok(override_path) = env::var("GEMINI_HOME_OVERRIDE") {
        return Ok(PathBuf::from(override_path).join(".gemini"));
    }
    dirs::home_dir()
        .map(|p| p.join(".gemini"))
        .context("Could not find home directory")
}

pub fn get_accounts_dir() -> anyhow::Result<PathBuf> {
    if let Ok(override_path) = env::var("GEMINI_HOME_OVERRIDE") {
        return Ok(PathBuf::from(override_path).join(".gemini-accounts"));
    }
    dirs::home_dir()
        .map(|p| p.join(".gemini-accounts"))
        .context("Could not find home directory")
}

pub fn get_tracker_file() -> anyhow::Result<PathBuf> {
    Ok(get_accounts_dir()?.join("_usage_tracker.json"))
}

pub fn get_log_dir() -> anyhow::Result<PathBuf> {
    Ok(get_gemini_dir()?.join("tmp"))
}

pub const CRED_FILES: &[&str] = &["oauth_creds.json", "google_accounts.json"];
