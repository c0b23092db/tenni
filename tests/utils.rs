use std::{
    fs,
    process::{Command, Output},
};

/// Run pattern_mover with the given config path and arguments, returning the output.
#[allow(dead_code)]
pub fn run_pattern_mover(config_path: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tnn"))
        .args(["--config", config_path])
        .args(args)
        .output()
        .expect("Failed to Run: tnn")
}

#[allow(dead_code)]
pub fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "tnn failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[allow(dead_code)]
pub fn remove_file_if_exists(path: &str) {
    let _ = fs::remove_file(path);
}
