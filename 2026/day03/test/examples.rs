// AI-generated
use std::{fs, process::Command};

fn run_example(fixture: &str, expected: &str) {
    let temp_dir = std::env::temp_dir().join(format!(
        "day03-example1-test-{}-{}",
        std::process::id(),
        fixture
    ));
    let temp_resources = temp_dir.join("resources");
    fs::create_dir_all(&temp_resources).expect("should create temporary resources");
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join(fixture),
        temp_resources.join("example1.txt"),
    )
    .expect("should copy fixture");

    let output = Command::new(env!("CARGO_BIN_EXE_day03"))
        .current_dir(&temp_dir)
        .output()
        .expect("program should run");

    fs::remove_dir_all(&temp_dir).expect("should remove temporary resources");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout)
            .expect("stdout should be UTF-8")
            .trim(),
        expected
    );
}

#[test]
fn example1_1_prints_one() {
    run_example("example1_1.txt", "1");
}

#[test]
fn example1_2_prints_one() {
    run_example("example1_2.txt", "1");
}

#[test]
fn example1_3_prints_one() {
    run_example("example1_3.txt", "1");
}

#[test]
fn example1_4_prints_one() {
    run_example("example1_4.txt", "1");
}

#[test]
fn example2_1_prints_two() {
    run_example("example2_1.txt", "2");
}

#[test]
fn example2_2_prints_two() {
    run_example("example2_2.txt", "2");
}

#[test]
fn example2_3_prints_two() {
    run_example("example2_3.txt", "2");
}

#[test]
fn example2_4_prints_two() {
    run_example("example2_4.txt", "2");
}

#[test]
fn example5_1_prints_five() {
    run_example("example5_1.txt", "5");
}

#[test]
fn example30_1_prints_thirty() {
    run_example("example30_1.txt", "30");
}