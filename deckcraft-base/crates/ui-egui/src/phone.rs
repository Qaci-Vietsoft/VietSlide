//! An opt-in LAN remote. It cannot execute engine commands or access files.
//! Forms need no JavaScript; each session has a fresh, unlogged 256-bit capability.
use crate::SlideApp;
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

#[derive(Default)]
pub(crate) struct State {
    server: Option<Server>,
    panel: bool,
    texture: Option<egui::TextureHandle>,
}
struct Server {
    stop: Arc<AtomicBool>,
    notes: Arc<Mutex<Snapshot>>,
    actions: mpsc::Receiver<(u64, &'static str)>,
    url: String,
}
#[derive(Default)]
struct Snapshot {
    text: String,
    instance: Option<u64>,
    /// The phone page's words in the interface language, set on the UI thread (the server
    /// thread has no interface language of its own).
    words: Words,
}
#[derive(Clone)]
struct Words {
    lang: String,
    previous: String,
    next: String,
    black: String,
    refresh: String,
    not_started: String,
}
impl Default for Words {
    fn default() -> Self {
        Words {
            lang: "en".into(),
            previous: "Previous".into(),
            next: "Next".into(),
            black: "Black screen on/off".into(),
            refresh: "Refresh notes".into(),
            not_started: "The slide show has not started. Start it on the computer first.".into(),
        }
    }
}
impl Words {
    fn current() -> Self {
        Words {
            lang: crate::i18n::current().code().to_owned(),
            previous: tl!("Previous").into(),
            next: tl!("Next").into(),
            black: tl!("Black screen on/off").into(),
            refresh: tl!("Refresh notes").into(),
            not_started: tl!("The slide show has not started. Start it on the computer first.").into(),
        }
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

const MAX_BODY: usize = 65_536;

/// Read one bounded, non-chunked form request completely before dispatching it.
fn request(stream: &mut TcpStream) -> Result<(String, String), &'static str> {
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let mut input = Vec::new();
    let mut buffer = [0u8; 1024];
    let end = loop {
        if let Some(end) = input.windows(4).position(|part| part == b"\r\n\r\n") {
            if end + 4 > 8192 {
                return Err("431 Request Header Fields Too Large");
            }
            break end + 4;
        }
        if input.len() >= 8192 {
            return Err("431 Request Header Fields Too Large");
        }
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return Err("408 Request Timeout");
        }
        stream.set_read_timeout(Some(left)).map_err(|_| "400 Bad Request")?;
        let n = stream.read(&mut buffer).map_err(|_| "408 Request Timeout")?;
        if n == 0 {
            return Err("400 Bad Request");
        }
        input.extend_from_slice(&buffer[..n]);
    };
    let header = std::str::from_utf8(&input[..end]).map_err(|_| "400 Bad Request")?;
    let mut lines = header.split("\r\n");
    let mut first = lines.next().unwrap_or("").split_whitespace();
    let method = first.next().ok_or("400 Bad Request")?.to_owned();
    let path = first.next().filter(|path| path.starts_with('/')).ok_or("400 Bad Request")?.to_owned();
    if !matches!(first.next(), Some("HTTP/1.0" | "HTTP/1.1")) || first.next().is_some() {
        return Err("400 Bad Request");
    }
    let mut length = None;
    for line in lines.filter(|line| !line.is_empty()) {
        let (name, value) = line.split_once(':').ok_or("400 Bad Request")?;
        if name.is_empty() || name.trim() != name {
            return Err("400 Bad Request");
        }
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err("400 Bad Request");
        }
        if name.eq_ignore_ascii_case("content-length") {
            let value = value.trim();
            if length.is_some() || value.is_empty() || !value.bytes().all(|c| c.is_ascii_digit()) {
                return Err("400 Bad Request");
            }
            length = Some(value.parse::<usize>().map_err(|_| "413 Payload Too Large")?);
        }
    }
    let length = length.unwrap_or(0);
    if length > MAX_BODY {
        return Err("413 Payload Too Large");
    }
    let mut remaining = length.saturating_sub(input.len() - end);
    while remaining > 0 {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return Err("408 Request Timeout");
        }
        stream.set_read_timeout(Some(left)).map_err(|_| "400 Bad Request")?;
        let count = remaining.min(buffer.len());
        let n = stream.read(&mut buffer[..count]).map_err(|_| "408 Request Timeout")?;
        if n == 0 {
            return Err("400 Bad Request");
        }
        remaining -= n;
    }
    Ok((method, path))
}

/// Half-close the response, then allow the peer to observe EOF and finish its write side.
/// Dropping a socket with unread data can turn a valid HTTP response into a Windows TCP reset.
fn finish(stream: &mut TcpStream) {
    let _ = stream.flush();
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let deadline = std::time::Instant::now() + Duration::from_millis(200);
    let mut drained = 0;
    let mut buffer = [0u8; 4096];
    while drained < MAX_BODY * 2 {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
            break;
        }
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(n) => drained += n,
        }
    }
}

fn respond(mut stream: TcpStream, token: &str, notes: &Arc<Mutex<Snapshot>>, sender: &mpsc::SyncSender<(u64, &'static str)>) {
    // Winsock accepts inherit the listener's nonblocking mode. The bounded HTTP
    // reader needs to wait for delayed browser bytes, not interpret WouldBlock as
    // a timeout or silently lose part of the response.
    if let Err(error) = stream.set_nonblocking(false) {
        log::warn!("Cannot configure phone-control connection: {error}");
        return;
    }
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let (method, path) = match request(&mut stream) {
        Ok(request) => request,
        Err(status) => {
            let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n");
            finish(&mut stream);
            return;
        }
    };
    let base = format!("/{token}");
    let action = path.strip_prefix(&format!("{base}/")).filter(|path| matches!(*path, "next" | "previous" | "black"));
    let authorized = (method == "GET" && path == base) || (method == "POST" && action.is_some());
    let (instance, words) = notes.lock().map(|snapshot| (snapshot.instance, snapshot.words.clone())).unwrap_or_default();
    let (status, body) = if !authorized {
        ("403 Forbidden", "Access denied".into())
    } else if method == "POST" && instance.is_none() {
        ("409 Conflict", escape(&words.not_started))
    } else if method == "POST" {
        let cmd = match action {
            Some("next") => "show.next",
            Some("previous") => "show.previous",
            _ => "show.black",
        };
        if instance.is_none_or(|instance| sender.try_send((instance, cmd)).is_err()) {
            ("429 Too Many Requests", "Remote command queue is full".into())
        } else {
            let _ = write!(
                stream,
                "HTTP/1.1 303 See Other\r\nLocation: {base}\r\nContent-Length: 0\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
            );
            finish(&mut stream);
            return;
        }
    } else {
        let text = notes.lock().map(|value| escape(&value.text)).unwrap_or_default();
        let [lang, previous, next, black, refresh] = [&words.lang, &words.previous, &words.next, &words.black, &words.refresh].map(|w| escape(w));
        (
            "200 OK",
            format!(
                "<!doctype html><html lang={lang}><meta name=viewport content='width=device-width,initial-scale=1'><meta charset=utf-8><title>VietSlide</title><style>body{{font:20px system-ui;max-width:38em;margin:24px auto;padding:16px}}button{{font:inherit;padding:20px;margin:8px}}pre{{white-space:pre-wrap}}</style><h1>VietSlide</h1><form method=post action='{base}/previous'><button>{previous}</button></form><form method=post action='{base}/next'><button>{next}</button></form><form method=post action='{base}/black'><button>{black}</button></form><a href='{base}'>{refresh}</a><pre>{text}</pre></html>"
            ),
        )
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    finish(&mut stream);
}

pub(crate) fn configure(app: &mut SlideApp, p: &Value) -> Result<Value, String> {
    if p["on"] == false {
        app.phone = State::default();
        return Ok(json!({"on":false}));
    }
    if let Some(server) = &app.phone.server {
        app.phone.panel = true;
        return Ok(json!({"on":true,"url":server.url}));
    }
    if p["on"] != true {
        return Ok(json!({"on":false}));
    }
    let address = if let Some(ip) = p["address"].as_str() {
        ip.parse::<Ipv4Addr>().map_err(|_| "Enter a private IPv4 address")?
    } else {
        let socket = UdpSocket::bind("0.0.0.0:0").map_err(|_| "Cannot detect the LAN interface")?;
        socket.connect("192.0.2.1:9").map_err(|_| "Connect to Wi-Fi or supply a LAN address")?;
        match socket.local_addr().map_err(|_| "Cannot detect the LAN address")?.ip() {
            std::net::IpAddr::V4(ip) => ip,
            _ => return Err("Supply a private IPv4 address".into()),
        }
    };
    if !address.is_private() && !address.is_loopback() {
        return Err("Use a private LAN address; public listening is not supported".into());
    }
    let port = p.get("port").map(|value| value.as_u64().and_then(|n| u16::try_from(n).ok()).ok_or("Invalid port")).transpose()?.unwrap_or(0);
    let listener = TcpListener::bind((address, port)).map_err(|_| "Cannot start phone control on this address/port")?;
    listener.set_nonblocking(true).map_err(|_| "Cannot configure phone server")?;
    let bound = listener.local_addr().map_err(|_| "Cannot read phone server address")?;
    let mut random = [0u8; 32];
    getrandom::fill(&mut random).map_err(|_| "Cannot create a secure session token")?;
    let token = random.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let url = format!("http://{bound}/{token}");
    let stop = Arc::new(AtomicBool::new(false));
    let notes = Arc::new(Mutex::new(Snapshot::default()));
    let (sender, actions) = mpsc::sync_channel(8);
    let worker_stop = stop.clone();
    let worker_notes = notes.clone();
    std::thread::Builder::new()
        .name("vietslide-phone".into())
        .spawn(move || {
            while !worker_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => respond(stream, &token, &worker_notes, &sender),
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(25)),
                    Err(_) => break,
                }
            }
        })
        .map_err(|_| "Cannot start phone control worker")?;
    app.phone.server = Some(Server { stop, notes, actions, url: url.clone() });
    app.phone.panel = true;
    Ok(json!({"on":true,"url":url}))
}

pub(crate) fn poll(app: &mut SlideApp, ctx: &egui::Context) {
    let (url, pending) = {
        let Some(server) = &app.phone.server else { return };
        if let Ok(mut notes) = server.notes.lock() {
            notes.instance = app.show.as_ref().map(|show| show.instance);
            notes.text = app
                .session
                .active()
                .and_then(|st| {
                    let index = app.show.as_ref().map(|show| show.state.slide).unwrap_or(st.selection.slide);
                    st.doc.slides.get(index).map(|slide| {
                        let heading = crate::i18n::fmt(tl!("Slide {n}"), &[("n", &(index + 1).to_string())]);
                        format!("{heading}\n{}\n\n{}", slide.title(), slide.notes_text())
                    })
                })
                .unwrap_or_else(|| tl!("No presentation is open.").into());
            notes.words = Words::current();
        }
        let mut pending = Vec::new();
        for _ in 0..8 {
            let Ok((instance, command)) = server.actions.try_recv() else { break };
            pending.push((instance, command));
        }
        (server.url.clone(), pending)
    };
    for (instance, command) in pending {
        if app.show.as_ref().is_some_and(|show| show.instance == instance) {
            crate::show::run_remote(app, ctx, command);
        }
    }
    if let Some(server) = &app.phone.server
        && let Ok(mut notes) = server.notes.lock()
    {
        notes.instance = app.show.as_ref().map(|show| show.instance);
        notes.text = app
            .session
            .active()
            .and_then(|st| {
                let index = app.show.as_ref().map(|show| show.state.slide).unwrap_or(st.selection.slide);
                st.doc.slides.get(index).map(|slide| {
                    let heading = crate::i18n::fmt(tl!("Slide {n}"), &[("n", &(index + 1).to_string())]);
                    format!("{heading}\n{}\n\n{}", slide.title(), slide.notes_text())
                })
            })
            .unwrap_or_else(|| tl!("No presentation is open.").into());
        notes.words = Words::current();
    }
    ctx.request_repaint_after(Duration::from_millis(100));
    if !app.phone.panel {
        return;
    }
    if app.phone.texture.is_none()
        && let Ok(code) = qrcode::QrCode::new(url.as_bytes())
    {
        let size = code.width() + 8;
        let mut image = egui::ColorImage::filled([size, size], egui::Color32::WHITE);
        for y in 0..code.width() {
            for x in 0..code.width() {
                if code[(x, y)] == qrcode::Color::Dark {
                    image[(x + 4, y + 4)] = egui::Color32::BLACK;
                }
            }
        }
        app.phone.texture = Some(ctx.load_texture("vietslide-phone-qr", image, egui::TextureOptions::NEAREST));
    }
    let mut stop = false;
    egui::Window::new(crate::i18n::t("Phone Control")).open(&mut app.phone.panel).show(ctx, |ui| {
        ui.label(crate::i18n::t(
            "Use the same trusted Wi-Fi. Scan the QR code. Anyone with this link can control the show and read notes until you stop sharing.",
        ));
        if let Some(texture) = &app.phone.texture {
            ui.add(egui::Image::new((texture.id(), egui::vec2(240.0, 240.0)))).on_hover_text(crate::i18n::t("Phone pairing QR code"));
        }
        ui.add(egui::TextEdit::singleline(&mut url.clone()).interactive(false).desired_width(500.0));
        if ui.button(crate::i18n::t("Copy pairing link")).clicked() {
            ctx.copy_text(url.clone());
        }
        stop = ui.button(crate::i18n::t("Stop phone control")).clicked();
    });
    if stop || !app.phone.panel {
        app.phone = State::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepted_nonblocking_connections_wait_for_delayed_request_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let (ready, accepted) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            let (sender, _) = mpsc::sync_channel(1);
            let stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(1)),
                    Err(error) => panic!("accept: {error}"),
                }
            };
            ready.send(()).unwrap();
            let notes = Arc::new(Mutex::new(Snapshot { text: "Delayed browser request".into(), instance: None, ..Default::default() }));
            respond(stream, "test-token", &notes, &sender);
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
        accepted.recv_timeout(Duration::from_secs(3)).unwrap();
        std::thread::sleep(Duration::from_millis(75));
        client.write_all(b"GET /test-token HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
        client.shutdown(std::net::Shutdown::Write).unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        worker.join().unwrap();
        assert!(response.starts_with("HTTP/1.1 200"));
        assert!(response.contains("Delayed browser request"));
    }

    fn exchange(headers: &str, body: &[u8], active: bool) -> (String, bool) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (sender, receiver) = mpsc::sync_channel(8);
        let worker = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let notes =
                Arc::new(Mutex::new(Snapshot { text: "Ghi chú tiếng Việt".into(), instance: active.then_some(1), ..Default::default() }));
            respond(stream, "test-token", &notes, &sender);
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
        client.write_all(headers.as_bytes()).unwrap();
        for chunk in body.chunks(311) {
            client.write_all(chunk).unwrap();
            std::thread::yield_now();
        }
        client.shutdown(std::net::Shutdown::Write).unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        worker.join().unwrap();
        (response, receiver.try_recv().is_ok())
    }
    #[test]
    fn fragmented_form_bodies_return_complete_http_responses_without_reset() {
        for size in [0, 1, 4096, MAX_BODY] {
            let (reply, queued) =
                exchange(&format!("POST /test-token/next HTTP/1.1\r\nHost: localhost\r\nContent-Length: {size}\r\n\r\n"), &vec![b'x'; size], false);
            assert!(reply.starts_with("HTTP/1.1 409"), "size {size}");
            let (head, body) = reply.split_once("\r\n\r\n").unwrap();
            let length = head.lines().find_map(|line| line.strip_prefix("Content-Length: ")).unwrap().parse::<usize>().unwrap();
            assert_eq!(body.len(), length);
            assert!(!queued);
        }
    }
    #[test]
    fn malformed_or_incomplete_requests_never_enqueue_navigation() {
        for (headers, body, status) in [
            ("Content-Length: 4\r\n", b"xx".as_slice(), "400"),
            ("Content-Length: 0\r\nContent-Length: 0\r\n", b"".as_slice(), "400"),
            ("Transfer-Encoding: chunked\r\n", b"0\r\n\r\n".as_slice(), "400"),
            ("Content-Length: 65537\r\n", b"".as_slice(), "413"),
        ] {
            let (reply, queued) = exchange(&format!("POST /test-token/next HTTP/1.1\r\nHost: localhost\r\n{headers}\r\n"), body, true);
            assert!(reply.starts_with(&format!("HTTP/1.1 {status}")));
            assert!(!queued);
        }
    }
    #[test]
    fn notes_are_html_escaped() {
        assert_eq!(escape("<script>&\""), "&lt;script&gt;&amp;&quot;");
    }
    #[test]
    fn phone_remote_requires_a_token_and_advances_the_running_show() {
        let mut h = crate::test_harness::harness(deckcraft_engine::Session::with_new(), crate::Services::default());
        h.run_steps(2);
        h.state_mut().run("slide.new", json!({})).unwrap();
        h.state_mut().run("show.start", json!({"from":0})).unwrap();
        h.run_steps(3);
        let result = configure(h.state_mut(), &json!({"on":true,"address":"127.0.0.1","port":0})).unwrap();
        h.run_steps(2);
        let address = result["url"].as_str().unwrap().strip_prefix("http://").unwrap();
        let (host, token) = address.split_once('/').unwrap();
        let send = |path: &str, method: &str| {
            let mut stream = TcpStream::connect(host).unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            write!(stream, "{method} {path} HTTP/1.1\r\nHost: {host}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            let mut reply = String::new();
            stream.read_to_string(&mut reply).unwrap();
            reply
        };
        assert!(send("/invalid/next", "POST").starts_with("HTTP/1.1 403"));
        let before = h.state().show.as_ref().unwrap().state.slide;
        assert!(send(&format!("/{token}/next"), "POST").starts_with("HTTP/1.1 303"));
        h.run_steps(5);
        assert!(h.state().show.as_ref().unwrap().state.slide > before);
        configure(h.state_mut(), &json!({"on":false})).unwrap();
        assert!(h.state().phone.server.is_none());
    }
}
