use std::{collections::HashSet, env, error::Error, fs, io, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("e2e/fixtures");
    let out = env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    for (directory, extension, format) in [
        ("csv", "csv", "Csv"),
        ("html", "html", "Html"),
        ("markdown", "md", "Markdown"),
        ("tsv", "tsv", "Tsv"),
        ("txt", "txt", "Txt"),
    ] {
        let path = root.join(directory);
        println!("cargo:rerun-if-changed={}", path.display());
        let cases = discover_cases(&path)?;
        let mut code = String::new();
        for (case, name) in cases {
            let input = format!("/e2e/fixtures/{directory}/{case}/input.{extension}");
            code.push_str(&format!(
                "#[test]\nfn {name}() {{\n    crate::support::assert_golden(concat!(env!(\"CARGO_MANIFEST_DIR\"), {input:?}), x2md::FileFormat::{format});\n}}\n"
            ));
        }
        fs::write(Path::new(&out).join(format!("e2e_{directory}.rs")), code)?;
    }
    Ok(())
}

pub(crate) fn discover_cases(directory: &Path) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let mut cases = Vec::new();
    let mut names = HashSet::new();
    let entries = fs::read_dir(directory).map_err(|error| {
        io::Error::other(format!(
            "Could not read fixture directory {}: {error}",
            directory.display()
        ))
    })?;
    for entry in entries {
        let entry = entry.map_err(|error| {
            io::Error::other(format!(
                "Could not read an entry in fixture directory {}: {error}",
                directory.display()
            ))
        })?;
        if !entry
            .file_type()
            .map_err(|error| {
                io::Error::other(format!(
                    "Could not inspect fixture path {}: {error}",
                    entry.path().display()
                ))
            })?
            .is_dir()
        {
            continue;
        }
        let case = entry.file_name().into_string().map_err(|name| {
            io::Error::other(format!(
                "Invalid fixture name in {}: {name:?}",
                directory.display()
            ))
        })?;
        let name = test_name(&case)?;
        if !names.insert(name.clone()) {
            return Err(format!("Duplicate test name {name} in {}", directory.display()).into());
        }
        cases.push((case, name));
    }
    if cases.is_empty() && !directory.join(".gitkeep").is_file() {
        return Err(format!("No fixtures in {}", directory.display()).into());
    }
    cases.sort_unstable();
    Ok(cases)
}

pub(crate) fn test_name(case: &str) -> Result<String, Box<dyn Error>> {
    let mut bytes = case.bytes();
    let valid = bytes.next().is_some_and(|c| c.is_ascii_lowercase())
        && bytes.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
    let name = case.replace('-', "_");
    const KEYWORDS: &[&str] = &[
        "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
        "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
        "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
        "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type",
        "typeof", "union", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
    ];
    if !valid || KEYWORDS.contains(&name.as_str()) {
        return Err(format!("Invalid fixture name {case:?}: expected a non-keyword lowercase name starting with a letter, using only letters, digits and hyphens").into());
    }
    Ok(name)
}
