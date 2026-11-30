use std::io::Write;
use tempfile::NamedTempFile;
use x2md::{
    ConversionOptions, FileFormat, HtmlContent, Ocr, Source, convert, convert_many, convert_to,
    iter_markdown,
};

const PAGE: &str = r#"<!doctype html><html><head><base href="https://example.org/docs/"></head>
<body><header>Website heading</header><nav><article>Navigation card</article></nav>
<main><article><header><h1>Binary search</h1></header>
<p>Use <code>search</code> between <code>left</code> and <code>right</code>.</p>
<table><tr><th>Step</th><th>Middle</th></tr><tr><td>1</td><td>4</td></tr></table>
<pre><code>def search(items):
    return items[0]
</code></pre>
<nav>Article navigation</nav><aside>Related promotions</aside>
<div role="navigation">Navigation widget</div>
<p>Founded in 1878. <a href="../history">History</a> <a href="javascript:bad()">Unsafe target</a></p>
<footer>Article source note</footer></article></main>
<footer>Website copyright</footer></body></html>"#;

fn main_content() -> ConversionOptions<'static> {
    ConversionOptions {
        html_content: HtmlContent::Main,
        ..Default::default()
    }
}

#[test]
fn main_content_preserves_headings_tables_code_and_safe_links() {
    let document = convert(PAGE.as_bytes(), FileFormat::Html, main_content()).unwrap();

    assert!(document.markdown.starts_with("# Binary search\n"));
    assert!(
        document
            .markdown
            .contains("Use `search` between `left` and `right`.")
    );
    assert!(
        document
            .markdown
            .contains("| Step | Middle |\n| - | - |\n| 1 | 4 |")
    );
    assert!(
        document
            .markdown
            .contains("```\ndef search(items):\n    return items[0]\n```")
    );
    assert!(
        document
            .markdown
            .contains("Founded in 1878. [History](https://example.org/history) Unsafe target")
    );
    assert!(document.markdown.contains("Article source note"));
    assert!(!document.markdown.contains("Website"));
    assert!(!document.markdown.contains("Navigation"));
    assert!(!document.markdown.contains("navigation"));
    assert!(!document.markdown.contains("promotions"));
    assert!(document.report.warnings.is_empty());
    assert_eq!(document.report.backends, ["htmd"]);
}

#[test]
fn default_options_keep_the_existing_full_body_conversion() {
    let legacy = convert(PAGE.as_bytes(), FileFormat::Html, Ocr::default()).unwrap();
    let document = convert(
        PAGE.as_bytes(),
        FileFormat::Html,
        ConversionOptions::default(),
    )
    .unwrap();

    assert_eq!(document.markdown, legacy.markdown);
    assert!(document.markdown.contains("Website heading"));
    assert!(document.markdown.contains("Website copyright"));
    assert!(document.report.warnings.is_empty());
}

#[test]
fn recognizes_an_article_or_main_role_without_a_main_tag() {
    for container in ["article", "div role='main'"] {
        let close = container.split_whitespace().next().unwrap();
        let source = format!(
            "<nav>Menu</nav><{container}><p>Keep this fact.</p></{close}><footer>Footer</footer>"
        );
        let document = convert(source.as_bytes(), FileFormat::Html, main_content()).unwrap();

        assert_eq!(document.markdown, "Keep this fact.\n");
        assert!(document.report.warnings.is_empty());
    }
}

#[test]
fn keeps_all_articles_inside_the_selected_main_region() {
    let html = b"<nav>Menu</nav><main><article><p>First article.</p></article><article><p>Second article.</p></article></main>";
    let document = convert(html.as_slice(), FileFormat::Html, main_content()).unwrap();

    assert_eq!(document.markdown, "First article.\n\nSecond article.\n");
    assert!(document.report.warnings.is_empty());
}

#[test]
fn missing_empty_or_ambiguous_main_regions_fall_back_to_the_full_body() {
    for html in [
        "<p>Only a short fact.</p>",
        "<main></main><p>Keep the real content.</p>",
        "<main><aside>Keep this content on fallback.</aside></main>",
        "<main><p>First main.</p></main><main><p>Second main.</p></main>",
        "<article><p>First article.</p></article><article><p>Second article.</p></article>",
    ] {
        let full = convert(html.as_bytes(), FileFormat::Html, Ocr::default()).unwrap();
        let document = convert(html.as_bytes(), FileFormat::Html, main_content()).unwrap();

        assert_eq!(document.markdown, full.markdown);
        assert_eq!(document.report.warnings.len(), 1);
        assert_eq!(
            document.report.warnings[0].code,
            "html_main_content_fallback"
        );
    }
}

#[test]
fn path_reader_writer_iterator_and_batch_honor_the_same_html_option() {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(PAGE.as_bytes()).unwrap();
    let expected = convert(PAGE.as_bytes(), FileFormat::Html, main_content())
        .unwrap()
        .markdown;
    let mut input = PAGE.as_bytes();
    for source in [file.path().into(), Source::Reader(&mut input)] {
        assert_eq!(
            convert(source, FileFormat::Html, main_content())
                .unwrap()
                .markdown,
            expected
        );
    }

    let mut output = Vec::new();
    convert_to(
        PAGE.as_bytes(),
        FileFormat::Html,
        main_content(),
        &mut output,
    )
    .unwrap();
    assert_eq!(String::from_utf8(output).unwrap(), expected);
    let chunks = iter_markdown(PAGE.as_bytes(), FileFormat::Html, main_content()).unwrap();
    assert_eq!(
        chunks
            .map(|chunk| chunk.unwrap().markdown)
            .collect::<String>(),
        expected
    );
    let documents = convert_many([(PAGE.as_bytes(), FileFormat::Html)], main_content());
    assert_eq!(
        documents
            .map(|doc| doc.unwrap().markdown)
            .collect::<String>(),
        expected
    );
}

#[test]
fn validates_the_whole_document_before_selecting_a_main_region() {
    let html = format!("{}<main>Keep content</main>", "<div>".repeat(200));
    assert!(matches!(
        convert(html.as_bytes(), FileFormat::Html, main_content()),
        Err(x2md::ConversionError::InvalidDocument(message)) if message.contains("nesting"),
    ));
}

#[test]
fn html_content_options_do_not_filter_other_formats() {
    let text = b"Navigation\n\nKeep every line.\n";
    let document = convert(text.as_slice(), FileFormat::Txt, main_content()).unwrap();

    assert_eq!(document.markdown.as_bytes(), text);
    assert!(document.report.warnings.is_empty());
}

#[test]
fn prefers_the_outermost_main_over_nested_main_and_unrelated_articles() {
    let html = b"<article>Unrelated article</article><main><p>Introduction.</p>\
        <div role='main'><article>Nested content.</article></div></main>";
    let document = convert(html.as_slice(), FileFormat::Html, main_content()).unwrap();

    assert_eq!(document.markdown, "Introduction.\n\nNested content.\n");
    assert!(document.report.warnings.is_empty());
}

#[test]
fn role_filtering_keeps_normal_elements_with_the_same_tags_and_safe_links() {
    let html = br#"<aside><main>Sidebar main</main></aside>
        <main><section role="complementary">Related content</section>
        <section><p>Keep <em>emphasis</em> and <code>inline</code>.</p></section>
        <a role="navigation" href="/menu">Menu link</a>
        <a href="javascript:bad">Unsafe label</a><a href="/guide">Guide</a>
        <img role="complementary" src="ad.png" alt="Ad">
        <img src="javascript:bad" alt="Unsafe image"><img src="cover.png" alt="Cover">
        </main>"#;
    let document = convert(html.as_slice(), FileFormat::Html, main_content()).unwrap();

    assert_eq!(
        document.markdown,
        "Keep *emphasis* and `inline`.\n\nUnsafe label[Guide](/guide) ![Cover](cover.png) \n"
    );
    assert!(document.report.warnings.is_empty());
}

#[test]
fn validates_inputs_and_rejects_forced_ocr_before_reading_in_main_mode() {
    use std::io::{self, Read};
    use x2md::{ConversionError, OcrMode};

    for html in [b"<main>\xff</main>".as_slice(), b"<main>\0</main>"] {
        assert!(matches!(
            convert(html, FileFormat::Html, main_content()),
            Err(ConversionError::InvalidDocument(_)),
        ));
    }
    let mut large = io::repeat(b'x');
    assert!(matches!(
        convert(Source::Reader(&mut large), FileFormat::Html, main_content()),
        Err(ConversionError::InvalidDocument(message)) if message.contains("8 MiB"),
    ));

    struct Unreadable;
    impl Read for Unreadable {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            panic!("forced OCR must be rejected before reading");
        }
    }
    let options = ConversionOptions {
        ocr: Ocr {
            mode: OcrMode::Force,
            ..Ocr::default()
        },
        ..main_content()
    };
    assert!(matches!(
        convert(Source::Reader(&mut Unreadable), FileFormat::Html, options),
        Err(ConversionError::UnsupportedOcrMode {
            format: FileFormat::Html,
            mode: OcrMode::Force
        }),
    ));
}

#[test]
fn bounds_resolved_link_growth_inside_a_main_region() {
    let path = "long".repeat(128 << 10);
    let links = r#"<a href="here">Link</a> "#.repeat(65);
    let html = format!(r#"<base href="https://example.org/{path}/"><main>{links}</main>"#);

    assert!(matches!(
        convert(html.as_bytes(), FileFormat::Html, main_content()),
        Err(x2md::ConversionError::InvalidDocument(message)) if message.contains("32 MiB"),
    ));
}
