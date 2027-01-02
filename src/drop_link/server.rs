use percent_encoding::{NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use rustls::{ServerConfig, ServerConnection, StreamOwned, pki_types::PrivatePkcs8KeyDer};
use std::{
    fs::File,
    io::{self, Read, Seek, Write},
    net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
type Wire = StreamOwned<ServerConnection, TcpStream>;
const FILE_LIMIT: u64 = 256 * 1024 * 1024;
const SESSION_LIMIT: u64 = 1024 * 1024 * 1024;
const PAIR: Duration = Duration::from_secs(120);
const LIFE: Duration = Duration::from_secs(900);
fn random() -> io::Result<String> {
    let mut bytes = [0; 24];
    getrandom::fill(&mut bytes).map_err(|_| io::Error::other("Random source unavailable"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
pub fn addresses() -> Vec<Ipv4Addr> {
    let mut out: Vec<_> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|a| match a.ip() {
            std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip),
            _ => None,
        })
        .collect();
    out.sort();
    out.dedup();
    out
}
#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub size: u64,
    pub done: u64,
    pub state: &'static str,
    pub receive: bool,
    pub path: Option<PathBuf>,
    pub(super) file: Option<Arc<Mutex<File>>>,
}
impl Item {
    fn send(path: &Path) -> io::Result<Self> {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| io::Error::other("Filename"))?
            .to_owned();
        if !path.symlink_metadata()?.is_file() {
            return Err(io::Error::other("Select a regular file"));
        }
        let file = File::open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.len() > FILE_LIMIT {
            return Err(io::Error::other("File size"));
        }
        Ok(Self {
            name,
            size: meta.len(),
            done: 0,
            state: "Ready",
            receive: false,
            path: None,
            file: Some(Arc::new(Mutex::new(file))),
        })
    }
}
#[derive(Default, Clone)]
pub struct Snapshot {
    pub peer: String,
    pub code: String,
    pub approved: bool,
    pub items: Vec<Item>,
    pub incoming: String,
    pub outgoing: String,
}
impl Snapshot {
    pub fn progress(&self) -> (u64, u64) {
        self.items
            .iter()
            .filter(|v| v.state != "Cancelled" && v.state != "Failed")
            .fold((0, 0), |(a, b), i| (a + i.done, b + i.size))
    }
}
struct Inner {
    view: Snapshot,
    invite: Option<String>,
    auth: String,
    until: Instant,
    folder: Option<PathBuf>,
    received: u64,
}
pub(super) struct Shared {
    inner: Mutex<Inner>,
    stop: AtomicBool,
    pub(super) version: AtomicU64,
    clients: Mutex<Vec<(u64, TcpStream)>>,
}
impl Shared {
    fn change(&self) {
        self.version.fetch_add(1, Ordering::Release);
    }
    fn stop(&self) {
        self.stop.store(true, Ordering::Release);
        for (_, s) in self.clients.lock().unwrap().iter() {
            let _ = s.shutdown(Shutdown::Both);
        }
        self.change()
    }
    pub(super) fn expired(&self) -> bool {
        crate::shell::locked()
            || self.stop.load(Ordering::Acquire)
            || self.inner.lock().unwrap().until <= Instant::now()
    }
    fn progress(&self, i: usize, done: u64) -> io::Result<()> {
        let mut d = self.inner.lock().unwrap();
        if crate::shell::locked()
            || self.stop.load(Ordering::Acquire)
            || d.until <= Instant::now()
            || d.view.items[i].state != "Transferring"
        {
            return Err(io::Error::other("Cancelled"));
        }
        d.view.items[i].done = done;
        self.change();
        Ok(())
    }
}
pub struct Session {
    pub(super) shared: Arc<Shared>,
    pub address: SocketAddr,
    pub qr: Arc<qrcode::QrCode>,
    pub fingerprint: String,
    #[cfg(test)]
    cert: rustls::pki_types::CertificateDer<'static>,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.shared.stop()
    }
}
impl Session {
    pub fn start(ip: Ipv4Addr, folder: Option<PathBuf>) -> io::Result<Self> {
        if !(ip.is_private() || ip.is_loopback()) {
            return Err(io::Error::other("Private IPv4 required"));
        }
        let listener = TcpListener::bind((ip, 0))?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let invite = random()?;
        let link = format!("https://{address}/#{invite}");
        let qr =
            Arc::new(qrcode::QrCode::new(link.as_bytes()).map_err(|_| io::Error::other("QR"))?);
        let identity =
            rcgen::generate_simple_self_signed(vec![ip.to_string()]).map_err(io::Error::other)?;
        let cert = identity.cert.der().clone();
        let fingerprint = crate::extensions::digest(cert.as_ref());
        let key = PrivatePkcs8KeyDer::from(identity.signing_key.serialize_der());
        let config = Arc::new(
            ServerConfig::builder_with_provider(Arc::new(
                rustls::crypto::aws_lc_rs::default_provider(),
            ))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(io::Error::other)?
            .with_no_client_auth()
            .with_single_cert(vec![cert.clone()], key.into())
            .map_err(io::Error::other)?,
        );
        let shared = Arc::new(Shared {
            inner: Mutex::new(Inner {
                view: Snapshot::default(),
                invite: Some(invite),
                auth: random()?,
                until: Instant::now() + PAIR,
                folder,
                received: 0,
            }),
            stop: AtomicBool::new(false),
            version: AtomicU64::new(1),
            clients: Mutex::new(Vec::new()),
        });
        let server = shared.clone();
        thread::Builder::new()
            .name("RustBar Drop".into())
            .spawn(move || {
                let mut id = 0;
                while !server.expired() {
                    let (socket, peer) = match listener.accept() {
                        Ok(v) => v,
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(40));
                            continue;
                        }
                        Err(_) => break,
                    };
                    let mut clients = server.clients.lock().unwrap();
                    if clients.len() >= 6 || server.stop.load(Ordering::Acquire) {
                        continue;
                    }
                    let Ok(copy) = socket.try_clone() else {
                        continue;
                    };
                    id += 1;
                    clients.push((id, copy));
                    drop(clients);
                    let state = server.clone();
                    let cfg = config.clone();
                    if thread::Builder::new()
                        .name("Drop transfer".into())
                        .spawn(move || {
                            let result = serve(socket, peer, address, cfg, &state);
                            #[cfg(test)]
                            if let Err(e) = &result {
                                eprintln!("Transfer worker: {e}")
                            }
                            drop(result);
                            state.clients.lock().unwrap().retain(|(n, _)| *n != id);
                        })
                        .is_err()
                    {
                        server.clients.lock().unwrap().retain(|(n, _)| *n != id)
                    }
                }
                server.stop()
            })?;
        Ok(Self {
            shared,
            address,
            qr,
            fingerprint,
            #[cfg(test)]
            cert,
        })
    }
    pub fn view(&self) -> Snapshot {
        self.shared.inner.lock().unwrap().view.clone()
    }
    pub fn remaining(&self) -> u64 {
        self.shared
            .inner
            .lock()
            .unwrap()
            .until
            .saturating_duration_since(Instant::now())
            .as_secs()
    }
    pub fn approve(&self) {
        let mut d = self.shared.inner.lock().unwrap();
        if !d.view.peer.is_empty()
            && !d.view.approved
            && d.until > Instant::now()
            && !self.shared.stop.load(Ordering::Acquire)
        {
            d.view.approved = true;
            d.until = Instant::now() + LIFE;
            self.shared.change()
        }
    }
    pub fn offer(&self, path: &Path) -> bool {
        let Ok(item) = Item::send(path) else {
            return false;
        };
        let mut d = self.shared.inner.lock().unwrap();
        if !d.view.approved || d.view.items.len() >= 32 || d.until <= Instant::now() {
            return false;
        }
        d.view.items.push(item);
        self.shared.change();
        true
    }
    pub fn cancel(&self, i: usize) {
        let mut d = self.shared.inner.lock().unwrap();
        if let Some(item) = d.view.items.get_mut(i)
            && (item.state != "Complete" || !item.receive)
        {
            item.state = "Cancelled";
            item.file = None;
            self.shared.change()
        }
    }
    pub fn send_text(&self, text: String) {
        let mut d = self.shared.inner.lock().unwrap();
        if d.view.approved && text.len() <= 8192 {
            d.view.outgoing = text;
            self.shared.change()
        }
    }
}
fn safe_name(s: &str) -> Option<String> {
    if s.trim() != s
        || s.is_empty()
        || s.len() > 160
        || s.starts_with('.')
        || s.ends_with('.')
        || s.chars().any(|c| {
            c.is_control()
                || "<>:\"/\\|?*".contains(c)
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
    {
        return None;
    }
    let stem = s.split('.').next()?.trim().to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "AUX" | "NUL" | "PRN" | "CONIN$" | "CONOUT$"
    ) || ((stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.chars().count() == 4
        && stem.chars().last()?.is_numeric())
    {
        return None;
    }
    let ext = s
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    Some(
        if matches!(
            ext.as_str(),
            "png"
                | "jpg"
                | "jpeg"
                | "gif"
                | "webp"
                | "heic"
                | "mp4"
                | "mov"
                | "m4a"
                | "mp3"
                | "wav"
                | "pdf"
                | "txt"
                | "zip"
                | "docx"
                | "pptx"
                | "xlsx"
                | "csv"
                | "json"
                | "md"
                | "webm"
                | "avif"
        ) {
            s.into()
        } else {
            format!("{s}.download")
        },
    )
}

fn headers(w: &mut Wire, status: u16, kind: &str, n: u64) -> io::Result<()> {
    write!(
        w,
        "HTTP/1.1 {status} Response\r\nContent-Length: {n}\r\nContent-Type: {kind}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\nConnection: close\r\n\r\n"
    )
}
fn reply(w: &mut Wire, status: u16, kind: &str, data: &str) -> io::Result<()> {
    headers(w, status, kind, data.len() as u64)?;
    w.write_all(data.as_bytes())
}
const JSON: &str = "application/json";
fn status(w: &mut Wire, code: u16) -> io::Result<()> {
    reply(w, code, JSON, "{}")
}
fn serve(
    socket: TcpStream,
    peer: SocketAddr,
    address: SocketAddr,
    cfg: Arc<ServerConfig>,
    s: &Shared,
) -> io::Result<()> {
    // Winsock can inherit nonblocking mode from the listener. Each client owns a blocking worker.
    socket.set_nonblocking(false)?;
    let timeout = Some(Duration::from_secs(8));
    socket.set_read_timeout(timeout)?;
    socket.set_write_timeout(timeout)?;
    let tls = ServerConnection::new(cfg).map_err(io::Error::other)?;
    let mut w = StreamOwned::new(tls, socket);
    let result = handle(&mut w, peer, address, s);
    w.conn.send_close_notify();
    let _ = w.flush();
    result
}
fn handle(w: &mut Wire, peer: SocketAddr, address: SocketAddr, s: &Shared) -> io::Result<()> {
    let mut buf = [0; 16384];
    let mut len = 0;
    let started = Instant::now();
    let mut fields = [httparse::EMPTY_HEADER; 48];
    let mut req = httparse::Request::new(&mut fields);
    let end = loop {
        if len == buf.len() || started.elapsed() > Duration::from_secs(10) {
            return status(w, 400);
        }
        let n = w.read(&mut buf[len..])?;
        if n == 0 {
            return Ok(());
        }
        len += n;
        if let Some(end) = buf[..len].windows(4).position(|v| v == b"\r\n\r\n") {
            break end + 4;
        }
    };
    if !matches!(req.parse(&buf[..end]), Ok(httparse::Status::Complete(_))) {
        return status(w, 400);
    }
    let field = |key: &str| {
        req.headers
            .iter()
            .find(|h| h.name.eq_ignore_ascii_case(key))
            .and_then(|h| std::str::from_utf8(h.value).ok())
            .unwrap_or_default()
    };
    let method = req.method.unwrap_or_default();
    let path = req.path.unwrap_or_default();
    if field("host") != address.to_string()
        || !field("transfer-encoding").is_empty()
        || req
            .headers
            .iter()
            .filter(|h| h.name.eq_ignore_ascii_case("content-length"))
            .count()
            > 1
    {
        return status(w, 400);
    }
    if (!field("origin").is_empty() || method == "POST")
        && field("origin") != format!("https://{address}")
    {
        return status(w, 403);
    }
    if s.expired() {
        return status(w, 410);
    }
    match (method, path) {
        ("GET", "/") => {
            return reply(
                w,
                200,
                "text/html; charset=utf-8",
                include_str!("../../assets/drop/index.html"),
            );
        }
        ("GET", "/client.js") => {
            return reply(
                w,
                200,
                "text/javascript",
                include_str!("../../assets/drop/client.js"),
            );
        }
        ("GET", "/style.css") => {
            return reply(
                w,
                200,
                "text/css",
                include_str!("../../assets/drop/style.css"),
            );
        }
        _ => {}
    }
    let Some(key) = field("authorization").strip_prefix("Bearer ") else {
        return status(w, 403);
    };
    let size = field("content-length").parse::<u64>().unwrap_or(u64::MAX);
    if method == "POST" && path == "/pair" {
        let code = format!(
            "{:06}",
            getrandom::u64().map_err(|_| io::Error::other("Random source unavailable"))?
                % 1_000_000
        );
        let mut d = s.inner.lock().unwrap();
        if d.invite.as_deref() != Some(key) || d.until <= Instant::now() {
            drop(d);
            return status(w, 403);
        }
        d.invite = None;
        let agent = field("user-agent");
        let platform = ["iPhone", "iPad", "Android", "Windows", "Macintosh", "Linux"]
            .into_iter()
            .find(|n| agent.contains(n))
            .unwrap_or("Browser");
        d.view.peer = format!("{platform} · {}", peer.ip());
        d.view.code = code;
        let body = serde_json::json!({"key":d.auth,"code":d.view.code}).to_string();
        drop(d);
        s.change();
        return reply(w, 200, JSON, &body);
    }
    let d = s.inner.lock().unwrap();
    if key != d.auth || d.view.peer.is_empty() || d.until <= Instant::now() {
        drop(d);
        return status(w, 403);
    }
    if method == "GET" && path == "/state" {
        let data = if d.view.approved {
            let files = d
                .view
                .items
                .iter()
                .enumerate()
                .filter(|(_, x)| !x.receive && x.file.is_some())
                .map(|(i, x)| serde_json::json!({"id":i,"name":x.name,"size":x.size}))
                .collect::<Vec<_>>();
            serde_json::json!({"ok":true,"upload":d.folder.is_some(),"text":d.view.outgoing,"files":files})
        } else {
            serde_json::json!({"ok":false})
        };
        drop(d);
        return reply(w, 200, JSON, &data.to_string());
    }
    let approved = d.view.approved;
    drop(d);
    if !approved {
        return status(w, 403);
    }
    if method == "POST" && path == "/end" {
        status(w, 200)?;
        w.flush()?;
        s.stop();
        return Ok(());
    }
    let mut body = (&buf[end..len]).chain(&mut *w);
    if method == "POST" && path == "/text" && size <= 8192 {
        let mut bytes = vec![0; size as usize];
        body.read_exact(&mut bytes)?;
        let Ok(text) = String::from_utf8(bytes) else {
            return status(w, 400);
        };
        s.inner.lock().unwrap().view.incoming = text;
        s.change();
        return status(w, 200);
    }
    if method == "POST" && path == "/upload" {
        if size > FILE_LIMIT {
            return status(w, 413);
        }
        let Some(name) = percent_decode_str(field("x-filename"))
            .decode_utf8()
            .ok()
            .and_then(|n| safe_name(&n))
        else {
            return status(w, 400);
        };
        let (id, folder) = {
            let mut d = s.inner.lock().unwrap();
            let Some(folder) = d.folder.clone() else {
                drop(d);
                return status(w, 403);
            };
            let id = d.view.items.len();
            if id >= 32 || size + d.received > SESSION_LIMIT {
                drop(d);
                return status(w, 413);
            }
            d.received += size;
            d.view.items.push(Item {
                name: name.clone(),
                size,
                done: 0,
                state: "Transferring",
                receive: true,
                path: None,
                file: None,
            });
            (id, folder)
        };
        s.change();
        let result = receive(&mut body, s, id, &folder, &name, size);
        let mut d = s.inner.lock().unwrap();
        let item = &mut d.view.items[id];
        let ok = if let Ok(path) = result {
            item.name = path.file_name().unwrap().to_string_lossy().into_owned();
            item.path = Some(path);
            item.state = "Complete";
            true
        } else {
            if item.state != "Cancelled" {
                item.state = "Failed"
            }
            false
        };
        let saved = item.name.clone();
        drop(d);
        s.change();
        return reply(
            w,
            if ok { 200 } else { 409 },
            JSON,
            &serde_json::json!({"name":saved}).to_string(),
        );
    }
    if method == "GET"
        && let Some(i) = path
            .strip_prefix("/file/")
            .and_then(|n| n.parse::<usize>().ok())
    {
        let mut d = s.inner.lock().unwrap();
        let Some(item) = d.view.items.get_mut(i) else {
            drop(d);
            return status(w, 404);
        };
        let Some(f) = item.file.clone() else {
            drop(d);
            return status(w, 404);
        };
        if item.state == "Transferring" {
            drop(d);
            return status(w, 409);
        }
        item.done = 0;
        item.state = "Transferring";
        let size = item.size;
        let name = utf8_percent_encode(&item.name, NON_ALPHANUMERIC).to_string();
        drop(d);
        s.change();
        let result = (|| {
            let mut file = f.lock().unwrap();
            if file.metadata()?.len() != size {
                status(w, 409)?;
                return Err(io::Error::other("File changed"));
            }
            file.rewind()?;
            write!(
                w,
                "HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nContent-Disposition: attachment; filename*=UTF-8''{name}\r\nContent-Type: application/octet-stream\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n"
            )?;
            stream(&mut *file, w, size, s, i)?;
            w.flush()
        })();
        let mut d = s.inner.lock().unwrap();
        if d.view.items[i].state != "Cancelled" {
            d.view.items[i].state = if result.is_ok() { "Complete" } else { "Failed" }
        }
        s.change();
        return result;
    }
    status(w, 404)
}
fn stream(
    input: &mut impl Read,
    out: &mut impl Write,
    size: u64,
    s: &Shared,
    id: usize,
) -> io::Result<()> {
    let mut buf = [0; 65536];
    let mut done = 0;
    s.progress(id, 0)?;
    while done < size {
        let chunk = (size - done).min(buf.len() as u64) as usize;
        input.read_exact(&mut buf[..chunk])?;
        s.progress(id, done)?;
        out.write_all(&buf[..chunk])?;
        done += chunk as u64;
        s.progress(id, done)?
    }
    Ok(())
}
fn receive(
    input: &mut impl Read,
    s: &Shared,
    id: usize,
    folder: &Path,
    name: &str,
    size: u64,
) -> io::Result<PathBuf> {
    let mut temp = tempfile::Builder::new()
        .prefix(".rustbar-")
        .suffix(".part")
        .tempfile_in(folder)?;
    stream(input, &mut temp, size, s, id)?;
    temp.as_file().sync_all()?;
    #[cfg(windows)]
    {
        let mut zone = temp.path().as_os_str().to_os_string();
        zone.push(":Zone.Identifier");
        std::fs::write(zone, b"[ZoneTransfer]\r\nZoneId=3\r\n")?;
    }
    for n in 0..1000 {
        let target = folder.join(if n == 0 {
            name.to_owned()
        } else {
            format!("{n} - {name}")
        });
        let mut d = s.inner.lock().unwrap();
        if d.view.items[id].state == "Cancelled"
            || crate::shell::locked()
            || s.stop.load(Ordering::Acquire)
            || d.until <= Instant::now()
        {
            return Err(io::Error::other("Cancelled"));
        }
        match temp.persist_noclobber(&target) {
            Ok(_) => {
                d.view.items[id].state = "Complete";
                return Ok(target);
            }
            Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => temp = e.file,
            Err(e) => return Err(e.error),
        }
    }
    Err(io::Error::other("Too many collisions"))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
