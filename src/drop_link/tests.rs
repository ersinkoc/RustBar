use super::*;
use rustls::{ClientConfig, ClientConnection, RootCertStore, pki_types::ServerName};
use std::fs;

fn decode(code: &qrcode::QrCode) -> String {
    let n = code.width();
    let size = (n + 8) * 5;
    let mut image = vec![255; size * size];
    for y in 0..n {
        for x in 0..n {
            if code[(x, y)] == qrcode::Color::Dark {
                for v in (y + 4) * 5..(y + 5) * 5 {
                    image[v * size + (x + 4) * 5..v * size + (x + 5) * 5].fill(0)
                }
            }
        }
    }
    let mut reader = quircs::Quirc::default();
    let qr = reader
        .identify(size, size, &image)
        .next()
        .unwrap()
        .unwrap()
        .decode()
        .unwrap();
    String::from_utf8(qr.payload).unwrap()
}
fn client(s: &Session) -> StreamOwned<ClientConnection, TcpStream> {
    let mut roots = RootCertStore::empty();
    roots.add(s.cert.clone()).unwrap();
    let config = ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(&[&rustls::version::TLS13])
    .unwrap()
    .with_root_certificates(roots)
    .with_no_client_auth();
    let socket = TcpStream::connect_timeout(&s.address, Duration::from_secs(3)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(6)))
        .unwrap();
    StreamOwned::new(
        ClientConnection::new(
            Arc::new(config),
            ServerName::IpAddress(s.address.ip().into()),
        )
        .unwrap(),
        socket,
    )
}
fn call(s: &Session, path: &str, key: &str, data: &[u8]) -> (u16, Vec<u8>) {
    let mut c = client(s);
    let method = if matches!(path, "/pair" | "/upload" | "/text") {
        "POST"
    } else {
        "GET"
    };
    let a = s.address;
    write!(c,"{method} {path} HTTP/1.1\r\nHost: {a}\r\nOrigin: https://{a}\r\nAuthorization: Bearer {key}\r\nX-Filename: lake%20view.jpg\r\nContent-Length: {}\r\n\r\n",data.len()).unwrap();
    c.write_all(data).unwrap();
    c.flush().unwrap();
    let mut out = vec![];
    c.read_to_end(&mut out).unwrap();
    let end = out.windows(4).position(|v| v == b"\r\n\r\n").unwrap() + 4;
    (
        std::str::from_utf8(&out[9..12]).unwrap().parse().unwrap(),
        out[end..].to_vec(),
    )
}
fn pair(s: &Session) -> String {
    let url = decode(&s.qr);
    let invite = url
        .strip_prefix(&format!("https://{}/#", s.address))
        .unwrap();
    let (status, result) = call(s, "/pair", invite, &[]);
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&result).unwrap();
    assert_eq!(s.view().code, v["code"]);
    assert_eq!(call(s, "/pair", invite, &[]).0, 403);
    v["key"].as_str().unwrap().into()
}
#[test]
fn qr_approval_transfer_collision_and_shutdown() {
    let dir = tempfile::tempdir().unwrap();
    let s = Session::start(Ipv4Addr::LOCALHOST, Some(dir.path().into())).unwrap();
    assert_eq!(s.fingerprint, crate::extensions::digest(s.cert.as_ref()));
    for path in ["/", "/client.js", "/style.css"] {
        assert_eq!(call(&s, path, "", &[]).0, 200)
    }
    let key = pair(&s);
    assert_eq!(call(&s, "/state", &key, &[]).1, br#"{"ok":false}"#);
    assert_eq!(call(&s, "/upload", &key, &[]).0, 403);
    assert_eq!(call(&s, "/text", &key, b"wait").0, 403);
    s.approve();
    let bytes = (0..1_048_579).map(|i| (i % 251) as u8).collect::<Vec<_>>();
    let path = dir.path().join("lake view.jpg");
    fs::write(&path, b"existing").unwrap();
    assert_eq!(call(&s, "/upload", &key, &bytes).0, 200);
    assert_eq!(fs::read(&path).unwrap(), b"existing");
    let file = dir.path().join("1 - lake view.jpg");
    assert!(fs::read(&file).unwrap() == bytes);
    assert!(s.offer(&file));
    let (status, got) = call(&s, "/file/1", &key, &[]);
    assert_eq!(status, 200);
    assert!(got == bytes);
    assert_eq!(
        s.view().progress(),
        (bytes.len() as u64 * 2, bytes.len() as u64 * 2)
    );
    assert_eq!(call(&s, "/text", &key, b"hello").0, 200);
    assert_eq!(s.view().incoming, "hello");
    assert_eq!(call(&s, "/text", &key, &[4; 8192]).0, 200);
    s.send_text("https://example.invalid".into());
    let state: serde_json::Value =
        serde_json::from_slice(&call(&s, "/state", &key, &[]).1).unwrap();
    assert_eq!(state["text"], "https://example.invalid");
    assert_eq!(state["files"][0]["id"], 1);
    s.cancel(1);
    assert_eq!(call(&s, "/file/1", &key, &[]).0, 404);
    let address = s.address;
    drop(s);
    for _ in 0..30 {
        thread::sleep(Duration::from_millis(20));
        if TcpStream::connect_timeout(&address, Duration::from_millis(80)).is_err() {
            return;
        }
    }
    panic!("Listener remained active")
}
#[test]
fn send_only_and_expiry() {
    let s = Session::start(Ipv4Addr::LOCALHOST, None).unwrap();
    let key = pair(&s);
    s.approve();
    assert_eq!(call(&s, "/upload", &key, b"x").0, 403);
    s.shared.inner.lock().unwrap().until = Instant::now();
    assert!(s.shared.expired());
    assert!(Session::start(Ipv4Addr::UNSPECIFIED, None).is_err());
}
#[test]
fn filenames_and_limits() {
    for n in [
        "..",
        "..\\x",
        "target:stream",
        "/tmp/x",
        "CON.jpg",
        "LPT1",
        " file",
        "a.",
        "bad\nname",
    ] {
        assert!(safe_name(n).is_none())
    }
    assert_eq!(safe_name("invoice.exe").unwrap(), "invoice.exe.download");
    assert_eq!(safe_name("company.pdf").unwrap(), "company.pdf");
    assert_eq!(safe_name("İzmir 風.png").unwrap(), "İzmir 風.png")
}
#[test]
fn cancel_during_receive_discards_partial_file() {
    let dir = tempfile::tempdir().unwrap();
    let s = Session::start(Ipv4Addr::LOCALHOST, Some(dir.path().into())).unwrap();
    let key = pair(&s);
    s.approve();
    let mut c = client(&s);
    let a = s.address;
    write!(c,"POST /upload HTTP/1.1\r\nHost: {a}\r\nOrigin: https://{a}\r\nAuthorization: Bearer {key}\r\nX-Filename: lake.jpg\r\nContent-Length: 65537\r\n\r\n").unwrap();
    c.write_all(&vec![4; 65536]).unwrap();
    c.flush().unwrap();
    for _ in 0..150 {
        if s.view().items.first().is_some_and(|i| i.done > 0) {
            break;
        }
        thread::sleep(Duration::from_millis(10))
    }
    assert_eq!(s.view().items[0].done, 65536);
    s.cancel(0);
    c.write_all(&[1]).unwrap();
    c.flush().unwrap();
    let mut result = Vec::new();
    c.read_to_end(&mut result).unwrap();
    assert!(result.starts_with(b"HTTP/1.1 409"));
    assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    assert_eq!(s.view().items[0].state, "Cancelled");
    assert_eq!(call(&s, "/upload", &key, b"retry").0, 200)
}

#[test]
#[ignore = "Requires Edge and playwright-core. Loopback only."]
fn mobile_layout_round_trip() {
    use std::process::{Command, Stdio};
    for device in ["Pixel 7", "iPhone 13"] {
        let dir = tempfile::tempdir().unwrap();
        let s = Session::start(Ipv4Addr::LOCALHOST, Some(dir.path().into())).unwrap();
        let outgoing = dir.path().join("out.txt");
        fs::write(&outgoing, b"from desktop").unwrap();
        let url = decode(&s.qr);
        let mut child = Command::new("node")
            .arg("scripts/drop-browser.cjs")
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let input = serde_json::json!({"url":url,"der":s.cert.as_ref(),"device":device});
        serde_json::to_writer(child.stdin.take().unwrap(), &input).unwrap();
        let start = Instant::now();
        let mut approved = false;
        loop {
            if let Some(result) = child.try_wait().unwrap() {
                assert!(result.success(), "{device}");
                break;
            }
            if start.elapsed() > Duration::from_secs(40) {
                let _ = child.kill();
                let _ = child.wait();
                panic!("Browser timeout")
            }
            if !approved && !s.view().peer.is_empty() {
                s.approve();
                assert!(s.offer(&outgoing));
                s.send_text("Desktop link test".into());
                approved = true;
            }
            thread::sleep(Duration::from_millis(40))
        }
        assert_eq!(s.view().incoming, "Mobile link test");
        assert_eq!(fs::read(dir.path().join("first.txt")).unwrap(), b"one");
        assert_eq!(fs::read(dir.path().join("second.txt")).unwrap(), b"two");
        assert!(s.shared.expired());
    }
}
