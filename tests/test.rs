mod utils;
use std::fs;
use utils::{assert_success, run_pattern_mover};

#[test]
fn test_match_and_move_flow() {
    let test_dir = "target/tmp_test_flow";
    let test_from = format!("{}/from", test_dir);
    let test_to = format!("{}/to", test_dir);
    let test_config_path = format!("{}/config.toml", test_dir);

    let _ = fs::remove_dir_all(test_dir);
    fs::create_dir_all(&test_from).unwrap();
    fs::create_dir_all(&test_to).unwrap();

    // テストファイル作成
    fs::write(format!("{}/doc1.txt", test_from), "hello doc1").unwrap();
    fs::write(format!("{}/image1.png", test_from), "png data").unwrap();
    fs::write(format!("{}/image2.jpg", test_from), "jpg data").unwrap();
    fs::write(format!("{}/note.md", test_from), "markdown").unwrap();

    // 設定ファイル作成
    let config_content = format!(
        r#"
[txt_rule]
match_mode = "normal"
from = "{test_from}/doc1.txt"
to = "{test_to}/doc1.txt"

[images]
match_mode = "glob"
from = "{test_from}"
pattern = ["png", "jpg"]
to = "{test_to}/images"

[markdowns]
match_mode = "regex"
from = "{test_from}"
pattern = [".*\\.md$"]
to = "{test_to}/md"
"#
    );
    fs::write(&test_config_path, config_content).unwrap();

    // 1. match コマンドを実行して、正しくマッチすることを確認
    let match_output = run_pattern_mover(&test_config_path, &["match"]);
    assert_success(&match_output);
    let match_stdout = String::from_utf8_lossy(&match_output.stdout);
    assert!(match_stdout.contains("doc1.txt"));
    assert!(match_stdout.contains("image1.png"));
    assert!(match_stdout.contains("image2.jpg"));
    assert!(match_stdout.contains("note.md"));

    // 2. move コマンドを実行して、実際にファイルが移動することを確認
    let move_output = run_pattern_mover(&test_config_path, &["move"]);
    assert_success(&move_output);

    // 移動後のファイル存在確認
    assert!(fs::metadata(format!("{}/doc1.txt", test_to)).is_ok());
    assert!(fs::metadata(format!("{}/images/image1.png", test_to)).is_ok());
    assert!(fs::metadata(format!("{}/images/image2.jpg", test_to)).is_ok());
    assert!(fs::metadata(format!("{}/md/note.md", test_to)).is_ok());

    // 移動元からファイルが消えていることを確認
    assert!(fs::metadata(format!("{}/doc1.txt", test_from)).is_err());
    assert!(fs::metadata(format!("{}/image1.png", test_from)).is_err());
    assert!(fs::metadata(format!("{}/image2.jpg", test_from)).is_err());
    assert!(fs::metadata(format!("{}/note.md", test_from)).is_err());

    // クリーンアップ
    let _ = fs::remove_dir_all(test_dir);
}

#[test]
fn test_glob_in_from_and_specific_rule_selection() {
    let test_dir = "target/tmp_test_glob_from";
    let test_from = format!("{}/from", test_dir);
    let test_to = format!("{}/to", test_dir);
    let test_config_path = format!("{}/config.toml", test_dir);

    let _ = fs::remove_dir_all(test_dir);
    fs::create_dir_all(&test_from).unwrap();
    fs::create_dir_all(&test_to).unwrap();

    fs::write(format!("{}/a.log", test_from), "log a").unwrap();
    fs::write(format!("{}/b.log", test_from), "log b").unwrap();
    fs::write(format!("{}/c.txt", test_from), "txt c").unwrap();

    let config_content = format!(
        r#"
[logs]
match_mode = "glob"
from = "{test_from}/*.log"
to = "{test_to}/logs"

[other]
match_mode = "normal"
from = "{test_from}/c.txt"
to = "{test_to}/c.txt"
"#
    );
    fs::write(&test_config_path, config_content).unwrap();

    // logs ルールのみ指定して move を実行
    let move_output = run_pattern_mover(&test_config_path, &["move", "logs"]);
    assert_success(&move_output);

    // .log ファイルのみ移動され、c.txt は移動元に残っていることを確認
    assert!(fs::metadata(format!("{}/logs/a.log", test_to)).is_ok());
    assert!(fs::metadata(format!("{}/logs/b.log", test_to)).is_ok());
    assert!(fs::metadata(format!("{}/from/c.txt", test_dir)).is_ok());
    assert!(fs::metadata(format!("{}/to/c.txt", test_dir)).is_err());

    // クリーンアップ
    let _ = fs::remove_dir_all(test_dir);
}

#[test]
fn test_skip_already_existing_file() {
    let test_dir = "target/tmp_test_skip";
    let test_from = format!("{}/from", test_dir);
    let test_to = format!("{}/to", test_dir);
    let test_config_path = format!("{}/config.toml", test_dir);

    let _ = fs::remove_dir_all(test_dir);
    fs::create_dir_all(&test_from).unwrap();
    fs::create_dir_all(&test_to).unwrap();

    // 移動元と移動先に同じファイル名を用意
    fs::write(format!("{}/file.txt", test_from), "from content").unwrap();
    fs::write(format!("{}/file.txt", test_to), "to content").unwrap();

    let config_content = format!(
        r#"
[dup_rule]
match_mode = "normal"
from = "{test_from}/file.txt"
to = "{test_to}/file.txt"
"#
    );
    fs::write(&test_config_path, config_content).unwrap();

    let move_output = run_pattern_mover(&test_config_path, &["move"]);
    assert_success(&move_output);

    // 既存ファイルが上書きされず保持され、移動元もそのまま残っていることを確認
    assert_eq!(
        fs::read_to_string(format!("{}/file.txt", test_to)).unwrap(),
        "to content"
    );
    assert!(fs::metadata(format!("{}/file.txt", test_from)).is_ok());

    let _ = fs::remove_dir_all(test_dir);
}
