use crate::config::{Config, MatchMode, Rule};
use anyhow::{Context, Result};
use glob::{MatchOptions, Pattern};
use regex::Regex;
use std::path::{Path, PathBuf};

/// 設定から対象ルールのリストを取得する
pub fn get_target_rules<'a>(
    config: &'a Config,
    rules: Option<&[String]>,
) -> Vec<(&'a String, &'a Rule)> {
    if let Some(rule_names) = rules {
        let mut list = Vec::new();
        for name in rule_names {
            if let Some((k, rule)) = config.rules.get_key_value(name) {
                list.push((k, rule));
            } else {
                eprintln!("Rule not found: {}", name);
            }
        }
        list
    } else {
        config.rules.iter().collect()
    }
}

/// ルールに基づき、移動対象の (src_path, dst_path) の一覧を取得
pub fn collect_matches(rule: &Rule) -> Result<Vec<(PathBuf, PathBuf)>> {
    let from_expanded = shellexpand::tilde(&rule.from).to_string();
    let to_expanded = shellexpand::tilde(&rule.to).to_string();
    let to_path = PathBuf::from(&to_expanded);

    match rule.match_mode {
        MatchMode::Normal => {
            let from_path = PathBuf::from(&from_expanded);
            if !from_path.exists() {
                anyhow::bail!("Not Exist: {}", from_path.display());
            }
            let destination = calculate_destination(&from_path, &to_path)?;
            Ok(vec![(from_path, destination)])
        }
        MatchMode::Glob => {
            let mut matches = Vec::new();
            let from_path = PathBuf::from(&from_expanded);

            if let Some(patterns) = &rule.pattern {
                if from_path.is_dir() {
                    let mut glob_patterns = Vec::new();
                    for p in patterns {
                        let pat_str = if p.contains('*') || p.contains('?') || p.contains('[') {
                            p.clone()
                        } else if p.starts_with('.') {
                            format!("*{}", p)
                        } else {
                            format!("*.{}", p)
                        };
                        let pat = Pattern::new(&pat_str)
                            .with_context(|| format!("Invalid glob pattern: {}", p))?;
                        glob_patterns.push(pat);
                    }

                    for entry in std::fs::read_dir(&from_path).with_context(|| {
                        format!("Failed to read directory: {}", from_path.display())
                    })? {
                        let entry = entry?;
                        let path = entry.path();
                        if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                            let options = MatchOptions {
                                case_sensitive: false,
                                ..Default::default()
                            };
                            if glob_patterns
                                .iter()
                                .any(|pat| pat.matches_with(file_name, options))
                            {
                                let dst = to_path.join(file_name);
                                matches.push((path, dst));
                            }
                        }
                    }
                } else if from_path.exists() {
                    let dst = calculate_destination(&from_path, &to_path)?;
                    matches.push((from_path, dst));
                } else {
                    anyhow::bail!("Not Exist: {}", from_path.display());
                }
            } else if from_expanded.contains('*')
                || from_expanded.contains('?')
                || from_expanded.contains('[')
            {
                for entry in glob::glob(&from_expanded)
                    .with_context(|| format!("Invalid glob pattern in from: {}", from_expanded))?
                {
                    let src = entry?;
                    if let Some(file_name) = src.file_name() {
                        let dst = to_path.join(file_name);
                        matches.push((src, dst));
                    }
                }
            } else if from_path.exists() {
                let dst = calculate_destination(&from_path, &to_path)?;
                matches.push((from_path, dst));
            } else {
                anyhow::bail!("Not Exist: {}", from_path.display());
            }
            Ok(matches)
        }
        MatchMode::Regex => {
            let mut matches = Vec::new();
            let from_path = PathBuf::from(&from_expanded);

            let patterns = rule.pattern.as_ref().cloned().unwrap_or_default();
            let regexes: Vec<Regex> = patterns
                .iter()
                .map(|p| Regex::new(p).with_context(|| format!("Invalid regex: {}", p)))
                .collect::<Result<_, _>>()?;

            if from_path.is_dir() {
                for entry in std::fs::read_dir(&from_path)
                    .with_context(|| format!("Failed to read directory: {}", from_path.display()))?
                {
                    let entry = entry?;
                    let path = entry.path();
                    if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                        let is_match = if regexes.is_empty() {
                            true
                        } else {
                            regexes.iter().any(|re| re.is_match(file_name))
                        };

                        if is_match {
                            let dst = to_path.join(file_name);
                            matches.push((path, dst));
                        }
                    }
                }
            } else if from_path.exists() {
                if let Some(file_name) = from_path.file_name().and_then(|n| n.to_str()) {
                    let is_match = if regexes.is_empty() {
                        true
                    } else {
                        regexes.iter().any(|re| re.is_match(file_name))
                    };
                    if is_match {
                        let dst = calculate_destination(&from_path, &to_path)?;
                        matches.push((from_path, dst));
                    }
                }
            } else {
                anyhow::bail!("Not Exist: {}", from_path.display());
            }
            Ok(matches)
        }
    }
}

/// 移動先パスの計算
pub fn calculate_destination(from: &Path, to: &Path) -> Result<PathBuf> {
    if to.is_dir() || to.to_string_lossy().ends_with('/') || to.to_string_lossy().ends_with('\\') {
        let file_name = from
            .file_name()
            .with_context(|| format!("Failed to get file name: {}", from.display()))?;
        Ok(to.join(file_name))
    } else {
        Ok(to.to_path_buf())
    }
}

/// 単一ファイルの移動処理
pub fn move_file(src: &Path, dst: &Path) -> Result<bool> {
    if dst.exists() {
        eprintln!("  Skip (already exists): {}", dst.display());
        return Ok(false);
    }
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
    }
    if std::fs::rename(src, dst).is_err() {
        if src.is_file() {
            std::fs::copy(src, dst).with_context(|| {
                format!("Failed to copy: {} -> {}", src.display(), dst.display())
            })?;
            std::fs::remove_file(src)
                .with_context(|| format!("Failed to remove source: {}", src.display()))?;
        } else if src.is_dir() {
            anyhow::bail!(
                "Failed to move directory: {} -> {}",
                src.display(),
                dst.display()
            );
        }
    }
    println!("  {} -> {}", src.display(), dst.display());
    Ok(true)
}
