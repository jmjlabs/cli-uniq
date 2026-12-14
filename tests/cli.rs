use assert_cmd::Command;
use tempfile::NamedTempFile;

#[test]
fn deduplicates_and_writes_optional_output_file() {
    let out_file = NamedTempFile::new().unwrap();
    Command::cargo_bin("cli-uniq")
        .unwrap()
        .args(["-u", "-", out_file.path().to_str().unwrap()])
        .write_stdin("a\na\nb\nc\nc\nd\n")
        .assert()
        .success();

    let content = std::fs::read_to_string(out_file.path()).unwrap();
    assert_eq!(content, "b\nd\n");
}
