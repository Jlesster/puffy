use crate::app::{self, AppEntry};
use crate::history::LaunchHistory;

pub fn fuzzy_search_with_history(
    query: &str,
    apps: &[AppEntry],
    history: &LaunchHistory,
) -> Vec<usize> {
    let query_lower = query.to_lowercase();

    let mut scored_indices: Vec<(usize, i32)> = apps
        .iter()
        .enumerate()
        .filter_map(|(idx, app)| {
            let mut score = calculate_score(&query_lower, app);

            score += history.get_frecency_score(&app.exec);

            if score > 0 { Some((idx, score)) } else { None }
        })
        .collect();

    scored_indices.sort_by(|a, b| b.1.cmp(&a.1));
    scored_indices.into_iter().map(|(idx, _)| idx).collect()
}

pub fn fuzzy_search(query: &str, apps: &[AppEntry]) -> Vec<usize> {
    let query_lower = query.to_lowercase();

    let mut scored_indices: Vec<(usize, i32)> = apps
        .iter()
        .enumerate()
        .filter_map(|(idx, app)| {
            let score = calculate_score(&query_lower, app);
            if score > 0 { Some((idx, score)) } else { None }
        })
        .collect();

    scored_indices.sort_by(|a, b| b.1.cmp(&a.1));
    scored_indices.into_iter().map(|(idx, _)| idx).collect()
}

fn calculate_score(query: &str, app: &AppEntry) -> i32 {
    let name_lower = app.name.to_lowercase();
    let desc_lower = app.description.to_lowercase();

    let mut score = 0;

    if name_lower.contains(query) {
        score += 1000;

        if name_lower.starts_with(query) {
            score += 500;
        }
    }
    if fuzzy_match(query, &name_lower) {
        score += 500;
    }

    if desc_lower.contains(query) {
        score += 100;
    }

    if fuzzy_match(query, &desc_lower) {
        score += 100;
    }

    for category in &app.categories {
        if category.to_lowercase().contains(query) {
            score += 50;
        }
    }
    score
}

fn fuzzy_match(pattern: &str, text: &str) -> bool {
    let mut pattern_chars = pattern.chars().peekable();
    let mut text_chars = text.chars();

    while let Some(&p) = pattern_chars.peek() {
        let mut found = false;
        for t in text_chars.by_ref() {
            if p == t {
                pattern_chars.next();
                found = true;
                break;
            }
        }
        if !found {
            return false;
        }
    }
    pattern_chars.peek().is_none()
}
