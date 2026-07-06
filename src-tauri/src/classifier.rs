use crate::everything::SOFTWARE_RULES;
use crate::models::HonorCategory;
use std::collections::BTreeSet;

pub fn classify_path(path: &str) -> Option<HonorCategory> {
    let lower = path.to_ascii_lowercase();
    SOFTWARE_RULES
        .iter()
        .filter_map(|rule| {
            rule.terms
                .iter()
                .filter(|term| lower.contains(term.as_str()))
                .map(|term| (term.len(), rule.category))
                .max_by_key(|(len, _)| *len)
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, category)| category)
}

pub fn extract_versions(paths: &[String]) -> Vec<String> {
    let mut versions = BTreeSet::new();

    for path in paths {
        let bytes = path.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            if bytes[index].is_ascii_digit() {
                let start = index;
                index += 1;
                let mut dot_count = 0;
                while index < bytes.len() && (bytes[index].is_ascii_digit() || bytes[index] == b'.')
                {
                    if bytes[index] == b'.' {
                        dot_count += 1;
                    }
                    index += 1;
                }

                if dot_count >= 1 {
                    let candidate = path[start..index].trim_end_matches('.');
                    if candidate
                        .split('.')
                        .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
                        && !candidate.starts_with("0.0.")
                    {
                        versions.insert(candidate.to_string());
                    }
                }
            } else {
                index += 1;
            }
        }
    }

    let mut versions = versions.into_iter().collect::<Vec<_>>();
    versions.sort_by_key(|version| {
        version
            .split('.')
            .map(|part| part.parse::<u32>().unwrap_or(0))
            .collect::<Vec<_>>()
    });
    versions
}
