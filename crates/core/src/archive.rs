//! Reads a subject from the archive Gitea makes of its repository (`.tar.gz`), so a subject arrives in one download
//! straight from its `main` branch. The archive is untrusted: its size, unpacked size and every name are limited, and
//! only `subject.toml` and `lessons/<id>.toml` are taken from it.

use std::io::Read;

use anyhow::{Context, bail, ensure};

use crate::content::{self, MAX_BYTES};

/// The largest archive that will be downloaded.
pub const MAX_ARCHIVE_BYTES: usize = 8 * 1024 * 1024;
/// The most it may unpack to.
const MAX_UNPACKED: u64 = 32 * 1024 * 1024;
const BLOCK: usize = 512;

/// A subject's files as its authors wrote them.
pub struct Files {
    pub about: Vec<u8>,
    /// Each lesson's id and file.
    pub lessons: Vec<(String, Vec<u8>)>,
}

/// Unpacks a gzipped archive of a subject's repository.
pub fn unpack(gz: &[u8]) -> anyhow::Result<Files> {
    ensure!(gz.len() <= MAX_ARCHIVE_BYTES, "the subject is too large");
    let mut tar = Vec::new();
    flate2::read::GzDecoder::new(gz).take(MAX_UNPACKED + 1).read_to_end(&mut tar).context("the subject's archive")?;
    ensure!(tar.len() as u64 <= MAX_UNPACKED, "the subject is too large");
    let mut about = None;
    let mut lessons = Vec::new();
    for (name, bytes) in entries(&tar)? {
        // Gitea puts everything in a folder named after the repository.
        let Some((_, inside)) = name.split_once('/') else { continue };
        if inside == "subject.toml" {
            about = Some(bytes.to_vec());
        } else if let Some(file) = inside.strip_prefix("lessons/")
            && let Some(id) = file.strip_suffix(".toml")
        {
            ensure!(content::plain_id(id), "lesson file name {file:?}");
            ensure!(bytes.len() <= MAX_BYTES, "{file}: the file is too large");
            lessons.push((id.to_owned(), bytes.to_vec()));
        }
    }
    Ok(Files { about: about.context("the subject has no subject.toml")?, lessons })
}

/// The regular files in a tar archive, with their full names.
fn entries(tar: &[u8]) -> anyhow::Result<Vec<(String, &[u8])>> {
    let mut found = Vec::new();
    let mut at = 0;
    // A long name comes in an extended header just before its file.
    let mut long_name: Option<String> = None;
    while at + BLOCK <= tar.len() {
        let header = &tar[at..at + BLOCK];
        if header.iter().all(|&b| b == 0) {
            break;
        }
        let size = usize::try_from(octal(&header[124..136]).context("a size in the archive")?)?;
        let start = at + BLOCK;
        let end = start.checked_add(size).filter(|&end| end <= tar.len()).context("the archive is cut short")?;
        let body = &tar[start..end];
        match header[156] {
            b'0' | 0 => {
                let name = match long_name.take() {
                    Some(name) => name,
                    None => short_name(header)?,
                };
                found.push((name, body));
            }
            b'x' => long_name = pax_path(body)?,
            // Gitea's comment with the commit, folders and anything else.
            _ => long_name = None,
        }
        at = start + size.div_ceil(BLOCK) * BLOCK;
    }
    Ok(found)
}

fn text(field: &[u8]) -> anyhow::Result<&str> {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    Ok(std::str::from_utf8(&field[..end])?)
}

fn octal(field: &[u8]) -> anyhow::Result<u64> {
    let digits = text(field)?.trim_matches(|c: char| c == ' ' || c == '\0');
    if digits.is_empty() {
        return Ok(0);
    }
    Ok(u64::from_str_radix(digits, 8)?)
}

/// The name in a ustar header: its prefix, then its name.
fn short_name(header: &[u8]) -> anyhow::Result<String> {
    let name = text(&header[0..100])?;
    let prefix = if &header[257..262] == b"ustar" { text(&header[345..500])? } else { "" };
    Ok(if prefix.is_empty() { name.to_owned() } else { format!("{prefix}/{name}") })
}

/// The `path` record of an extended header, if it has one. Records are `<length> <key>=<value>\n`.
fn pax_path(body: &[u8]) -> anyhow::Result<Option<String>> {
    let mut rest = body;
    while !rest.is_empty() {
        let space = rest.iter().position(|&b| b == b' ').context("an extended header")?;
        let length: usize = std::str::from_utf8(&rest[..space])?.parse()?;
        ensure!(length > space + 1 && length <= rest.len(), "an extended header");
        let record = std::str::from_utf8(&rest[space + 1..length])?;
        let Some((key, value)) = record.strip_suffix('\n').and_then(|r| r.split_once('=')) else {
            bail!("an extended header");
        };
        if key == "path" {
            return Ok(Some(value.to_owned()));
        }
        rest = &rest[length..];
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn header(name: &str, size: usize, kind: u8) -> Vec<u8> {
        let mut h = vec![0u8; BLOCK];
        h[..name.len()].copy_from_slice(name.as_bytes());
        let size = format!("{size:011o}");
        h[124..135].copy_from_slice(size.as_bytes());
        h[156] = kind;
        h[257..262].copy_from_slice(b"ustar");
        h
    }

    fn add(tar: &mut Vec<u8>, name: &str, kind: u8, body: &[u8]) {
        tar.extend(header(name, body.len(), kind));
        tar.extend(body);
        tar.resize(tar.len().div_ceil(BLOCK) * BLOCK, 0);
    }

    fn gzip(tar: &[u8]) -> Vec<u8> {
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(tar).expect("gzip");
        z.finish().expect("gzip")
    }

    #[test]
    fn takes_the_subject_and_its_lessons_only() {
        let mut tar = Vec::new();
        add(&mut tar, "pax_global_header", b'g', b"52 comment=0123\n");
        add(&mut tar, "science/", b'5', b"");
        add(&mut tar, "science/README.md", b'0', b"# Science");
        add(&mut tar, "science/subject.toml", b'0', b"title = \"Science\"");
        add(&mut tar, "science/lessons/planets.toml", b'0', b"title = \"The planets\"");
        let long = format!("science/lessons/{}.toml", "a".repeat(60));
        let record = format!("path={long}\n");
        // The length counts itself and the space after it.
        let length = record.len() + 1;
        let record = format!("{} {record}", length + length.to_string().len());
        add(&mut tar, "PaxHeader", b'x', record.as_bytes());
        add(&mut tar, "cut-short-name", b'0', b"title = \"Long\"");
        tar.extend([0u8; BLOCK * 2]);
        let files = unpack(&gzip(&tar)).expect("unpacks");
        assert_eq!(files.about, b"title = \"Science\"");
        let ids: Vec<&str> = files.lessons.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["planets", "a".repeat(60).as_str()]);
    }

    #[test]
    fn refuses_a_strange_lesson_name_and_a_cut_archive() {
        let mut tar = Vec::new();
        add(&mut tar, "math/subject.toml", b'0', b"");
        add(&mut tar, "math/lessons/Bad Name.toml", b'0', b"");
        assert!(unpack(&gzip(&tar)).is_err());
        let mut cut = Vec::new();
        add(&mut cut, "math/subject.toml", b'0', &[b'a'; 600]);
        cut.truncate(BLOCK + 100);
        assert!(unpack(&gzip(&cut)).is_err());
    }

    #[test]
    fn refuses_what_is_not_an_archive() {
        assert!(unpack(b"not gzip").is_err());
    }
}
