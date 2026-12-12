//! Phone barcode scanner: skeleton (stage 12). The server is not implemented yet.
#![allow(dead_code)] // Remove once the UI uses this module.

/// Largest photo accepted from the phone.
pub const MAX_UPLOAD_BYTES: usize = 8 * 1024 * 1024;

/// What the barcode says about the item. CD and DVD cannot be told apart by the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeKind {
    Book,
    Disc,
}

/// A validated EAN-8, UPC-A or EAN-13 code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Barcode(String);

impl Barcode {
    /// Strips spaces and hyphens, then checks the length and the check digit.
    pub fn parse(input: &str) -> Option<Self> {
        let code: String = input.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
        if !matches!(code.len(), 8 | 12 | 13) || !code.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        // Weighted from the right: the check digit has weight 1, then 3, 1, 3...
        let sum: u32 = code
            .bytes()
            .rev()
            .enumerate()
            .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
            .sum();
        (sum % 10 == 0).then_some(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn kind(&self) -> CodeKind {
        let isbn = self.0.len() == 13 && (self.0.starts_with("978") || self.0.starts_with("979"));
        // 979-0 is ISMN (printed music), not a book ISBN.
        if isbn && !self.0.starts_with("9790") {
            CodeKind::Book
        } else {
            CodeKind::Disc
        }
    }

    /// Compares with a stored code; UPC-A equals the same EAN-13 with a leading zero.
    pub fn matches(&self, stored: &str) -> bool {
        Self::parse(stored).is_some_and(|other| {
            self.0.trim_start_matches('0') == other.0.trim_start_matches('0')
        })
    }
}

/// Checks a request target like `/scan?t=TOKEN` and returns the path if the token fits.
pub fn authorized_path<'a>(target: &'a str, token: &str) -> Option<&'a str> {
    let (path, query) = target.split_once('?')?;
    let given = query.split('&').find_map(|p| p.strip_prefix("t="))?;
    (!token.is_empty() && given == token).then_some(path)
}

/// Result of one photo, sent from the server thread to the UI.
#[derive(Debug)]
pub enum ScanEvent {
    Found(Barcode),
    NotRecognized,
}

/// Local server that lives only while the scanner window is open.
pub struct ScanServer;

impl ScanServer {
    /// TODO(12-2): bind to the LAN address, serve assets/scan.html, receive photos.
    pub fn start() -> Result<(Self, std::sync::mpsc::Receiver<ScanEvent>), String> {
        Err("Phone scanner is not implemented yet".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_codes() {
        for code in ["4006381333931", "036000291452", "96385074", "978-0-441-17271-9"] {
            assert!(Barcode::parse(code).is_some(), "{code}");
        }
    }

    #[test]
    fn rejects_bad_codes() {
        for code in ["", "123", "4006381333932", "40063813339ab"] {
            assert!(Barcode::parse(code).is_none(), "{code}");
        }
    }

    #[test]
    fn tells_books_from_discs() {
        assert_eq!(Barcode::parse("9780441172719").unwrap().kind(), CodeKind::Book);
        assert_eq!(Barcode::parse("4006381333931").unwrap().kind(), CodeKind::Disc);
    }

    #[test]
    fn upc_matches_ean_with_leading_zero() {
        let upc = Barcode::parse("036000291452").unwrap();
        assert!(upc.matches("0036000291452"));
        assert!(!upc.matches("4006381333931"));
    }

    #[test]
    fn checks_the_token() {
        assert_eq!(authorized_path("/scan?t=abc", "abc"), Some("/scan"));
        assert_eq!(authorized_path("/scan?t=abd", "abc"), None);
        assert_eq!(authorized_path("/scan", "abc"), None);
        assert_eq!(authorized_path("/scan?t=", ""), None);
    }
}
