use std::error::Error;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::app::AppEntry;
use crate::desktop_entry::parse_desktop_entry;

pub fn discover_applications() -> Result<Vec<AppEntry>, Box<dyn Error>> {
    let mut apps = Vec::new();

    let search_paths = vec![
        "/usr/share/applications/",
        "/usr/local/share/applications/",
        "~/.local/share/applications/",
    ];

    for path in search_paths {
        let expanded_path = shellexpand::tilde(path).to_string();
        let path = PathBuf::from(expanded_path);

        if !path.exists() {
            continue;
        }

        for entry in WalkDir::new(path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("desktop") {
                if let Ok(app) = parse_desktop_entry(path) {
                    if !app.name.is_empty() && !app.exec.is_empty() {
                        apps.push(app);
                    }
                }
            }
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    Ok(apps)
}
