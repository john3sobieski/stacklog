//! Phone barcode scanner: barcode checks, photo decoding and the local server (stage 12).

use std::io::{Cursor, Read};
use std::net::{IpAddr, SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use tiny_http::{Header, Method, Request, Response, Server};

const PAGE: &str = include_str!("../assets/scan.html");
/// Largest photo side in pixels; the page downscales to 1600.
const MAX_SIDE: u32 = 4000;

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
    /// Result of connecting to our own address right after the start.
    SelfTest(Result<(), String>),
    /// The server stopped and no longer listens.
    Stopped(String),
}

/// Finds a product barcode on a JPEG or PNG photo.
pub fn decode(photo: &[u8]) -> Option<Barcode> {
    // Check the size before decoding: a tiny file can unpack into a huge image.
    let reader = image::ImageReader::new(Cursor::new(photo)).with_guessed_format().ok()?;
    let (width, height) = reader.into_dimensions().ok()?;
    if width > MAX_SIDE || height > MAX_SIDE {
        return None;
    }
    let found = rxing::helpers::detect_in_buffer(photo, None).ok()?;
    Barcode::parse(found.getText())
}

/// The address of this PC in the local network (no packets are sent).
fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// Local server that lives only while the scanner window is open.
pub struct ScanServer {
    pub url: String,
    stop: Arc<AtomicBool>,
}

impl ScanServer {
    pub fn start() -> Result<(Self, Receiver<ScanEvent>), String> {
        let ip = lan_ip().ok_or("No local network connection")?;
        let server = Server::http(SocketAddr::new(ip, 0)).map_err(|e| e.to_string())?;
        let addr = server.server_addr().to_ip().ok_or("No server address")?;
        let mut random = [0u8; 16];
        getrandom::fill(&mut random).map_err(|e| e.to_string())?;
        let token: String = random.iter().map(|b| format!("{b:02x}")).collect();
        let url = format!("http://{addr}/?t={token}");
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let (tx, rx) = channel();
        let test = tx.clone();
        std::thread::spawn(move || {
            let result = TcpStream::connect_timeout(&addr, Duration::from_secs(3));
            let _ = test.send(ScanEvent::SelfTest(result.map(drop).map_err(|e| e.to_string())));
        });
        std::thread::spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                match server.recv_timeout(Duration::from_millis(200)) {
                    Ok(Some(request)) => handle(request, &token, &tx),
                    Ok(None) => {}
                    Err(e) => {
                        let _ = tx.send(ScanEvent::Stopped(e.to_string()));
                        break;
                    }
                }
            }
        });
        Ok((Self { url, stop }, rx))
    }
}

impl Drop for ScanServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn reply(request: Request, status: u16, content_type: &str, body: &str) {
    let mut response = Response::from_string(body).with_status_code(status);
    if let Ok(header) = Header::from_bytes(&b"Content-Type"[..], content_type.as_bytes()) {
        response = response.with_header(header);
    }
    let _ = request.respond(response); // The phone may have disconnected.
}

fn handle(mut request: Request, token: &str, events: &Sender<ScanEvent>) {
    const TEXT: &str = "text/plain; charset=utf-8";
    let path = authorized_path(request.url(), token).map(String::from);
    let get = *request.method() == Method::Get;
    let post = *request.method() == Method::Post;
    match path.as_deref() {
        None => reply(request, 403, TEXT, "Forbidden"),
        Some("/") if get => reply(request, 200, "text/html; charset=utf-8", PAGE),
        Some("/scan") if post => {
            if !request.body_length().is_some_and(|n| n <= MAX_UPLOAD_BYTES) {
                return reply(request, 413, TEXT, "Photo is too large");
            }
            let mut photo = Vec::new();
            let limit = MAX_UPLOAD_BYTES as u64;
            if request.as_reader().take(limit).read_to_end(&mut photo).is_err() {
                return reply(request, 400, TEXT, "Upload failed");
            }
            let (event, message) = match decode(&photo) {
                Some(code) => {
                    let message = format!("Found: {}", code.as_str());
                    (ScanEvent::Found(code), message)
                }
                None => (ScanEvent::NotRecognized, "Barcode not recognized, try again".into()),
            };
            let _ = events.send(event);
            reply(request, 200, TEXT, &message);
        }
        _ => reply(request, 404, TEXT, "Not found"),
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
