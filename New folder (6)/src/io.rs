use std::fs;
use std::io;
use std::path::Path;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
}

impl Encoding {
    pub const fn label(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8 BOM",
            Encoding::Utf16Le => "UTF-16 LE",
            Encoding::Utf16Be => "UTF-16 BE",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LineEnding {
    Crlf,
    Lf,
}

impl LineEnding {
    pub const fn label(self) -> &'static str {
        match self {
            LineEnding::Crlf => "CRLF",
            LineEnding::Lf => "LF",
        }
    }
}

pub struct LoadedFile {
    /// NUL-terminated UTF-16 with CRLF line endings ready for Win32 EDIT control.
    pub wide_text: Vec<u16>,
    pub encoding: Encoding,
    pub line_ending: LineEnding,
}

pub fn load_file(path: &Path) -> io::Result<LoadedFile> {
    let bytes = fs::read(path)?;
    let (encoding, text) = decode_bytes(&bytes);
    drop(bytes);

    let line_ending = detect_line_ending(&text);
    let wide_text = to_edit_wide(&text);
    drop(text);

    Ok(LoadedFile {
        wide_text,
        encoding,
        line_ending,
    })
}

pub fn save_file(
    path: &Path,
    edit_utf16: &[u16],
    encoding: Encoding,
    line_ending: LineEnding,
) -> io::Result<()> {
    let raw = String::from_utf16_lossy(edit_utf16);
    let normalized = match line_ending {
        LineEnding::Crlf => raw,
        LineEnding::Lf => raw.replace("\r\n", "\n"),
    };

    match encoding {
        Encoding::Utf8 => fs::write(path, normalized.as_bytes()),
        Encoding::Utf8Bom => {
            let mut out = Vec::with_capacity(3 + normalized.len());
            out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            out.extend_from_slice(normalized.as_bytes());
            fs::write(path, &out)
        }
        Encoding::Utf16Le => {
            let mut out = Vec::with_capacity(2 + normalized.len() * 2);
            out.extend_from_slice(&[0xFF, 0xFE]);
            for u in normalized.encode_utf16() {
                out.extend_from_slice(&u.to_le_bytes());
            }
            fs::write(path, &out)
        }
        Encoding::Utf16Be => {
            let mut out = Vec::with_capacity(2 + normalized.len() * 2);
            out.extend_from_slice(&[0xFE, 0xFF]);
            for u in normalized.encode_utf16() {
                out.extend_from_slice(&u.to_be_bytes());
            }
            fs::write(path, &out)
        }
    }
}

fn decode_bytes(bytes: &[u8]) -> (Encoding, String) {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let s = String::from_utf8_lossy(&bytes[3..]).into_owned();
        return (Encoding::Utf8Bom, s);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return (Encoding::Utf16Le, String::from_utf16_lossy(&units));
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return (Encoding::Utf16Be, String::from_utf16_lossy(&units));
    }
    (Encoding::Utf8, String::from_utf8_lossy(bytes).into_owned())
}

fn detect_line_ending(text: &str) -> LineEnding {
    let bytes = text.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            if i > 0 && bytes[i - 1] == b'\r' {
                return LineEnding::Crlf;
            }
            return LineEnding::Lf;
        }
    }
    LineEnding::Crlf
}

/// Convert UTF-8 string to NUL-terminated UTF-16 with Win32 CRLF line breaks.
/// Replaces any embedded NUL characters with spaces so the EDIT control doesn't truncate.
fn to_edit_wide(text: &str) -> Vec<u16> {
    let mut out = Vec::with_capacity(text.len() + 1);
    let mut prev_cr = false;
    for ch in text.chars() {
        match ch {
            '\0' => {
                out.push(' ' as u16);
                prev_cr = false;
            }
            '\r' => {
                out.push('\r' as u16);
                prev_cr = true;
            }
            '\n' => {
                if !prev_cr {
                    out.push('\r' as u16);
                }
                out.push('\n' as u16);
                prev_cr = false;
            }
            _ => {
                if prev_cr {
                    out.push('\n' as u16);
                }
                let mut buf = [0u16; 2];
                for u in ch.encode_utf16(&mut buf).iter().copied() {
                    out.push(u);
                }
                prev_cr = false;
            }
        }
    }
    if prev_cr {
        out.push('\n' as u16);
    }
    out.push(0);
    out
}
