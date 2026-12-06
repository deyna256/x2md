#![cfg(target_os = "linux")]

use std::{env, process::Command};
use x2md::{ConversionError, FileFormat, Ocr, convert};

#[test]
fn handles_wide_tables_without_aborting_under_a_memory_limit() {
    if env::var_os("X2MD_HTML_MEMORY_TEST").is_some() {
        for (columns, rows) in [(8000, 8000), (1000, 50_000)] {
            let header = "<th>x</th>".repeat(columns);
            let cells = "<td>x</td>".repeat(columns);
            let rows = "<tr><td>x</td></tr>".repeat(rows);
            for html in [
                format!("<table><tr>{header}</tr>{rows}</table>"),
                format!("<table><tr><th>x</th></tr>{rows}<tr>{cells}</tr></table>"),
            ] {
                assert!(matches!(
                    convert(html.as_bytes(), FileFormat::Html, Ocr::default()),
                    Err(ConversionError::InvalidDocument(reason)) if reason.contains("table"),
                ));
            }
        }
        return;
    }

    let output = Command::new("sh")
        .args([
            "-c",
            "set -e\nulimit -c 0\nulimit -v 262144\nexec \"$@\"",
            "html-memory-test",
        ])
        .arg(env::current_exe().unwrap())
        .args([
            "--exact",
            "handles_wide_tables_without_aborting_under_a_memory_limit",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("X2MD_HTML_MEMORY_TEST", "1")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "HTML conversion process failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}
