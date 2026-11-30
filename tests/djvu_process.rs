#![cfg(unix)]

use std::{env, fs, io, path::Path, process::Command};
use x2md::{ConversionError, FileFormat::Djvu, Ocr, OcrMode, convert, convert_to, iter_markdown};

const SCAN: &[u8] = include_bytes!("fixtures/djvu/scan-first.djvu");

#[test]
fn subprocess_scenario() {
    let Ok(scenario) = env::var("X2MD_DJVU_TEST") else {
        return;
    };
    let scratch = env::var_os("TMPDIR").unwrap();
    match scenario.as_str() {
        "missing-renderer" => {
            let error = convert(SCAN, Djvu, Ocr::default()).unwrap_err();
            assert!(matches!(error, ConversionError::BackendUnavailable(s) if s.contains("ddjvu")));
            let off = Ocr {
                mode: OcrMode::Off,
                languages: &[],
            };
            assert!(convert(SCAN, Djvu, off).unwrap().markdown.is_empty());
            let native = include_bytes!("fixtures/djvu/indirect/last.djvu");
            assert!(
                convert(native.as_slice(), Djvu, Ocr::default())
                    .unwrap()
                    .markdown
                    .contains("Последняя")
            );
            let mut pages = iter_markdown(
                include_bytes!("fixtures/djvu/ocr-mixed.djvu").as_slice(),
                Djvu,
                Ocr::default(),
            )
            .unwrap();
            assert!(
                pages
                    .next()
                    .unwrap()
                    .unwrap()
                    .markdown
                    .contains("Экономика")
            );
            drop(pages);
        }
        "missing-ocr" => {
            let error = convert(SCAN, Djvu, Ocr::default()).unwrap_err();
            assert!(
                matches!(error, ConversionError::BackendUnavailable(s) if s.contains("tesseract"))
            );
        }
        "invalid-model" | "failed-renderer" => {
            let error = convert(SCAN, Djvu, Ocr::default()).unwrap_err();
            let ConversionError::BackendFailed(message) = error else {
                panic!("{error}")
            };
            assert!(message.contains("DjVu page 1"));
            assert!(message.contains(if scenario == "invalid-model" {
                "tesseract"
            } else {
                "ddjvu"
            }));
            assert!(!message.contains("PRIVATE_DOCUMENT_TEXT"));
        }
        "failed-writer" => {
            struct Broken;
            impl io::Write for Broken {
                fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                    Err(io::ErrorKind::BrokenPipe.into())
                }
                fn flush(&mut self) -> io::Result<()> {
                    Ok(())
                }
            }
            let path = env::var_os("X2MD_DJVU_INPUT").unwrap();
            let error =
                convert_to(Path::new(&path), Djvu, Ocr::default(), &mut Broken).unwrap_err();
            assert!(
                matches!(error, ConversionError::Write(error) if error.kind() == io::ErrorKind::BrokenPipe)
            );
        }
        _ => panic!("unknown test scenario"),
    }
    assert_eq!(
        fs::read_dir(scratch).unwrap().count(),
        0,
        "temporary conversion data leaked"
    );
}

#[test]
fn tool_failures_early_drop_and_writer_errors_leave_no_staged_files() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let temp = tempfile::tempdir().unwrap();
    let only_renderer = temp.path().join("renderer");
    let failed_renderer = temp.path().join("failed-renderer");
    let empty = temp.path().join("empty");
    for path in [&only_renderer, &failed_renderer, &empty] {
        fs::create_dir(path).unwrap();
    }
    let executable = env::split_paths(&env::var_os("PATH").unwrap())
        .map(|path| path.join("ddjvu"))
        .find(|path| path.is_file())
        .expect("ddjvu is required");
    symlink(executable, only_renderer.join("ddjvu")).unwrap();
    let stub = failed_renderer.join("ddjvu");
    fs::write(&stub, "#!/bin/sh\necho PRIVATE_DOCUMENT_TEXT >&2\nexit 7\n").unwrap();
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o700)).unwrap();

    let original = temp.path().join("original");
    fs::create_dir(&original).unwrap();
    let index = djvu_rs::djvm::create_indirect_with_components(&[("page.djvu", SCAN)]).unwrap();
    fs::write(original.join("page.djvu"), SCAN).unwrap();
    fs::write(original.join("index.djvu"), index).unwrap();

    for scenario in [
        "missing-renderer",
        "missing-ocr",
        "invalid-model",
        "failed-renderer",
        "failed-writer",
    ] {
        let scratch = temp.path().join(format!("scratch-{scenario}"));
        fs::create_dir(&scratch).unwrap();
        let mut command = Command::new(env::current_exe().unwrap());
        command
            .args(["--exact", "subprocess_scenario", "--nocapture"])
            .env("X2MD_DJVU_TEST", scenario)
            .env("TMPDIR", &scratch)
            .env("X2MD_DJVU_INPUT", original.join("index.djvu"));
        match scenario {
            "missing-renderer" => {
                command.env("PATH", &empty);
            }
            "missing-ocr" => {
                command.env("PATH", &only_renderer);
            }
            "invalid-model" => {
                command.env("TESSDATA_PREFIX", &empty);
            }
            "failed-renderer" => {
                command.env("PATH", &failed_renderer);
            }
            _ => {}
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{scenario}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
    }
}
