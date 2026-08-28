use crate::command::utils::{collect_matches, get_target_rules, move_file};
use crate::config::Config;
use anyhow::Result;

/// Move コマンドの処理（ファイル移動を実行）
pub fn process_move(config: &Config, rules: Option<Vec<String>>) -> Result<()> {
    let target_rules = get_target_rules(config, rules.as_deref());

    let mut total_moved = 0;
    let mut total_skipped = 0;

    for (name, rule) in target_rules {
        println!("[Rule: {}]", name);
        match collect_matches(&rule) {
            Ok(matches) => {
                let mut moved_count = 0;
                let mut skipped_count = 0;
                for (src, dst) in matches {
                    match move_file(&src, &dst) {
                        Ok(true) => moved_count += 1,
                        Ok(false) => skipped_count += 1,
                        Err(err) => {
                            if rule.check {
                                eprintln!("  Failed to move {}: {}", src.display(), err);
                            }
                        }
                    }
                }
                println!(
                    "  Moved {} file(s), Skipped {}.",
                    moved_count, skipped_count
                );
                total_moved += moved_count;
                total_skipped += skipped_count;
            }
            Err(err) => {
                if rule.check {
                    eprintln!("  Error: {}", err);
                }
            }
        }
    }
    println!(
        "Total moved: {} file(s), Total skipped: {}.",
        total_moved, total_skipped
    );
    Ok(())
}
