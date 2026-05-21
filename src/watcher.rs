use crate::{account_manager, config, usage_tracker};
use anyhow::Result;
use glob::glob;
use notify_rust::Notification;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
use std::time::Duration;
use tokio::time::sleep;

pub async fn run() -> Result<()> {
    print_header();
    print_status()?;

    println!("\n👁️  Watching Gemini CLI logs for quota errors...");
    let mut file_positions: HashMap<String, u64> = HashMap::new();

    loop {
        if let Err(e) = scan_logs(&mut file_positions).await {
            eprintln!("Error scanning logs: {}", e);
        }
        sleep(Duration::from_secs(5)).await;
    }
}

fn print_header() {
    println!("╔══════════════════════════════════════════════════╗");
    println!("║     Gemini Account Switcher — Watcher (Rust)     ║");
    println!("╚══════════════════════════════════════════════════╝");
}

fn print_status() -> Result<()> {
    let current = usage_tracker::get_current()?.unwrap_or_else(|| "None".to_string());
    println!("\n👤 Current account: {}", current);
    
    println!("\n📊 Today's usage:");
    let all_usage = usage_tracker::get_all_usage()?;
    if all_usage.is_empty() {
        println!("   No usage recorded yet.");
    } else {
        let mut sorted: Vec<_> = all_usage.iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(b.0));
        for (name, usage) in sorted {
            let status = if usage.is_exhausted { "EXHAUSTED" } else { "OK" };
            println!("   {}: {} requests — {}", name, usage.daily_requests, status);
        }
    }
    Ok(())
}

async fn scan_logs(file_positions: &mut HashMap<String, u64>) -> Result<()> {
    let log_dir = config::get_log_dir()?;
    let pattern = format!("{}/*/logs.json", log_dir.to_string_lossy());

    for entry in glob(&pattern)? {
        let path = entry?;
        let path_str = path.to_string_lossy().to_string();
        
        let mut file = File::open(&path)?;
        let metadata = file.metadata()?;
        let current_size = metadata.len();
        
        let last_pos = *file_positions.get(&path_str).unwrap_or(&0);
        
        if current_size > last_pos {
            file.seek(SeekFrom::Start(last_pos))?;
            let reader = BufReader::new(file);
            
            for line in reader.lines() {
                let line = line?;
                if line.contains("RESOURCE_EXHAUSTED") {
                    handle_exhaustion().await?;
                    break;
                }
            }
            file_positions.insert(path_str, current_size);
        } else if current_size < last_pos {
            file_positions.insert(path_str, 0);
        }
    }

    Ok(())
}

async fn handle_exhaustion() -> Result<()> {
    let current = usage_tracker::get_current()?.unwrap_or_else(|| "unknown".to_string());
    
    // Mark current as exhausted
    if current != "unknown" {
        let usage = usage_tracker::get_usage(&current)?;
        if !usage.is_exhausted {
            usage_tracker::mark_exhausted(&current)?;
            println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("  ⚠️  QUOTA EXHAUSTED: {}", current);
            
            Notification::new()
                .summary("Gemini Quota Exhausted")
                .body(&format!("Account '{}' reached its limit.", current))
                .icon("error")
                .show()?;
        }
    }

    // Find best candidate
    if let Some((best_name, best_usage)) = usage_tracker::get_best_available()? {
        println!("  Switch to: {} ({} requests used today)", best_name, best_usage.daily_requests);
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        print!("  Switch now? (y/n): ");
        let _ = std::io::stdout().flush();

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        
        if input.trim().to_lowercase() == "y" {
            account_manager::switch(&best_name)?;
            println!("  ✅ Switched to {}. Please restart your Gemini CLI session.", best_name);
            Notification::new()
                .summary("Account Switched")
                .body(&format!("Now using account '{}'.", best_name))
                .show()?;
        } else {
            println!("  ❌ Switch cancelled.");
        }
    } else {
        println!("  ❌ No available accounts found with remaining quota.");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    }
    
    Ok(())
}
