//! A read-only reader for a few columns of one table of an SQLite database,
//! enough to list OpenCode's sessions without linking SQLite.
//!
//! It opens the database file and its write-ahead log for reading only, never
//! takes a lock and never writes, so a running OpenCode is not disturbed. The
//! log's committed frames are laid over the database pages, the way SQLite's
//! own recovery reads them; a frame whose salt or checksum does not match, and
//! everything after it, is ignored. Because the owner keeps writing while this
//! reads, a page may change underneath: any inconsistency is an error and the
//! caller falls back to "no session id", never a guess.
//!
//! Bounds: the log is read only up to [`MAX_WAL_BYTES`], at most
//! [`MAX_PAGES`] pages are visited for one read, and a record is followed into
//! its overflow pages only as far as the requested columns reach. UTF-8
//! databases only; a `WITHOUT ROWID` table is refused.
use std::{
    collections::HashMap,
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

/// One column value. Blobs and reals are kept only as their kind: nothing
/// here needs their content.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Value {
    Null,
    Integer(i64),
    Real,
    Text(String),
    Blob,
}

impl Value {
    pub(super) fn text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    pub(super) fn integer(&self) -> Option<i64> {
        match self {
            Value::Integer(value) => Some(*value),
            _ => None,
        }
    }
}

const MAX_WAL_BYTES: u64 = 64 << 20;
const MAX_PAGES: usize = 400_000;
const MAX_RECORD_BYTES: usize = 32 << 20;

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("sqlite: {what}"))
}

struct Database {
    file: File,
    file_len: u64,
    page_size: usize,
    usable: usize,
    wal: Option<File>,
    /// Page number -> offset of that page's latest committed image in the log.
    frames: HashMap<u32, u64>,
    visited: usize,
}

/// The values of `columns` (by name, in that order) for every row of `table`,
/// at most `row_limit` rows. A column the row does not store (added later by
/// `ALTER TABLE`) reads as `Null`.
pub(super) fn read_columns(
    path: &Path,
    table: &str,
    columns: &[&str],
    row_limit: usize,
) -> io::Result<Vec<Vec<Value>>> {
    let mut database = Database::open(path)?;
    let (root, sql) = database.find_table(table)?;
    let declared = column_names(&sql).ok_or_else(|| bad("unreadable table definition"))?;
    let wanted: Vec<(usize, bool)> = columns
        .iter()
        .map(|name| {
            declared
                .iter()
                .position(|(column, _)| column.eq_ignore_ascii_case(name))
                .map(|index| (index, declared[index].1))
                .ok_or_else(|| bad("missing column"))
        })
        .collect::<io::Result<_>>()?;
    let mut rows = Vec::new();
    database.walk_table(root, &mut |database, rowid, page, at| {
        if rows.len() >= row_limit {
            return Ok(false);
        }
        let values = database.record_values(page, at, &wanted)?;
        rows.push(
            values
                .into_iter()
                .zip(&wanted)
                .map(|(value, (_, alias))| if *alias { Value::Integer(rowid) } else { value })
                .collect(),
        );
        Ok(true)
    })?;
    Ok(rows)
}

impl Database {
    fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let file_len = file.metadata()?.len();
        let mut header = [0u8; 100];
        file.read_exact(&mut header)?;
        if &header[..16] != b"SQLite format 3\0" {
            return Err(bad("not a database"));
        }
        let page_size = match u16::from_be_bytes([header[16], header[17]]) {
            1 => 65_536,
            size => usize::from(size),
        };
        if !page_size.is_power_of_two() || !(512..=65_536).contains(&page_size) {
            return Err(bad("page size"));
        }
        let usable = page_size - usize::from(header[20]);
        if usable < 480 {
            return Err(bad("usable size"));
        }
        if u32::from_be_bytes([header[56], header[57], header[58], header[59]]) > 1 {
            return Err(bad("not UTF-8"));
        }
        let mut wal_path = path.as_os_str().to_owned();
        wal_path.push("-wal");
        let mut database = Self {
            file,
            file_len,
            page_size,
            usable,
            wal: None,
            frames: HashMap::new(),
            visited: 0,
        };
        if let Ok(wal) = File::open(&wal_path) {
            database.load_wal(wal)?;
        }
        Ok(database)
    }

    fn load_wal(&mut self, mut wal: File) -> io::Result<()> {
        let length = wal.metadata()?.len();
        if length < 32 {
            return Ok(());
        }
        if length > MAX_WAL_BYTES {
            return Err(bad("write-ahead log too large"));
        }
        let mut header = [0u8; 32];
        wal.read_exact(&mut header)?;
        let word = |bytes: &[u8], at: usize| {
            u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
        };
        let magic = word(&header, 0);
        let big_endian = match magic {
            0x377f_0682 => false,
            0x377f_0683 => true,
            _ => return Err(bad("write-ahead log magic")),
        };
        if word(&header, 8) as usize != self.page_size {
            // A log for another page size belongs to no valid state of this file.
            return Ok(());
        }
        let (salt1, salt2) = (word(&header, 16), word(&header, 20));
        let mut sum = checksum(&header[..24], (0, 0), big_endian);
        if sum != (word(&header, 24), word(&header, 28)) {
            return Ok(());
        }
        let frame_len = 24 + self.page_size;
        let mut frame = vec![0u8; frame_len];
        let mut offset = 32u64;
        let mut pending: Vec<(u32, u64)> = Vec::new();
        while offset + frame_len as u64 <= length {
            wal.read_exact(&mut frame)?;
            if word(&frame, 8) != salt1 || word(&frame, 12) != salt2 {
                break;
            }
            sum = checksum(&frame[..8], sum, big_endian);
            sum = checksum(&frame[24..], sum, big_endian);
            if sum != (word(&frame, 16), word(&frame, 20)) {
                break;
            }
            let page = word(&frame, 0);
            if page == 0 {
                break;
            }
            pending.push((page, offset + 24));
            if word(&frame, 4) != 0 {
                // A commit frame: everything up to here is part of the database.
                self.frames.extend(pending.drain(..));
            }
            offset += frame_len as u64;
        }
        self.wal = Some(wal);
        Ok(())
    }

    fn page(&mut self, number: u32) -> io::Result<Vec<u8>> {
        self.visited += 1;
        if self.visited > MAX_PAGES || number == 0 {
            return Err(bad("page bound"));
        }
        let mut page = vec![0u8; self.page_size];
        if let (Some(offset), Some(wal)) = (self.frames.get(&number), self.wal.as_mut()) {
            wal.seek(SeekFrom::Start(*offset))?;
            wal.read_exact(&mut page)?;
            return Ok(page);
        }
        let start = u64::from(number - 1) * self.page_size as u64;
        if start + self.page_size as u64 > self.file_len {
            return Err(bad("page past the end"));
        }
        self.file.seek(SeekFrom::Start(start))?;
        self.file.read_exact(&mut page)?;
        Ok(page)
    }

    /// The root page and the `CREATE TABLE` text of `table`.
    fn find_table(&mut self, table: &str) -> io::Result<(u32, String)> {
        let schema = [(0usize, false), (1, false), (3, false), (4, false)];
        let mut found = None;
        self.walk_table(1, &mut |database, _, page, at| {
            let values = database.record_values(page, at, &schema)?;
            if values[0].text() == Some("table") && values[1].text().is_some_and(|name| name == table) {
                let root = values[2].integer().and_then(|root| u32::try_from(root).ok());
                let sql = values[3].text().map(str::to_owned);
                if let (Some(root), Some(sql)) = (root, sql) {
                    found = Some((root, sql));
                    return Ok(false);
                }
            }
            Ok(true)
        })?;
        let (root, sql) = found.ok_or_else(|| bad("no such table"))?;
        if sql.to_ascii_uppercase().contains("WITHOUT ROWID") {
            return Err(bad("WITHOUT ROWID table"));
        }
        Ok((root, sql))
    }

    /// Visit every leaf cell of the table b-tree at `root`, in key order, until
    /// `visit` answers `false`.
    fn walk_table(
        &mut self,
        root: u32,
        visit: &mut dyn FnMut(&mut Self, i64, &[u8], usize) -> io::Result<bool>,
    ) -> io::Result<()> {
        let mut pending = vec![root];
        while let Some(number) = pending.pop() {
            let page = self.page(number)?;
            let base = if number == 1 { 100 } else { 0 };
            let kind = *page.get(base).ok_or_else(|| bad("page header"))?;
            let cells = usize::from(read_u16(&page, base + 3)?);
            match kind {
                0x0d => {
                    let pointers = base + 8;
                    for cell in 0..cells {
                        let at = usize::from(read_u16(&page, pointers + 2 * cell)?);
                        let (_, size_len) = varint(&page, at)?;
                        let (rowid, rowid_len) = varint(&page, at + size_len)?;
                        let _ = rowid_len;
                        if !visit(self, rowid as i64, &page, at)? {
                            return Ok(());
                        }
                    }
                }
                0x05 => {
                    let pointers = base + 12;
                    // Right-most child last, so popping visits children in order.
                    pending.push(read_u32(&page, base + 8)?);
                    for cell in (0..cells).rev() {
                        let at = usize::from(read_u16(&page, pointers + 2 * cell)?);
                        pending.push(read_u32(&page, at)?);
                    }
                }
                _ => return Err(bad("not a table b-tree page")),
            }
        }
        Ok(())
    }

    /// The values of the columns at `wanted` indexes of the record in the leaf
    /// cell at `at`, following overflow pages only as far as needed.
    fn record_values(
        &mut self,
        page: &[u8],
        at: usize,
        wanted: &[(usize, bool)],
    ) -> io::Result<Vec<Value>> {
        let (payload_size, size_len) = varint(page, at)?;
        let (_, rowid_len) = varint(page, at + size_len)?;
        let start = at + size_len + rowid_len;
        let payload_size = usize::try_from(payload_size).map_err(|_| bad("payload size"))?;
        let local = self.local_size(payload_size);
        let local_bytes = page.get(start..start + local).ok_or_else(|| bad("cell bounds"))?;
        let overflow = if local < payload_size {
            Some(read_u32(page, start + local)?)
        } else {
            None
        };
        let mut payload = Payload {
            bytes: local_bytes.to_vec(),
            next: overflow,
            total: payload_size,
        };
        // The header first: its size, then one serial type per column.
        self.extend(&mut payload, 9.min(payload_size))?;
        let (header_size, mut cursor) = varint(&payload.bytes, 0)?;
        let header_size = usize::try_from(header_size).map_err(|_| bad("header size"))?;
        if header_size > payload_size {
            return Err(bad("header past the payload"));
        }
        self.extend(&mut payload, header_size)?;
        let mut types = Vec::new();
        while cursor < header_size {
            let (serial, used) = varint(&payload.bytes, cursor)?;
            types.push(serial);
            cursor += used;
        }
        let mut offsets = Vec::with_capacity(types.len());
        let mut body = header_size;
        for serial in &types {
            let length = serial_length(*serial)?;
            offsets.push((body, length));
            body += length;
        }
        let needed = wanted
            .iter()
            .filter_map(|(index, _)| offsets.get(*index).map(|(at, length)| at + length))
            .max()
            .unwrap_or(header_size);
        if needed > payload_size || needed > MAX_RECORD_BYTES {
            return Err(bad("record bounds"));
        }
        self.extend(&mut payload, needed)?;
        wanted
            .iter()
            .map(|(index, _)| match (types.get(*index), offsets.get(*index)) {
                (Some(serial), Some((at, length))) => {
                    decode_value(*serial, &payload.bytes[*at..at + length])
                }
                _ => Ok(Value::Null),
            })
            .collect()
    }

    /// Bytes of a table leaf cell's payload kept on the page itself.
    fn local_size(&self, payload: usize) -> usize {
        let usable = self.usable;
        let max_local = usable - 35;
        if payload <= max_local {
            return payload;
        }
        let min_local = (usable - 12) * 32 / 255 - 23;
        let k = min_local + (payload - min_local) % (usable - 4);
        if k <= max_local {
            k
        } else {
            min_local
        }
    }

    fn extend(&mut self, payload: &mut Payload, wanted: usize) -> io::Result<()> {
        let wanted = wanted.min(payload.total);
        while payload.bytes.len() < wanted {
            let next = payload.next.ok_or_else(|| bad("overflow chain ends early"))?;
            let page = self.page(next)?;
            let next_page = read_u32(&page, 0)?;
            let room = self.usable - 4;
            let take = room.min(payload.total - payload.bytes.len());
            payload.bytes.extend_from_slice(&page[4..4 + take]);
            payload.next = (next_page != 0).then_some(next_page);
        }
        Ok(())
    }
}

struct Payload {
    bytes: Vec<u8>,
    next: Option<u32>,
    total: usize,
}

/// SQLite's write-ahead-log checksum over `data` (a multiple of 8 bytes).
fn checksum(data: &[u8], (mut s0, mut s1): (u32, u32), big_endian: bool) -> (u32, u32) {
    let word = |chunk: &[u8]| {
        let bytes = [chunk[0], chunk[1], chunk[2], chunk[3]];
        if big_endian {
            u32::from_be_bytes(bytes)
        } else {
            u32::from_le_bytes(bytes)
        }
    };
    for pair in data.chunks_exact(8) {
        s0 = s0.wrapping_add(word(&pair[..4])).wrapping_add(s1);
        s1 = s1.wrapping_add(word(&pair[4..])).wrapping_add(s0);
    }
    (s0, s1)
}

fn read_u16(bytes: &[u8], at: usize) -> io::Result<u16> {
    let slice = bytes.get(at..at + 2).ok_or_else(|| bad("short read"))?;
    Ok(u16::from_be_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], at: usize) -> io::Result<u32> {
    let slice = bytes.get(at..at + 4).ok_or_else(|| bad("short read"))?;
    Ok(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// A big-endian SQLite varint at `at`: its value and its length in bytes.
fn varint(bytes: &[u8], at: usize) -> io::Result<(u64, usize)> {
    let mut value: u64 = 0;
    for index in 0..9 {
        let byte = *bytes.get(at + index).ok_or_else(|| bad("varint past the end"))?;
        if index == 8 {
            return Ok(((value << 8) | u64::from(byte), 9));
        }
        value = (value << 7) | u64::from(byte & 0x7f);
        if byte & 0x80 == 0 {
            return Ok((value, index + 1));
        }
    }
    unreachable!("a varint ends within nine bytes")
}

fn serial_length(serial: u64) -> io::Result<usize> {
    Ok(match serial {
        0 | 8 | 9 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 6,
        6 | 7 => 8,
        10 | 11 => return Err(bad("reserved serial type")),
        n => usize::try_from((n - 12) / 2).map_err(|_| bad("serial length"))?,
    })
}

fn decode_value(serial: u64, bytes: &[u8]) -> io::Result<Value> {
    let signed = |bytes: &[u8]| {
        let mut value: i64 = if bytes.first().is_some_and(|byte| byte & 0x80 != 0) { -1 } else { 0 };
        for byte in bytes {
            value = (value << 8) | i64::from(*byte);
        }
        value
    };
    Ok(match serial {
        0 => Value::Null,
        1..=6 => Value::Integer(signed(bytes)),
        7 => Value::Real,
        8 => Value::Integer(0),
        9 => Value::Integer(1),
        n if n >= 12 && n % 2 == 0 => Value::Blob,
        n if n >= 13 => Value::Text(String::from_utf8_lossy(bytes).into_owned()),
        _ => return Err(bad("serial type")),
    })
}

/// The column names of a `CREATE TABLE` statement in declaration order, each
/// with whether it is the rowid itself (`INTEGER PRIMARY KEY`). Table
/// constraints (`CONSTRAINT`, `PRIMARY KEY (...)`, `FOREIGN KEY`, `UNIQUE`,
/// `CHECK`) are not columns.
pub(super) fn column_names(sql: &str) -> Option<Vec<(String, bool)>> {
    let open = sql.find('(')?;
    let close = sql.rfind(')')?;
    let body = sql.get(open + 1..close)?;
    let mut parts = Vec::new();
    let (mut depth, mut start, mut quote) = (0i32, 0usize, None::<char>);
    for (index, ch) in body.char_indices() {
        match (quote, ch) {
            (Some(open), _) if ch == open || (open == '[' && ch == ']') => quote = None,
            (Some(_), _) => {}
            (None, '`' | '"' | '\'' | '[') => quote = Some(ch),
            (None, '(') => depth += 1,
            (None, ')') => depth -= 1,
            (None, ',') if depth == 0 => {
                parts.push(&body[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[start..]);
    let mut columns = Vec::new();
    for part in parts {
        let part = part.trim();
        let first = part.split_whitespace().next()?;
        let upper = first.to_ascii_uppercase();
        if matches!(upper.as_str(), "CONSTRAINT" | "PRIMARY" | "FOREIGN" | "UNIQUE" | "CHECK") {
            continue;
        }
        let name = first.trim_matches(|ch| matches!(ch, '`' | '"' | '\'' | '[' | ']'));
        let rest: String = part[first.len()..]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_uppercase();
        let alias = rest.starts_with("INTEGER") && rest.contains("PRIMARY KEY");
        columns.push((name.to_owned(), alias));
    }
    Some(columns)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A database written by SQLite itself through Python's `sqlite3` module:
    /// page size 512 (so interior pages and overflow chains appear with few
    /// rows), WAL mode with automatic checkpoints off. 100 rows `ses_0001`..
    /// (odd ones in `/work/alpha`, even in `/work/beta`, `time_created` and
    /// `time_updated` 1_800_000_000_000 + n, `ses_0010` a child of `ses_0009`,
    /// rows 3, 50 and 120 with a 3000-byte `summary_diffs`), then an
    /// `ALTER TABLE ... ADD COLUMN`, 50 more rows, a checkpoint; then, in the
    /// log only: `ses_0007`'s `time_updated` set to 1_900_000_000_007, four
    /// rows `ses_wal_1..4` in one transaction and `ses_wal_5` in a last one.
    /// Both files were copied while the connection was still open. They are
    /// built into the test executable, which also runs on hosts without the
    /// source tree (the Windows job).
    const DB: &[u8] = include_bytes!("fixtures/opencode.db");
    const WAL: &[u8] = include_bytes!("fixtures/opencode.db-wal");

    fn copy_fixture(with_wal: bool) -> (std::path::PathBuf, std::path::PathBuf) {
        let mut random = [0u8; 8];
        crate::fsid::random_bytes(&mut random).expect("random bytes");
        let tag: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let directory = std::env::temp_dir().join(format!("cypress-sqlite-{tag}"));
        std::fs::create_dir_all(&directory).unwrap();
        let db = directory.join("opencode.db");
        std::fs::write(&db, DB).unwrap();
        if with_wal {
            let mut wal = db.as_os_str().to_owned();
            wal.push("-wal");
            std::fs::write(wal, WAL).unwrap();
        }
        (directory, db)
    }

    fn sessions(db: &Path) -> Vec<Vec<Value>> {
        read_columns(
            db,
            "session",
            &["id", "parent_id", "directory", "time_created", "time_updated"],
            10_000,
        )
        .expect("read")
    }

    #[test]
    fn the_rows_in_the_database_and_its_log_are_all_read() {
        let (directory, db) = copy_fixture(true);
        let rows = sessions(&db);
        // 150 rows were written before the checkpoint, 5 more only to the log,
        // and row 7's time_updated was changed only in the log.
        assert_eq!(rows.len(), 155);
        let find = |id: &str| rows.iter().find(|row| row[0].text() == Some(id)).cloned();
        let seventh = find("ses_0007").expect("row 7");
        assert_eq!(seventh[4], Value::Integer(1_900_000_000_007));
        let late = find("ses_wal_3").expect("a row only in the log");
        assert_eq!(late[2].text(), Some("/work/alpha"));
        assert_eq!(late[1], Value::Null);
        // A child session keeps its parent.
        let child = find("ses_0010").unwrap();
        assert_eq!(child[1].text(), Some("ses_0009"));
        // Rows with long text spill into overflow pages; the columns after the
        // long one still read.
        let long = find("ses_0003").unwrap();
        assert_eq!(long[3], Value::Integer(1_800_000_000_003));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn without_the_log_only_the_checkpointed_rows_are_read() {
        let (directory, db) = copy_fixture(false);
        let rows = sessions(&db);
        assert_eq!(rows.len(), 150);
        let seventh = rows.iter().find(|row| row[0].text() == Some("ses_0007")).unwrap();
        assert_eq!(seventh[4], Value::Integer(1_800_000_000_007));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_damaged_log_tail_is_ignored_and_a_damaged_file_is_an_error() {
        let (directory, db) = copy_fixture(true);
        let mut wal_path = db.as_os_str().to_owned();
        wal_path.push("-wal");
        // Garbage appended after the last frame is not a frame.
        let mut wal = std::fs::read(&wal_path).unwrap();
        let clean = wal.len();
        wal.extend(std::iter::repeat_n(0xa5, 536 * 2));
        std::fs::write(&wal_path, &wal).unwrap();
        assert_eq!(sessions(&db).len(), 155);
        // A flipped byte inside the last frame's page breaks its checksum: the
        // log's last commit is dropped and the reader sees an earlier state.
        wal.truncate(clean);
        let last = clean - 100;
        wal[last] ^= 0xff;
        std::fs::write(&wal_path, &wal).unwrap();
        assert!(sessions(&db).len() < 155);
        // Not a database at all.
        std::fs::write(&db, b"plain text, not a database file at all.......").unwrap();
        assert!(read_columns(&db, "session", &["id"], 10).is_err());
        // A table or column that does not exist.
        let (other, db) = copy_fixture(false);
        assert!(read_columns(&db, "nothing", &["id"], 10).is_err());
        assert!(read_columns(&db, "session", &["nothing"], 10).is_err());
        // The row limit holds.
        assert_eq!(read_columns(&db, "session", &["id"], 3).unwrap().len(), 3);
        let _ = std::fs::remove_dir_all(directory);
        let _ = std::fs::remove_dir_all(other);
    }

    #[test]
    fn column_names_skip_constraints_and_quotes() {
        let sql = "CREATE TABLE `session` (\n\t`id` text PRIMARY KEY,\n\t`parent_id` text,\n\t`time_created` integer NOT NULL, `extra` text DEFAULT 'a,b',\n\tCONSTRAINT `fk` FOREIGN KEY (`project_id`) REFERENCES `project`(`id`) ON DELETE CASCADE\n)";
        let names: Vec<String> = column_names(sql).unwrap().into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["id", "parent_id", "time_created", "extra"]);
        let aliased = column_names("CREATE TABLE t (n INTEGER PRIMARY KEY, x)").unwrap();
        assert_eq!(aliased, [("n".to_owned(), true), ("x".to_owned(), false)]);
        assert_eq!(column_names("no parentheses"), None);
    }

    #[test]
    fn varints_and_checksums_follow_the_file_format() {
        assert_eq!(varint(&[0x05], 0).unwrap(), (5, 1));
        assert_eq!(varint(&[0x81, 0x00], 0).unwrap(), (128, 2));
        assert_eq!(varint(&[0xff; 9], 0).unwrap(), (u64::MAX, 9));
        assert!(varint(&[0x81], 0).is_err());
        assert_eq!(decode_value(1, &[0xff]).unwrap(), Value::Integer(-1));
        assert_eq!(decode_value(6, &1_800_000_000_003i64.to_be_bytes()).unwrap(), Value::Integer(1_800_000_000_003));
        assert_eq!(decode_value(15, b"a").unwrap(), Value::Text("a".into()));
        assert!(serial_length(10).is_err());
        // Little- and big-endian checksums of the same words differ.
        let data = [1u8, 0, 0, 0, 2, 0, 0, 0];
        assert_eq!(checksum(&data, (0, 0), false), (1, 3));
        assert_ne!(checksum(&data, (0, 0), true), (1, 3));
    }
}
