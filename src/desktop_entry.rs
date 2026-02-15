use std::error::Error;
use std::fs;
use std::path::Path;

use crate::app::AppEntry;

pub fn parse_desktop_entry(path: &Path) -> Result<AppEntry, Box<dyn Error>> {
    let content = fs::read_to_string(path)?;

    let mut name = String::new();
    let mut description = String::new();
    let mut exec = String::new();
    let mut icon = None;
    let mut categories = Vec::new();
    let mut no_display = false;
    let mut terminal = false;

    for line in content.lines() {
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = value.trim();

            match key {
                "Name" => name = value.to_string(),
                "GenericName" => {
                    if description.is_empty() {
                        description = value.to_string();
                    }
                }
                "Comment" => description = value.to_string(),
                "Exec" => exec = value.to_string(),
                "Icon" => icon = Some(value.to_string()),
                "Categories" => {
                    categories = value
                        .split(';')
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string())
                        .collect();
                }
                "NoDisplay" => no_display = value == "true",
                "Terminal" => terminal = value == "true",
                _ => {}
            }
        }
    }

    if no_display {
        return Err("NoDisplay is true".into());
    }

    if terminal {
        let term = std::env::var("TERMINAL")
            .or_else(|_| std::env::var("TERM"))
            .unwrap_or_else(|_| "foot".to_string());
        exec = format!("{} -e {}", term, exec);
    }

    Ok(AppEntry {
        name,
        description,
        exec,
        icon,
        categories,
    })
}
