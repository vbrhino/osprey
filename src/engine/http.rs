//! The HTTP text bits the console engines share: what goes into a request line and an auth header,
//! and what comes back out of a server's error body.

use std::fmt::Write as _;

/// Bytes of a server's error body the message quotes.
pub(crate) const ERROR_EXCERPT: usize = 300;

/// `bytes` in standard base64 with padding, as basic auth carries user and password.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> shift) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// `text` with every `%XX` replaced; None when an escape is not hex or the result is not UTF-8.
pub(crate) fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(text.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let high = hex_value(*bytes.get(at + 1)?)?;
            let low = hex_value(*bytes.get(at + 2)?)?;
            decoded.push(high * 16 + low);
            at += 3;
        } else {
            decoded.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

/// The value of a hex digit.
fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// The path with every non-ASCII byte as `%XX`, so a Cyrillic name reaches a server as UTF-8.
pub(crate) fn encode_non_ascii(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii() {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// The start of an error body, at most [`ERROR_EXCERPT`] bytes, cut on a character boundary.
pub(crate) fn excerpt(body: &str) -> String {
    let mut end = body.len().min(ERROR_EXCERPT);
    while !body.is_char_boundary(end) {
        end -= 1;
    }
    body[..end].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    // A percent escape that is no escape, or decodes to broken UTF-8, is a path the gate cannot read;
    // it must say so rather than pass the raw text on.
    #[test]
    fn only_a_decodable_path_decodes() {
        assert_eq!(percent_decode("a%2Fb"), Some("a/b".to_owned()));
        assert_eq!(percent_decode("a%2e%2eb"), Some("a..b".to_owned()));
        assert_eq!(percent_decode("a%2"), None, "a truncated escape");
        assert_eq!(percent_decode("a%zz"), None, "no hex digit");
        assert_eq!(percent_decode("%c3"), None, "half a UTF-8 character");
    }

    // A base64 of the wrong length still pads: basic auth with a short user name is refused by the
    // server as a malformed header.
    #[test]
    fn base64_pads_every_short_chunk() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"u"), "dQ==");
        assert_eq!(base64(b"u:p"), "dTpw");
        assert_eq!(base64(b"user:secret"), "dXNlcjpzZWNyZXQ=");
    }

    // A non-ASCII name sent raw arrives as mojibake; a multi-byte name has to become three escapes.
    #[test]
    fn a_non_ascii_name_becomes_escapes() {
        assert_eq!(encode_non_ascii("orders-2"), "orders-2");
        assert_eq!(encode_non_ascii("и"), "%D0%B8");
    }

    // An error body cut mid-character is invalid UTF-8 in the UI's message; a longer body is cut at
    // the limit so a page of HTML does not reach the grid.
    #[test]
    fn an_error_body_is_cut_on_a_character_boundary() {
        assert_eq!(excerpt("not found"), "not found");
        let body = "<html>éé".repeat(200);
        let cut = excerpt(&body);
        assert_eq!(cut.len(), ERROR_EXCERPT, "{cut}");
        assert!(cut.is_char_boundary(cut.len()));
        assert!(body.starts_with(&cut));
    }
}
