//! The parts of a workbook: a zip file with XML inside.
use std::io::{Cursor, Read, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use crate::{Error, sheet};

const TYPES: &str = "[Content_Types].xml";
const LINKS: &str = "xl/_rels/workbook.xml.rels";
const CHAIN: &str = "xl/calcChain.xml";
/// Larger parts are packed the fast way even with the best effort.
const PATIENCE: usize = 1_000_000;

pub struct Part {
    pub name: String,
    pub bytes: Vec<u8>,
}

pub fn open(file: &[u8]) -> Result<Vec<Part>, Error> {
    if file.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err(Error::Unsupported("it is protected by a password, or in the old .xls format".into()));
    }
    let mut archive = ZipArchive::new(Cursor::new(file))?;
    let mut parts = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        parts.push(Part { name: entry.name().to_string(), bytes });
    }
    if position(&parts, "xl/workbook.xml").is_none() {
        return Err(Error::Unsupported("it is not an Excel workbook".into()));
    }
    Ok(parts)
}

fn position(parts: &[Part], name: &str) -> Option<usize> {
    parts.iter().position(|p| p.name == name)
}

/// Whether a digital signature covers the parts: then no byte may change.
pub fn is_signed(parts: &[Part]) -> bool {
    parts.iter().any(|p| p.name.starts_with("_xmlsignatures/"))
}

pub fn is_sheet(name: &str) -> bool {
    let name = name.strip_prefix("xl/worksheets/").and_then(|n| n.strip_suffix(".xml"));
    name.is_some_and(|n| !n.contains('/'))
}

/// Remove the list of cells in the order of calculation: Excel makes it again when it opens the file.
pub fn drop_calculation_chain(parts: &mut Vec<Part>) {
    let (Some(chain), Some(types), Some(links)) =
        (position(parts, CHAIN), position(parts, TYPES), position(parts, LINKS))
    else {
        return;
    };
    let without = (without(&parts[types].bytes, "Override"), without(&parts[links].bytes, "Relationship"));
    if let (Some(new_types), Some(new_links)) = without {
        parts[types].bytes = new_types;
        parts[links].bytes = new_links;
        parts.remove(chain);
    }
}

/// The XML without the element `<name ...calcChain.xml.../>`.
fn without(xml: &[u8], name: &str) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(xml).ok()?;
    let mention = text.find("calcChain.xml")?;
    let start = text[..mention].rfind('<')?;
    let end = mention + text[mention..].find('>')? + 1;
    let element = &text[start..end];
    let expected = element.strip_prefix('<')?.starts_with(name) && element.ends_with("/>");
    expected.then(|| [&text[..start], &text[end..]].concat().into_bytes())
}

/// The packed bytes of a part, once a thread has made them.
type Packed = Mutex<Option<Result<Vec<u8>, Error>>>;

/// Pack the parts, each on a thread of its own.
pub fn pack(parts: &[Part], fast: bool) -> Result<Vec<u8>, Error> {
    let mut largest_first: Vec<usize> = (0..parts.len()).collect();
    largest_first.sort_by_key(|&i| std::cmp::Reverse(parts[i].bytes.len()));
    let next = AtomicUsize::new(0);
    let packed: Vec<Packed> = parts.iter().map(|_| Mutex::new(None)).collect();
    let work = || {
        while let Some(&i) = largest_first.get(next.fetch_add(1, Ordering::Relaxed)) {
            let patient = !fast && parts[i].bytes.len() < PATIENCE;
            *packed[i].lock().expect("a thread failed") = Some(pack_one(&parts[i], patient));
        }
    };
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(parts.len());
    std::thread::scope(|scope| {
        for _ in 1..threads {
            scope.spawn(work);
        }
        work();
    });
    let mut file = ZipWriter::new(Cursor::new(Vec::new()));
    for one in packed {
        let one = one.into_inner().expect("a thread failed").expect("every part is packed")?;
        file.raw_copy_file(ZipArchive::new(Cursor::new(one))?.by_index_raw(0)?)?;
    }
    Ok(file.finish()?.into_inner())
}

fn pack_one(part: &Part, patient: bool) -> Result<Vec<u8>, Error> {
    // levels above 9 are rounds of Zopfli, a slower search for the same format
    let level = if patient { 14 } else { 9 };
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(level))
        .large_file(part.bytes.len() > u32::MAX as usize)
        .last_modified_time(DateTime::default());
    let mut file = ZipWriter::new(Cursor::new(Vec::new()));
    file.start_file(part.name.as_str(), options)?;
    file.write_all(&part.bytes)?;
    Ok(file.finish()?.into_inner())
}

/// Read the new file again and compare it with the original, part by part.
pub fn check(old: &[Part], new: &[u8]) -> Result<(), Error> {
    let new = open(new)?;
    let differs = |name: &str| Err(Error::Mismatch(name.to_string()));
    let chain_dropped = position(old, CHAIN).is_some() && position(&new, CHAIN).is_none();
    if new.len() + usize::from(chain_dropped) != old.len() {
        return differs("the list of parts");
    }
    for part in old {
        let Some(i) = position(&new, &part.name) else {
            if chain_dropped && part.name == CHAIN {
                continue;
            }
            return differs(&part.name);
        };
        let bytes = &new[i].bytes;
        let same = part.bytes == *bytes
            || (is_sheet(&part.name) && sheet::same(&part.bytes, bytes))
            || (chain_dropped && part.name == TYPES && without(&part.bytes, "Override").as_ref() == Some(bytes))
            || (chain_dropped && part.name == LINKS && without(&part.bytes, "Relationship").as_ref() == Some(bytes));
        if !same {
            return differs(&part.name);
        }
    }
    Ok(())
}
