#[allow(dead_code)]
#[path = "../e2e/build.rs"]
mod generator;

#[test]
fn discovers_sorted_cases_and_rejects_empty_directories() {
    let temp = tempfile::tempdir().unwrap();
    assert!(generator::discover_cases(temp.path()).is_err());
    std::fs::create_dir(temp.path().join("z-last")).unwrap();
    std::fs::create_dir(temp.path().join("a-first")).unwrap();
    assert_eq!(
        generator::discover_cases(temp.path()).unwrap(),
        [
            ("a-first".into(), "a_first".into()),
            ("z-last".into(), "z_last".into())
        ]
    );
    std::fs::rename(temp.path().join("a-first"), temp.path().join("b-next")).unwrap();
    std::fs::remove_dir(temp.path().join("z-last")).unwrap();
    assert_eq!(
        generator::discover_cases(temp.path()).unwrap(),
        [("b-next".into(), "b_next".into())]
    );
}

#[test]
fn reports_the_path_of_a_missing_fixture_directory() {
    let temp = tempfile::tempdir().unwrap();
    let missing = temp.path().join("missing-format");
    let error = generator::discover_cases(&missing).unwrap_err().to_string();

    assert!(error.contains(&missing.display().to_string()), "{error}");
}

#[test]
fn rejects_invalid_fixture_names() {
    for name in [
        "", "1-case", "Bad-name", "bad_name", "match", "gen", "abstract", "macro",
    ] {
        assert!(generator::test_name(name).is_err(), "accepted {name:?}");
    }
    assert_eq!(
        generator::test_name("english-notes").unwrap(),
        "english_notes"
    );
}

#[test]
fn allows_empty_scaffold_directories() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join(".gitkeep"), "").unwrap();
    assert!(generator::discover_cases(temp.path()).unwrap().is_empty());
}
