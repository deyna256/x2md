# TSV records

This fixture was written for this repository using fictional data and no
third-party material. It may be redistributed under the repository's MIT license.

The input is UTF-8 without a BOM, with literal tabs and LF line endings. It was
prepared as a synthetic text fixture, not exported from an application. The
stored file contains a header and 320 records, including Cyrillic text, empty
fields, leading zeros, a quoted tab, and a quoted multiline field. Most records
were generated from eight fictional request descriptions before the test run.

The reference was prepared alongside the input, without running the converter.
The quoted line break becomes `<br>`; the quoted tab becomes `&#9;` as
implemented by the table renderer. The converter reads UTF-8 and follows the
Rust `csv` crate's quoting rules.
