use super::PACKAGE_R;
use crate::ConversionError;
use crate::package::images::{Pngs, SaveImage, relative_path};
use roxmltree::Document;
use std::collections::HashMap;
use std::io::{Read, Seek};
use zip::ZipArchive;

pub(super) type ExportImage<'a> = dyn FnMut(&str) -> Result<Option<String>, ConversionError> + 'a;

pub(super) fn exporter<'a>(
    zip: &'a mut ZipArchive<impl Read + Seek + 'a>,
    rels: Option<&'a Document<'_>>,
    save: &'a mut SaveImage<'_>,
) -> impl FnMut(&str) -> Result<Option<String>, ConversionError> + 'a {
    let targets: HashMap<_, _> = rels
        .into_iter()
        .flat_map(|doc| doc.root_element().children())
        .filter(|n| {
            n.has_tag_name((PACKAGE_R, "Relationship"))
                && matches!(n.attribute("TargetMode"), None | Some("Internal"))
                && n.attribute("Type").is_some_and(|t| t.ends_with("/image"))
        })
        .filter_map(|n| {
            Some((
                n.attribute("Id")?,
                format!("word/{}", png_part(n.attribute("Target")?)?),
            ))
        })
        .collect();
    let mut pngs = Pngs::new(save);

    move |id| {
        let Some(part) = targets.get(id) else {
            return Ok(None);
        };
        pngs.export(zip, "DOCX", part)
    }
}

fn png_part(target: &str) -> Option<&str> {
    // shortcut: Read standard Word media paths; resolve other package paths when needed.
    let target = target
        .strip_prefix("/word/")
        .or_else(|| target.strip_prefix("./"))
        .unwrap_or(target);
    let name = target.strip_prefix("media/")?;
    let (_, ext) = name.rsplit_once('.')?;
    (relative_path(target) && ext.eq_ignore_ascii_case("png")).then_some(target)
}
