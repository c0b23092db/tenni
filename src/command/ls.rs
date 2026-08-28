use crate::config::Config;

/// Check: 設定ファイルのルール内容
pub fn check_rule(config: &Config, rules: Option<Vec<String>>) {
    if let Some(rules) = rules {
        for rule in rules {
            if let Some(rule_config) = config.rules.get(&rule) {
                println!("from: {}", rule_config.from);
                println!("to: {}", rule_config.to);
                if let Some(patterns) = &rule_config.pattern {
                    println!("patterns:");
                    for pattern in patterns {
                        println!("\t{}", pattern);
                    }
                }
            }
        }
    } else {
        for rule_name in config.rules.keys() {
            println!("{}", rule_name);
        }
    }
}
