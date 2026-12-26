//! The XML of a worksheet without what the reader can work out by itself.
//!
//! In `<row r="5"><c r="A5">...`, the standard makes both names optional: a row follows the one before, and a cell stands
//! to the right of the one before. Excel writes them all, and they are most of the size of a compressed sheet.

/// One attribute: where it begins (with the space before it), its name and its value.
struct Attribute<'a> {
    start: usize,
    end: usize,
    name: &'a [u8],
    value: &'a [u8],
}

/// The attributes of a tag, or `None` if they are written in a way that we do not expect.
fn attributes(tag: &[u8]) -> Option<Vec<Attribute<'_>>> {
    let end = tag.len() - if tag.ends_with(b"/>") { 2 } else { 1 };
    let mut at = tag.iter().position(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/')?;
    let mut found = Vec::new();
    loop {
        let start = at;
        while at < end && tag[at].is_ascii_whitespace() {
            at += 1;
        }
        if at >= end {
            return Some(found);
        }
        let equals = at + tag[at..end].iter().position(|&b| b == b'=')?;
        let quote = *tag.get(equals + 1)?;
        if quote != b'"' && quote != b'\'' {
            return None;
        }
        let close = equals + 2 + tag[equals + 2..end].iter().position(|&b| b == quote)?;
        found.push(Attribute {
            start,
            end: close + 1,
            name: tag[at..equals].trim_ascii(),
            value: &tag[equals + 2..close],
        });
        at = close + 1;
    }
}

/// `BC12` as row 12 and column 55.
fn place(name: &[u8]) -> Option<(u32, u32)> {
    let letters = name.iter().take_while(|b| b.is_ascii_uppercase()).count();
    let column =
        name[..letters].iter().try_fold(0u32, |n, &b| n.checked_mul(26)?.checked_add(u32::from(b - b'A') + 1))?;
    let row = number(&name[letters..])?;
    (column > 0).then_some((row, column))
}

fn number(digits: &[u8]) -> Option<u32> {
    std::str::from_utf8(digits).ok()?.parse().ok().filter(|&n| n > 0)
}

fn local(tag: &[u8]) -> &[u8] {
    let ends = |b: &u8| b.is_ascii_whitespace() || matches!(b, b'>' | b'/');
    let name = tag[1..].split(ends).next().unwrap_or_default();
    name.rsplit(|&b| b == b':').next().unwrap_or(name)
}

/// What a tag of the sheet's data means for the place of the cells.
enum Tag<'a> {
    Row { row: u32, implied: bool, attributes: Vec<Attribute<'a>> },
    Cell { row: u32, column: u32, implied: bool, attributes: Vec<Attribute<'a>> },
    Other,
}

/// Follows the rows and cells of a sheet.
#[derive(Default)]
struct Cursor {
    row: u32,
    column: u32,
}

impl Cursor {
    fn read<'a>(&mut self, tag: &'a [u8]) -> Option<Tag<'a>> {
        match local(tag) {
            b"row" => {
                let attributes = attributes(tag)?;
                let next = self.row + 1;
                let row = match attributes.iter().find(|a| a.name == b"r") {
                    Some(a) => number(a.value)?,
                    None => next,
                };
                (self.row, self.column) = (row, 0);
                Some(Tag::Row { row, implied: row == next, attributes })
            }
            b"c" => {
                let attributes = attributes(tag)?;
                let next = self.column + 1;
                let (row, column) = match attributes.iter().find(|a| a.name == b"r") {
                    Some(a) => place(a.value)?,
                    None => (self.row, next),
                };
                self.column = column;
                (row == self.row).then_some(Tag::Cell { row, column, implied: column == next, attributes })
            }
            _ => Some(Tag::Other),
        }
    }
}

/// Where the data between `<sheetData>` and `</sheetData>` begins and ends. `None` for an empty sheet.
fn data(xml: &[u8]) -> Option<(usize, usize)> {
    let open = find(xml, b"sheetData", 0)?;
    let start = open + find(&xml[open..], b">", 0)? + 1;
    let ends_here = |i: usize| {
        let name = xml[i..].strip_prefix(b"</").and_then(|tag| tag.split(|&b| b == b'>').next());
        name.is_some_and(|n| n.rsplit(|&b| b == b':').next() == Some(b"sheetData"))
    };
    let end = (start..xml.len()).rev().find(|&i| ends_here(i))?;
    (xml[start - 2] != b'/' && start < end).then_some((start, end))
}

/// Whether the sheet has any row.
pub fn has_data(xml: &[u8]) -> bool {
    data(xml).is_some()
}

fn find(text: &[u8], what: &[u8], from: usize) -> Option<usize> {
    text[from..].windows(what.len()).position(|w| w == what).map(|i| i + from)
}

/// The shortest text of the same number, if the one in the file has more digits than it needs.
fn shorter(text: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(text).ok()?;
    if text.len() <= 15 || !text.contains('.') || text.contains(['e', 'E']) {
        return None;
    }
    let value: f64 = text.parse().ok()?;
    let short = format!("{value}");
    (short.len() < text.len() && short.contains('.') && short.parse::<f64>().ok()?.to_bits() == value.to_bits())
        .then_some(short)
}

/// Rewrite the sheet. `None`: there is nothing to do, or something unexpected, so it must stay as it is.
///
/// With `all`, cells with formulas lose their names too. Excel does not mind, but openpyxl does.
pub fn slim(xml: &[u8], all: bool) -> Option<Vec<u8>> {
    let (start, end) = data(xml)?;
    let mut out = Vec::with_capacity(xml.len() / 2);
    out.extend_from_slice(&xml[..start]);
    let mut cursor = Cursor::default();
    let mut numeric = false;
    let mut at = start;
    while let Some(open) = xml[at..end].iter().position(|&b| b == b'<').map(|i| i + at) {
        out.extend_from_slice(&xml[at..open]);
        if xml[open..].starts_with(b"<!") || xml[open..].starts_with(b"<?") {
            return None;
        }
        let close = open + xml[open..end].iter().position(|&b| b == b'>')? + 1;
        let tag = &xml[open..close];
        at = close;
        let mut keep = |attributes: Vec<Attribute>, drop: &dyn Fn(&[u8]) -> bool| {
            let mut from = 0;
            for a in attributes.iter().filter(|a| drop(a.name)) {
                out.extend_from_slice(&tag[from..a.start]);
                from = a.end;
            }
            out.extend_from_slice(&tag[from..]);
        };
        if tag[1] == b'/' {
            out.extend_from_slice(tag);
            continue;
        }
        match cursor.read(tag)? {
            Tag::Row { implied, attributes, .. } => {
                keep(attributes, &|name| {
                    (name == b"r" && implied) || name == b"spans" || name.ends_with(b":dyDescent")
                });
            }
            Tag::Cell { implied, attributes, .. } => {
                numeric = attributes.iter().find(|a| a.name == b"t").is_none_or(|a| a.value == b"n");
                let formula = xml[close..].first() == Some(&b'<') && local(&xml[close..]) == b"f";
                keep(attributes, &|name| name == b"r" && implied && (all || !formula));
            }
            Tag::Other => {
                out.extend_from_slice(tag);
                if numeric && local(tag) == b"v" && !tag.ends_with(b"/>") {
                    let stop = close + xml[close..end].iter().position(|&b| b == b'<')?;
                    match shorter(&xml[close..stop]) {
                        Some(short) => out.extend_from_slice(short.as_bytes()),
                        None => out.extend_from_slice(&xml[close..stop]),
                    }
                    at = stop;
                }
            }
        }
    }
    out.extend_from_slice(&xml[at..]);
    same(xml, &out).then_some(out)
}

/// Whether two sheets put the same content in the same places.
pub fn same(old: &[u8], new: &[u8]) -> bool {
    let (Some(before), Some(after)) = (data(old), data(new)) else { return false };
    if old[..before.0] != new[..after.0] || old[before.1..] != new[after.1..] {
        return false;
    }
    let (mut old, mut new) = (Items::new(&old[before.0..before.1]), Items::new(&new[after.0..after.1]));
    loop {
        match (old.next(), new.next()) {
            (Some(Some(x)), Some(Some(y))) if x == y => {}
            (None, None) => return true,
            _ => return false,
        }
    }
}

/// A piece of the data with everything that has a meaning.
#[derive(PartialEq)]
enum Item<'a> {
    Row(u32, Vec<(&'a [u8], &'a [u8])>),
    Cell(u32, u32, Vec<(&'a [u8], &'a [u8])>),
    Tag(&'a [u8]),
    Number(u64),
    Text(&'a [u8]),
}

struct Items<'a> {
    rest: &'a [u8],
    cursor: Cursor,
    value: bool,
}

impl<'a> Items<'a> {
    fn new(rest: &'a [u8]) -> Self {
        Items { rest, cursor: Cursor::default(), value: false }
    }
}

impl<'a> Iterator for Items<'a> {
    type Item = Option<Item<'a>>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.rest.is_empty() {
            return None;
        }
        if self.rest[0] != b'<' {
            let end = self.rest.iter().position(|&b| b == b'<').unwrap_or(self.rest.len());
            let (text, rest) = self.rest.split_at(end);
            self.rest = rest;
            let number = std::str::from_utf8(text).ok().filter(|_| self.value).and_then(|t| t.parse::<f64>().ok());
            return Some(Some(number.map_or(Item::Text(text), |n| Item::Number(n.to_bits()))));
        }
        let end = self.rest.iter().position(|&b| b == b'>').map_or(self.rest.len(), |i| i + 1);
        let (tag, rest) = self.rest.split_at(end);
        self.rest = rest;
        self.value = tag[1] != b'/' && local(tag) == b"v";
        if tag[1] == b'/' {
            return Some(Some(Item::Tag(tag)));
        }
        let kept = |attributes: Vec<Attribute<'a>>| {
            let dropped = |name: &[u8]| name == b"r" || name == b"spans" || name.ends_with(b":dyDescent");
            attributes.iter().filter(|a| !dropped(a.name)).map(|a| (a.name, a.value)).collect()
        };
        Some(self.cursor.read(tag).map(|t| match t {
            Tag::Row { row, attributes, .. } => Item::Row(row, kept(attributes)),
            Tag::Cell { row, column, attributes, .. } => Item::Cell(row, column, kept(attributes)),
            Tag::Other => Item::Tag(tag),
        }))
    }
}
