# DjVu fixtures

All files contain synthetic test data. Structural fixtures use small images;
OCR fixtures use typeset English/Russian text encoded with DjVuLibre c44.
Private documents are not included.

| Fixture | Checks |
| --- | --- |
| `progressive-scans.djvu` | Three white pages with progressive BG44 images and no text. Off warns; Auto/Force skip OCR. |
| `mixed-text.djvu` | TXTz, a page without text, then TXTa. Checks Cyrillic, order and separators. |
| `shared-thumbnail.djvu` | Shared DJVI, thumbnail, bookmarks and INCL references. Only the two pages become chunks. |
| `legacy-gray.djvu` | White BM44 image without INFO or text. |
| `legacy-color.djvu` | Solid-color PM44 image without INFO or text. OCR reports `ocr_empty`. |
| `scan-first.djvu`, `scan-last.djvu` | Readable scans with distinct FIRST/SECOND markers for OCR and page order. |
| `ocr-mixed.djvu` | Native text, scan, white page, scan, native text. Checks all OCR modes and input types. |

The scan-only layout reproduces issue #34: conversion used to return empty
Markdown when no text layer was present. Tests also add empty/whitespace TXTa
and TXTz layers and reverse physical page order while keeping directory order.
Assertions check text, page numbers, backends, warnings and separators.
