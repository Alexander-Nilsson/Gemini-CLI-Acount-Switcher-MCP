use crate::{config, usage_tracker};
use anyhow::{Context, Result};
use std::fs;

pub fn list() -> Result<Vec<String>> {
    let accounts_dir = config::get_accounts_dir()?;
    if !accounts_dir.exists() {
        return Ok(vec![]);
    }

    let mut accounts = vec![];
    for entry in fs::read_dir(accounts_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                if !name.starts_with('_') {
                    accounts.push(name.to_string());
                }
            }
        }
    }
    accounts.sort();
    Ok(accounts)
}

pub fn save(name: &str) -> Result<()> {
    let gemini_dir = config::get_gemini_dir()?;
    let accounts_dir = config::get_accounts_dir()?;
    let target_dir = accounts_dir.join(name);

    fs::create_dir_all(&target_dir)
        .with_context(|| format!("Failed to create directory: {:?}", target_dir))?;

    for file_name in config::CRED_FILES {
        let src = gemini_dir.join(file_name);
        let dst = target_dir.join(file_name);
        if src.exists() {
            fs::copy(&src, &dst)
                .with_context(|| format!("Failed to copy {:?} to {:?}", src, dst))?;
        }
    }

    Ok(())
}

pub fn switch(name: &str) -> Result<()> {
    let gemini_dir = config::get_gemini_dir()?;
    let accounts_dir = config::get_accounts_dir()?;
    let src_dir = accounts_dir.join(name);

    if !src_dir.exists() {
        return Err(anyhow::anyhow!("Account '{}' does not exist", name));
    }

    // Backup current before switching
    let _ = backup_current();

    for file_name in config::CRED_FILES {
        let src = src_dir.join(file_name);
        let dst = gemini_dir.join(file_name);
        if src.exists() {
            fs::copy(&src, &dst)
                .with_context(|| format!("Failed to copy {:?} to {:?}", src, dst))?;
        }
    }

    usage_tracker::set_current(name)?;

    Ok(())
}

pub fn backup_current() -> Result<()> {
    let gemini_dir = config::get_gemini_dir()?;
    let accounts_dir = config::get_accounts_dir()?;
    let backup_dir = accounts_dir.join("_previous_session");

    fs::create_dir_all(&backup_dir)
        .with_context(|| format!("Failed to create backup directory: {:?}", backup_dir))?;

    for file_name in config::CRED_FILES {
        let src = gemini_dir.join(file_name);
        let dst = backup_dir.join(file_name);
        if src.exists() {
            fs::copy(&src, &dst)
                .with_context(|| format!("Failed to copy current session to backup"))?;
        }
    }

    Ok(())
}

pub fn delete(name: &str) -> Result<()> {
    let accounts_dir = config::get_accounts_dir()?;
    let target_dir = accounts_dir.join(name);

    if target_dir.exists() {
        fs::remove_dir_all(&target_dir)
            .with_context(|| format!("Failed to delete directory: {:?}", target_dir))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_account_operations() -> Result<()> {
        let tmp = tempdir()?;
        let tmp_path = tmp.path().to_string_lossy().to_string();
        unsafe { std::env::set_var("GEMINI_HOME_OVERRIDE", &tmp_path); }

        let gemini_dir = config::get_gemini_dir()?;
        let accounts_dir = config::get_accounts_dir()?;
        fs::create_dir_all(&gemini_dir)?;

        // Setup mock cred files
        fs::write(gemini_dir.join("oauth_creds.json"), "{}")?;
        
        // Test save
        save("test-acc")?;
        assert!(accounts_dir.join("test-acc").exists());
        assert!(accounts_dir.join("test-acc").join("oauth_creds.json").exists());

        // Test list
        let accounts = list()?;
        assert_eq!(accounts, vec!["test-acc"]);

        // Test switch
        fs::remove_file(gemini_dir.join("oauth_creds.json"))?;
        switch("test-acc")?;
        assert!(gemini_dir.join("oauth_creds.json").exists());

        // Test delete
        delete("test-acc")?;
        assert!(!accounts_dir.join("test-acc").exists());

        Ok(())
    }
}
