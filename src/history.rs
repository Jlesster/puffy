use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

pub struct LaunchHistory {
    launches: HashMap<String, LaunchInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
struct LaunchInfo {
    count: u32,
    last_launch: u64,
}

impl LaunchHistory {
    pub fn new() -> Self {
        Self::load().unwrap_or_else(|_| Self {
            launches: HashMap::new(),
        })
    }

    pub fn record_launch(&mut self, exec: &str) {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let entry = self.launches.entry(exec.to_string()).or_insert(LaunchInfo {
            count: 0,
            last_launch: now,
        });

        entry.count += 1;
        entry.last_launch = now;

        let _ = self.save();
    }

    pub fn get_frecency_score(&self, exec: &str) -> i32 {
        if let Some(info) = self.launches.get(exec) {
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            let age_hours = (now - info.last_launch) / 3600;
            let recency_bonus = if age_hours < 1 {
                500
            } else if age_hours < 24 {
                300
            } else if age_hours < 168 {
                100
            } else {
                0
            };
            (info.count as i32 * 10) + recency_bonus
        } else {
            0
        }
    }

    fn save(&self) -> Result<(), Box<dyn Error>> {
        let path = Self::history_path()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let content = serde_json::to_string_pretty(&self.launches)?;
        fs::write(&path, content)?;
        Ok(())
    }

    fn load() -> Result<Self, Box<dyn Error>> {
        let path = Self::history_path()?;
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            let launches = serde_json::from_str(&content)?;
            Ok(Self { launches })
        } else {
            Err("No history file".into())
        }
    }

    fn history_path() -> Result<PathBuf, Box<dyn Error>> {
        let data_dir = dirs::data_local_dir().ok_or("Could not determine data dir")?;
        Ok(data_dir.join("wofi-launcher").join("history.json"))
    }
}
