//! Tests for quoting and for editing an existing `.env` file.

use super::*;

#[test]
fn dotenv_assignment_leaves_safe_values_bare() {
    assert_eq!(
        dotenv_assignment("RARCANE_MCP_PORT", "40110").unwrap(),
        "RARCANE_MCP_PORT=40110"
    );
}

#[test]
fn dotenv_assignment_quotes_values_with_spaces() {
    assert_eq!(
        dotenv_assignment("KEY", "two words").unwrap(),
        "KEY=\"two words\""
    );
}

#[test]
fn dotenv_assignment_rejects_newlines() {
    assert!(dotenv_assignment("KEY", "a\nb").is_err());
}

fn merged(existing: &str, settings: &[(&str, &str)]) -> Result<String> {
    let settings: Vec<_> = settings
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    merge(Path::new(".env"), existing, &settings)
}

#[test]
fn merge_keeps_comments_and_settings_it_does_not_manage() {
    let existing =
        "# my notes\nRUST_LOG=debug\nRARCANE_MCP_ALLOWED_HOSTS=nas\n\nRARCANE_MCP_PORT=1\n";
    assert_eq!(
        merged(
            existing,
            &[("RARCANE_MCP_PORT", "2"), ("RARCANE_MCP_TOKEN", "abc")]
        )
        .unwrap(),
        "# my notes\nRUST_LOG=debug\nRARCANE_MCP_ALLOWED_HOSTS=nas\n\nRARCANE_MCP_PORT=2\nRARCANE_MCP_TOKEN=abc\n"
    );
}

#[test]
fn merge_leaves_an_up_to_date_file_exactly_as_it_was() {
    let existing =
        "RARCANE_MCP_SERVER_NAME=\"two words\"\n# RARCANE_MCP_PORT=9\nRARCANE_MCP_PORT=\"2\"\n";
    let settings = [
        ("RARCANE_MCP_SERVER_NAME", "two words"),
        ("RARCANE_MCP_PORT", "2"),
    ];
    assert_eq!(merged(existing, &settings).unwrap(), existing);
}

#[test]
fn merge_keeps_one_line_for_a_setting_that_was_there_twice() {
    assert_eq!(
        merged(
            "RARCANE_MCP_PORT=1\nRUST_LOG=debug\nRARCANE_MCP_PORT=3\n",
            &[("RARCANE_MCP_PORT", "2")]
        )
        .unwrap(),
        "RARCANE_MCP_PORT=2\nRUST_LOG=debug\n"
    );
}

#[test]
fn merge_reads_back_values_with_special_characters() {
    for value in ["a$b", "a\"b", "a'b", "a\\b", "# no comment", " x "] {
        let contents = merged("", &[("RARCANE_MCP_TOKEN", value)]).unwrap();
        let parsed = read(&contents).unwrap();
        assert_eq!(parsed["RARCANE_MCP_TOKEN"], value);
    }
}

#[test]
fn merge_changes_a_line_with_export() {
    assert_eq!(
        merged("export RARCANE_MCP_PORT=1\n", &[("RARCANE_MCP_PORT", "2")]).unwrap(),
        "RARCANE_MCP_PORT=2\n"
    );
}

#[test]
fn merge_refuses_a_file_it_cannot_read() {
    assert!(merged("not a setting\n", &[("RARCANE_MCP_PORT", "2")]).is_err());
}

#[cfg(unix)]
#[test]
fn save_refuses_a_symlink() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::write(&target, "RARCANE_MCP_PORT=1\n").unwrap();
    std::os::unix::fs::symlink(&target, dir.path().join(".env")).unwrap();
    assert!(save(dir.path(), &[("RARCANE_MCP_PORT".into(), "2".into())]).is_err());
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "RARCANE_MCP_PORT=1\n"
    );
}

#[test]
fn bearer_replaces_a_saved_mode_but_is_not_added() {
    let settings = [("RARCANE_MCP_AUTH_MODE".to_owned(), "bearer".to_owned())];
    let path = Path::new(".env");
    assert_eq!(
        merge(
            path,
            "RARCANE_MCP_AUTH_MODE=oauth\nRUST_LOG=debug\n",
            &settings
        )
        .unwrap(),
        "RARCANE_MCP_AUTH_MODE=bearer\nRUST_LOG=debug\n"
    );
    assert_eq!(
        merge(path, "RUST_LOG=debug\n", &settings).unwrap(),
        "RUST_LOG=debug\n"
    );
}
