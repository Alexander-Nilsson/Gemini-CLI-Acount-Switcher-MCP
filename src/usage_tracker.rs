use crate::config;
use anyhow::{Context, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct AccountUsage {
    pub daily_requests: u32,
    pub is_exhausted: bool,
    pub last_updated: String,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct UsageTracker {
    pub accounts: HashMap<String, AccountUsage>,
    pub current_account: Option<String>,
}

impl UsageTracker {
    pub fn load() -> Result<Self> {
        let path = config::get_tracker_file()?;
        if !path.exists() {
            return Ok(UsageTracker::default());
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read tracker file: {:?}", path))?;
        serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse tracker file: {:?}", path))
    }

    pub fn save(&self) -> Result<()> {
        let path = config::get_tracker_file()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&path, content)
            .with_context(|| format!("Failed to write tracker file: {:?}", path))
    }

    pub fn get_or_create(&mut self, account: &str) -> &mut AccountUsage {
        let today = Local::now().format("%Y-%m-%d").to_string();
        let usage = self.accounts.entry(account.to_string()).or_insert_with(|| AccountUsage {
            daily_requests: 0,
            is_exhausted: false,
            last_updated: today.clone(),
        });

        if usage.last_updated != today {
            usage.daily_requests = 0;
            usage.is_exhausted = false;
            usage.last_updated = today;
        }

        usage
    }
}

pub fn increment(account: &str) -> Result<()> {
    let mut tracker = UsageTracker::load()?;
    let usage = tracker.get_or_create(account);
    usage.daily_requests += 1;
    tracker.save()
}

pub fn mark_exhausted(account: &str) -> Result<()> {
    let mut tracker = UsageTracker::load()?;
    let usage = tracker.get_or_create(account);
    usage.is_exhausted = true;
    tracker.save()
}

pub fn set_current(account: &str) -> Result<()> {
    let mut tracker = UsageTracker::load()?;
    tracker.current_account = Some(account.to_string());
    tracker.save()
}

pub fn get_current() -> Result<Option<String>> {
    let tracker = UsageTracker::load()?;
    Ok(tracker.current_account)
}

pub fn get_usage(account: &str) -> Result<AccountUsage> {
    let mut tracker = UsageTracker::load()?;
    Ok(tracker.get_or_create(account).clone())
}

pub fn get_best_available() -> Result<Option<(String, AccountUsage)>> {
    let tracker = UsageTracker::load()?;
    let mut best: Option<(String, AccountUsage)> = None;

    for (name, usage) in &tracker.accounts {
        if usage.is_exhausted {
            continue;
        }

        match &best {
            None => best = Some((name.clone(), usage.clone())),
            Some((_, best_usage)) => {
                if usage.daily_requests < best_usage.daily_requests {
                    best = Some((name.clone(), usage.clone()));
                }
            }
        }
    }

    Ok(best)
}

pub fn get_all_usage() -> Result<HashMap<String, AccountUsage>> {
    let tracker = UsageTracker::load()?;
    Ok(tracker.accounts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_usage_tracker() -> Result<()> {
        let tmp = tempdir()?;
        let tmp_path = tmp.path().to_string_lossy().to_string();
        unsafe { std::env::set_var("GEMINI_HOME_OVERRIDE", &tmp_path); }

        // Test increment
        increment("acc1")?;
        let usage = get_usage("acc1")?;
        assert_eq!(usage.daily_requests, 1);
        assert!(!usage.is_exhausted);

        // Test mark exhausted
        mark_exhausted("acc1")?;
        let usage = get_usage("acc1")?;
        assert!(usage.is_exhausted);

        // Test current account
        set_current("acc1")?;
        assert_eq!(get_current()?, Some("acc1".to_string()));

        Ok(())
    }
}
