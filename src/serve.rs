// `rablog serve`: serves the built site, and while watching, rebuilds when an
// input file changes and tells open pages to reload.

use crate::site::{self, Options};
use crate::util;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

struct State {
    version: u64,
    fingerprint: u64,
    checked: u64,
}

pub struct ServeConfig {
    pub site: String,
    pub out: String,
    pub host: String,
    pub port: String,
    pub watch: bool,
    pub drafts: bool,
    pub base_url: Option<String>,
}

fn content_type(path: &str) -> &'static str {
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "xml" => "application/xml; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "pdf" => "application/pdf",
        "mp4" => "video/mp4",
        _ => "application/octet-stream",
    }
}

fn send(stream: &mut TcpStream, status: &str, ctype: &str, extra: &str, body: &[u8], head_only: bool) {
    let cache = if ctype.starts_with("text/html") || ctype.starts_with("application/xml") { "no-cache" } else { "public, max-age=300" };
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: {}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: strict-origin-when-cross-origin\r\nX-Powered-By: Rattle (rablog)\r\n{}Connection: close\r\n\r\n",
        status,
        ctype,
        body.len(),
        cache,
        extra
    );
    let _ = stream.write_all(head.as_bytes());
    if !head_only {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
}

/// Rebuilds if an input changed since the last look (at most every 300 ms).
fn maybe_rebuild(cfg: &ServeConfig, state: &Arc<Mutex<State>>) {
    let mut s = match state.lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    let now = util::now_millis();
    if now < s.checked + 300 {
        return;
    }
    s.checked = now;
    let fp = site::fingerprint(&cfg.site);
    if fp == s.fingerprint {
        return;
    }
    s.fingerprint = fp;
    let t = Instant::now();
    let opts = Options { drafts: cfg.drafts, live_reload: true, base_url: cfg.base_url.clone() };
    match site::build(&cfg.site, &cfg.out, &opts) {
        Ok(stats) => {
            s.version += 1;
            println!("rablog: rebuilt {} pages in {:.1} ms", stats.pages, t.elapsed().as_micros() as f64 / 1000.0);
        }
        Err(e) => eprintln!("rablog: build failed: {}", e),
    }
}

fn handle(mut stream: TcpStream, cfg: &ServeConfig, state: &Arc<Mutex<State>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(20)));
    let mut buf = [0u8; 8192];
    let mut req: Vec<u8> = Vec::new();
    loop {
        let n = match stream.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        req.extend_from_slice(&buf[..n]);
        if req.windows(4).any(|w| w == b"\r\n\r\n") || req.len() > 16 * 1024 {
            break;
        }
    }
    let head = String::from_utf8_lossy(&req).to_string();
    let first = head.lines().next().unwrap_or("");
    let mut parts = first.split(' ');
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    if method != "GET" && method != "HEAD" {
        send(&mut stream, "405 Method Not Allowed", "text/plain; charset=utf-8", "", b"method not allowed\n", false);
        return;
    }
    let head_only = method == "HEAD";
    let raw_path = target.split('?').next().unwrap_or("/");
    let path = util::percent_decode(raw_path);

    if cfg.watch {
        maybe_rebuild(cfg, state);
    }
    if path == "/__rablog/version" {
        let v = state.lock().map(|s| s.version).unwrap_or(0);
        send(&mut stream, "200 OK", "text/plain; charset=utf-8", "", v.to_string().as_bytes(), head_only);
        return;
    }

    // Map the URL to a file under the output folder, refusing anything odd.
    let ok = path.starts_with('/')
        && !path.contains('\\')
        && !path.contains('\0')
        && path.split('/').all(|seg| seg.is_empty() || (!seg.starts_with('.') && seg != ".."));
    if !ok {
        send(&mut stream, "404 Not Found", "text/plain; charset=utf-8", "", b"not found\n", head_only);
        return;
    }
    let mut file = format!("{}{}", cfg.out, path);
    let is_dir = fs::metadata(&file).map(|m| m.is_dir()).unwrap_or(false);
    if is_dir {
        if !path.ends_with('/') {
            let loc = format!("Location: {}/\r\n", raw_path);
            send(&mut stream, "301 Moved Permanently", "text/plain; charset=utf-8", &loc, b"moved\n", head_only);
            return;
        }
        file.push_str("index.html");
    }
    match fs::read(&file) {
        Ok(body) => send(&mut stream, "200 OK", content_type(&file), "", &body, head_only),
        Err(_) => {
            let body = fs::read(format!("{}/404.html", cfg.out)).unwrap_or_else(|_| b"not found\n".to_vec());
            send(&mut stream, "404 Not Found", "text/html; charset=utf-8", "", &body, head_only);
        }
    }
}

pub fn serve(cfg: ServeConfig) -> Result<(), String> {
    let t = Instant::now();
    let opts = Options { drafts: cfg.drafts, live_reload: cfg.watch, base_url: cfg.base_url.clone() };
    let stats = site::build(&cfg.site, &cfg.out, &opts)?;
    println!("rablog: built {} pages ({} posts) in {:.1} ms", stats.pages, stats.posts, t.elapsed().as_micros() as f64 / 1000.0);
    let address = format!("{}:{}", cfg.host, cfg.port);
    let listener = TcpListener::bind(address.as_str()).map_err(|e| format!("cannot listen on {}: {}", address, e))?;
    let shown = if cfg.host == "0.0.0.0" { format!("localhost:{}", cfg.port) } else { address.clone() };
    if cfg.watch {
        println!("rablog: serving http://{}  (watching for changes, Ctrl+C to stop)", shown);
    } else {
        println!("rablog: serving http://{}", shown);
    }
    let state = Arc::new(Mutex::new(State { version: 1, fingerprint: site::fingerprint(&cfg.site), checked: util::now_millis() }));
    let cfg = Arc::new(cfg);
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            let cfg = cfg.clone();
            let state = state.clone();
            let _ = thread::spawn(move || handle(stream, &cfg, &state));
        }
    }
    Ok(())
}
