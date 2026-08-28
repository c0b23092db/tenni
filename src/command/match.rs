use crate::command::utils::{collect_matches, get_target_rules};
use crate::config::Config;
use anyhow::Result;

/// Match コマンドの処理（マッチするファイル一覧を表示）
pub fn process_match(config: &Config, rules: Option<Vec<String>>) -> Result<()> {
    let target_rules = get_target_rules(config, rules.as_deref());

    let mut total_matched = 0;
    for (name, rule) in target_rules {
        println!("[Rule: {}]", name);
        match collect_matches(&rule) {
            Ok(matches) => {
                if matches.is_empty() {
                    println!("  No matching files.");
                } else {
                    for (src, dst) in &matches {
                        println!("  {} -> {}", src.display(), dst.display());
                    }
                    println!("  Matched {} file(s).", matches.len());
                    total_matched += matches.len();
                }
            }
            Err(err) => {
                if rule.check {
                    eprintln!("  Error: {}", err);
                }
            }
        }
    }
    println!("Total matched: {} file(s).", total_matched);
    Ok(())
}
