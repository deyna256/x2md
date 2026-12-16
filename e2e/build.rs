use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

struct Format {
    directory: &'static str,
    input_name: &'static str,
    file_format: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
struct Case {
    directory: String,
    test_name: String,
}

const FORMATS: &[Format] = &[Format {
    directory: "pptx",
    input_name: "input.pptx",
    file_format: "Pptx",
}];

fn test_name(directory: &str) -> Result<String, Box<dyn Error>> {
    let mut bytes = directory.bytes();
    if !matches!(bytes.next(), Some(b'a'..=b'z'))
        || !bytes.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(format!("invalid case name {directory:?}: use lowercase ASCII letters, digits and hyphens, beginning with a letter").into());
    }
    let name = directory.replace('-', "_");
    const KEYWORDS: &[&str] = &[
        "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
        "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
        "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
        "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type",
        "typeof", "union", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
    ];
    if KEYWORDS.contains(&name.as_str()) {
        return Err(format!("invalid case name {directory:?}: {name:?} is a Rust keyword").into());
    }
    Ok(name)
}

fn discover_cases(path: &Path) -> Result<Vec<Case>, Box<dyn Error>> {
    let entries = fs::read_dir(path)
        .map_err(|error| format!("cannot read fixture directory {}: {error}", path.display()))?;
    let mut cases = Vec::new();
    let mut names = BTreeMap::new();
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot read entry in {}: {error}", path.display()))?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let directory = entry
            .file_name()
            .into_string()
            .map_err(|name| format!("non-UTF-8 case name {name:?} in {}", path.display()))?;
        let test_name = test_name(&directory)?;
        if let Some(previous) = names.insert(test_name.clone(), directory.clone()) {
            return Err(format!(
                "case names {previous:?} and {directory:?} in {} both map to {test_name:?}",
                path.display()
            )
            .into());
        }
        cases.push(Case {
            directory,
            test_name,
        });
    }
    if cases.is_empty() {
        return Err(format!("no fixture cases found in {}", path.display()).into());
    }
    cases.sort_by(|a, b| a.directory.cmp(&b.directory));
    Ok(cases)
}

fn generate_tests(format: &Format, cases: &[Case]) -> String {
    let mut result = String::new();
    for case in cases {
        let path = format!(
            "{}/{}/{}",
            format.directory, case.directory, format.input_name
        );
        result.push_str(&format!("#[test]\nfn {}() {{\n    crate::support::assert_golden({path:?}, x2md::FileFormat::{});\n}}\n", case.test_name, format.file_format));
    }
    result
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=e2e/build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    let root =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("missing CARGO_MANIFEST_DIR")?)
            .join("e2e/fixtures");
    for format in FORMATS {
        let path = root.join(format.directory);
        println!("cargo:rerun-if-changed={}", path.display());
        let cases = discover_cases(&path)?;
        fs::write(
            out.join(format!("{}.rs", format.directory)),
            generate_tests(format, &cases),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_cases_in_order_after_addition_rename_and_removal() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join("z-last")).unwrap();
        fs::create_dir(temp.path().join("a-first")).unwrap();
        fs::write(temp.path().join("ignored-file"), "not a case").unwrap();
        assert_eq!(
            discover_cases(temp.path()).unwrap(),
            [
                Case {
                    directory: "a-first".into(),
                    test_name: "a_first".into()
                },
                Case {
                    directory: "z-last".into(),
                    test_name: "z_last".into()
                },
            ]
        );
        fs::rename(temp.path().join("a-first"), temp.path().join("b-next")).unwrap();
        fs::remove_dir(temp.path().join("z-last")).unwrap();
        fs::create_dir(temp.path().join("c-new")).unwrap();
        assert_eq!(
            discover_cases(temp.path()).unwrap(),
            [
                Case {
                    directory: "b-next".into(),
                    test_name: "b_next".into()
                },
                Case {
                    directory: "c-new".into(),
                    test_name: "c_new".into()
                },
            ]
        );
    }

    #[test]
    fn reports_missing_and_empty_format_directories() {
        let temp = tempfile::tempdir().unwrap();
        let missing = temp.path().join("missing-format");
        let error = discover_cases(&missing).unwrap_err().to_string();
        assert!(error.contains(&missing.display().to_string()), "{error}");
        let error = discover_cases(temp.path()).unwrap_err().to_string();
        assert!(error.contains("no fixture cases"), "{error}");
        assert!(
            error.contains(&temp.path().display().to_string()),
            "{error}"
        );
    }

    #[test]
    fn validates_case_names_and_rust_keywords() {
        for invalid in [
            "", "1-case", "Bad-name", "bad_name", "тест", "match", "gen", "abstract",
        ] {
            assert!(test_name(invalid).is_err(), "accepted {invalid:?}");
        }
        assert_eq!(test_name("english-notes").unwrap(), "english_notes");
        assert_eq!(test_name("chapter-2").unwrap(), "chapter_2");
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join("Bad-name")).unwrap();
        let error = discover_cases(temp.path()).unwrap_err().to_string();
        assert!(error.contains("Bad-name"), "{error}");
    }

    #[test]
    fn generated_test_preserves_case_path_and_format() {
        let format = Format {
            directory: "odt",
            input_name: "input.odt",
            file_format: "Odt",
        };
        let cases = [Case {
            directory: "english-notes".into(),
            test_name: "english_notes".into(),
        }];
        let generated = generate_tests(&format, &cases);
        assert!(generated.contains("fn english_notes()"));
        assert!(generated.contains("\"odt/english-notes/input.odt\""));
        assert!(generated.contains("x2md::FileFormat::Odt"));
        assert!(generated.contains("crate::support::assert_golden"));
    }
}
