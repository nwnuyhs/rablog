// `rablog serve`: serves the built site, and while watching, rebuilds when an
// input file changes and tells open pages to reload.
//
// With RABLOG_ADMIN_PASSWORD set, it also serves a writing admin at /admin/:
// sign in, write, edit and delete posts, upload images; every save rebuilds
// the site. The admin only answers on localhost or behind an HTTPS proxy.

use crate::admin_page;
use crate::config;
use crate::markdown;
use crate::site::{self, Options};
use crate::util::{self, escape_html, escape_json};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

struct Admin {
    password: String,
    /// (token, expires at, unix seconds)
    sessions: Vec<(String, u64)>,
    /// (client address, time) of failed sign-ins
    fails: Vec<(String, u64)>,
}

struct State {
    version: u64,
    fingerprint: u64,
    checked: u64,
    /// The site's path prefix, "" or "/blog".
    root: String,
    zh: bool,
    title: String,
    admin: Option<Admin>,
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

const SESSION_SECS: u64 = 7 * 24 * 3600;
const MAX_UPLOAD: usize = 12 * 1024 * 1024;
const MAX_TEXT: usize = 2 * 1024 * 1024;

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

/// Admin responses: never cached, never framed, never indexed.
fn send_admin(stream: &mut TcpStream, status: &str, ctype: &str, extra: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nX-Robots-Tag: noindex, nofollow\r\nReferrer-Policy: same-origin\r\nContent-Security-Policy: default-src 'self'; img-src 'self' data: https:; style-src 'self' 'unsafe-inline'; script-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'\r\n{}Connection: close\r\n\r\n",
        status,
        ctype,
        body.len(),
        extra
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn json(stream: &mut TcpStream, status: &str, extra: &str, body: &str) {
    send_admin(stream, status, "application/json; charset=utf-8", extra, body.as_bytes());
}

fn fail(stream: &mut TcpStream, status: &str, msg: &str) {
    json(stream, status, "", &format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(msg)));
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

/// Rebuilds now (after an admin change), whether or not we are watching.
fn rebuild_now(cfg: &ServeConfig, state: &Arc<Mutex<State>>) -> Result<(), String> {
    let mut s = state.lock().map_err(|_| String::from("busy"))?;
    let t = Instant::now();
    let opts = Options { drafts: cfg.drafts, live_reload: cfg.watch, base_url: cfg.base_url.clone() };
    let stats = site::build(&cfg.site, &cfg.out, &opts)?;
    s.fingerprint = site::fingerprint(&cfg.site);
    s.version += 1;
    println!("rablog: admin change, rebuilt {} pages in {:.1} ms", stats.pages, t.elapsed().as_micros() as f64 / 1000.0);
    Ok(())
}

// ---------------------------------------------------------------- requests

fn header(head: &str, name: &str) -> Option<String> {
    for line in head.split("\r\n").skip(1) {
        if let Some(c) = line.find(':') {
            if line[..c].trim().eq_ignore_ascii_case(name) {
                return Some(line[c + 1..].trim().to_string());
            }
        }
    }
    None
}

fn cookie(head: &str, name: &str) -> String {
    let all = header(head, "cookie").unwrap_or_default();
    for part in all.split(';') {
        let part = part.trim();
        if let Some(eq) = part.find('=') {
            if &part[..eq] == name {
                return part[eq + 1..].to_string();
            }
        }
    }
    String::new()
}

fn query(target: &str, key: &str) -> String {
    let q = match target.find('?') {
        Some(i) => &target[i + 1..],
        None => return String::new(),
    };
    for kv in q.split('&') {
        let (k, v) = match kv.find('=') {
            Some(i) => (&kv[..i], &kv[i + 1..]),
            None => (kv, ""),
        };
        if k == key {
            return util::percent_decode(&v.replace('+', " "));
        }
    }
    String::new()
}

/// Reads the rest of a request body, up to `max` bytes.
fn read_body(stream: &mut TcpStream, mut body: Vec<u8>, head: &str, max: usize) -> Result<Vec<u8>, &'static str> {
    let len: usize = header(head, "content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    if len > max {
        return Err("too large");
    }
    let mut buf = vec![0u8; 65536];
    while body.len() < len {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => body.extend_from_slice(&buf[..n]),
        }
    }
    if body.len() < len {
        return Err("incomplete body");
    }
    body.truncate(len);
    Ok(body)
}

/// Compares without stopping at the first difference.
fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut d: u8 = 0;
    for i in 0..a.len() {
        d |= a[i] ^ b[i];
    }
    d == 0
}

fn random_token() -> Option<String> {
    let mut f = fs::File::open("/dev/urandom").ok()?;
    let mut b = [0u8; 24];
    f.read_exact(&mut b).ok()?;
    let mut s = String::new();
    for x in b.iter() {
        s.push_str(&format!("{:02x}", x));
    }
    Some(s)
}

/// "posts/hello.md" -> "<site>/content/posts/hello.md", refusing anything outside content/.
fn content_file(site: &str, rel: &str) -> Option<String> {
    let ok = rel.ends_with(".md")
        && rel.len() < 300
        && !rel.contains('\\')
        && !rel.contains('\0')
        && rel.split('/').all(|s| !s.is_empty() && !s.starts_with('.'));
    if ok {
        Some(format!("{}/content/{}", site, rel))
    } else {
        None
    }
}

fn exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}

// ---------------------------------------------------------------- admin

fn handle_admin(stream: &mut TcpStream, cfg: &ServeConfig, state: &Arc<Mutex<State>>, method: &str, target: &str, head: &str, rest: Vec<u8>) {
    let raw_path = target.split('?').next().unwrap_or("/");
    let sub = &raw_path["/admin".len()..];
    if sub.is_empty() {
        send_admin(stream, "301 Moved Permanently", "text/plain; charset=utf-8", "Location: admin/\r\n", b"moved\n");
        return;
    }

    // Who is asking, and over what. Proxy headers count only from this machine.
    let peer_local = stream.peer_addr().map(|a| a.ip().is_loopback()).unwrap_or(false);
    let proto = if peer_local { header(head, "x-forwarded-proto") } else { None };
    let client = if peer_local {
        header(head, "x-real-ip").unwrap_or_else(|| String::from("local"))
    } else {
        stream.peer_addr().map(|a| a.ip().to_string()).unwrap_or_default()
    };
    let https = proto.as_deref() == Some("https");
    if !peer_local || !(https || proto.is_none()) {
        send_admin(
            stream,
            "403 Forbidden",
            "text/plain; charset=utf-8",
            "",
            b"The rablog admin works only on localhost or behind an HTTPS reverse proxy.\n",
        );
        return;
    }

    let (root, zh, title) = match state.lock() {
        Ok(s) => (s.root.clone(), s.zh, s.title.clone()),
        Err(_) => return,
    };

    match sub {
        "/" => {
            let html = admin_page::HTML
                .replace("__LANG__", if zh { "zh-CN" } else { "en" })
                .replace("__TITLE__", &escape_html(&title))
                .replace("__ROOT__", &escape_html(&format!("{}/", root)));
            send_admin(stream, "200 OK", "text/html; charset=utf-8", "", html.as_bytes());
            return;
        }
        "/admin.js" => {
            send_admin(stream, "200 OK", "text/javascript; charset=utf-8", "", admin_page::JS.as_bytes());
            return;
        }
        "/admin.css" => {
            send_admin(stream, "200 OK", "text/css; charset=utf-8", "", admin_page::CSS.as_bytes());
            return;
        }
        _ => {}
    }
    if !sub.starts_with("/api/") {
        send_admin(stream, "404 Not Found", "text/plain; charset=utf-8", "", b"not found\n");
        return;
    }
    // A custom header: other sites cannot send it without a CORS preflight we never answer.
    if header(head, "x-rablog").as_deref() != Some("1") {
        fail(stream, "403 Forbidden", "missing X-Rablog header");
        return;
    }
    let api = &sub["/api/".len()..];
    let now = util::now_secs();

    if api == "login" {
        if method != "POST" {
            fail(stream, "405 Method Not Allowed", "POST only");
            return;
        }
        let body = match read_body(stream, rest, head, 4096) {
            Ok(b) => b,
            Err(e) => return fail(stream, "400 Bad Request", e),
        };
        let password = String::from_utf8_lossy(&body).to_string();
        let mut token = None;
        {
            let mut s = match state.lock() {
                Ok(s) => s,
                Err(_) => return,
            };
            let a = match s.admin.as_mut() {
                Some(a) => a,
                None => return,
            };
            a.fails.retain(|f| f.1 + 900 > now);
            if a.fails.iter().filter(|f| f.0 == client).count() >= 5 {
                drop(s);
                return fail(stream, "429 Too Many Requests", "too many attempts; try again in 15 minutes");
            }
            if same(&password, &a.password) {
                if let Some(t) = random_token() {
                    a.sessions.retain(|x| x.1 > now);
                    if a.sessions.len() >= 20 {
                        a.sessions.remove(0);
                    }
                    a.sessions.push((t.clone(), now + SESSION_SECS));
                    token = Some(t);
                }
            } else {
                a.fails.push((client.clone(), now));
            }
        }
        match token {
            Some(t) => {
                let c = format!(
                    // No Path: the browser scopes it to this admin's api/ folder, which
                    // stays right behind a proxy that adds a prefix such as /zh.
                    "Set-Cookie: rablog_admin={}; Max-Age={}; HttpOnly; SameSite=Strict{}\r\n",
                    t,
                    SESSION_SECS,
                    if https { "; Secure" } else { "" }
                );
                println!("rablog: admin sign-in from {}", client);
                json(stream, "200 OK", &c, "{\"ok\":true}");
            }
            None => {
                eprintln!("rablog: failed admin sign-in from {}", client);
                thread::sleep(Duration::from_millis(800));
                fail(stream, "401 Unauthorized", "wrong password");
            }
        }
        return;
    }

    // Everything else needs a session.
    let token = cookie(head, "rablog_admin");
    let signed_in = {
        let mut s = match state.lock() {
            Ok(s) => s,
            Err(_) => return,
        };
        match s.admin.as_mut() {
            Some(a) => {
                a.sessions.retain(|x| x.1 > now);
                !token.is_empty() && a.sessions.iter().any(|x| same(&x.0, &token))
            }
            None => false,
        }
    };
    if !signed_in {
        return fail(stream, "401 Unauthorized", "not signed in");
    }
    if api != "session" && api != "list" && api != "get" && method != "POST" {
        return fail(stream, "405 Method Not Allowed", "POST only");
    }

    match api {
        "session" => json(stream, "200 OK", "", "{\"ok\":true}"),
        "logout" => {
            if let Ok(mut s) = state.lock() {
                if let Some(a) = s.admin.as_mut() {
                    a.sessions.retain(|x| !same(&x.0, &token));
                }
            }
            json(stream, "200 OK", "Set-Cookie: rablog_admin=; Max-Age=0; HttpOnly; SameSite=Strict\r\n", "{\"ok\":true}");
        }
        "list" => match site::list_content(&cfg.site) {
            Ok(entries) => {
                let mut out = String::from("{\"ok\":true,\"entries\":[");
                for (i, e) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let tags: Vec<String> = e.tags.iter().map(|t| format!("\"{}\"", escape_json(t))).collect();
                    out.push_str(&format!(
                        "{{\"file\":\"{}\",\"title\":\"{}\",\"date\":\"{}\",\"draft\":{},\"post\":{},\"url\":\"{}\",\"tags\":[{}]}}",
                        escape_json(&e.file),
                        escape_json(&e.title),
                        escape_json(&e.date),
                        e.draft,
                        e.post,
                        escape_json(&e.url),
                        tags.join(",")
                    ));
                }
                out.push_str("]}");
                json(stream, "200 OK", "", &out);
            }
            Err(e) => fail(stream, "500 Internal Server Error", &e),
        },
        "get" => {
            let path = match content_file(&cfg.site, &query(target, "file")) {
                Some(p) => p,
                None => return fail(stream, "400 Bad Request", "bad file name"),
            };
            match fs::read(&path) {
                Ok(b) => send_admin(stream, "200 OK", "text/plain; charset=utf-8", "", &b),
                Err(_) => fail(stream, "404 Not Found", "no such file"),
            }
        }
        "preview" => {
            let body = match read_body(stream, rest, head, MAX_TEXT) {
                Ok(b) => b,
                Err(e) => return fail(stream, "400 Bad Request", e),
            };
            let text = String::from_utf8_lossy(&body).replace("\r\n", "\n");
            let (fm, md) = config::front_matter(&text);
            let mut html = String::new();
            if let Some(t) = fm.get("title") {
                html.push_str(&format!("<h1 class=\"title\">{}</h1>\n", escape_html(t)));
            }
            html.push_str(&markdown::to_html(&md));
            send_admin(stream, "200 OK", "text/html; charset=utf-8", "", html.as_bytes());
        }
        "save" => {
            let body = match read_body(stream, rest, head, MAX_TEXT) {
                Ok(b) => b,
                Err(e) => return fail(stream, "400 Bad Request", e),
            };
            let text = String::from_utf8_lossy(&body).replace("\r\n", "\n");
            let (fm, _) = config::front_matter(&text);
            let mut rel = query(target, "file");
            if rel.is_empty() {
                // A new post: name the file after its title.
                let title = fm.get("title").cloned().unwrap_or_default();
                if title.trim().is_empty() {
                    return fail(stream, "400 Bad Request", "a new post needs a title");
                }
                let mut slug = util::slugify(&title);
                if slug.is_empty() {
                    slug = format!("post-{}", now);
                }
                let mut n = 1;
                loop {
                    rel = if n == 1 { format!("posts/{}.md", slug) } else { format!("posts/{}-{}.md", slug, n) };
                    if !exists(&format!("{}/content/{}", cfg.site, rel)) {
                        break;
                    }
                    n += 1;
                }
            }
            let path = match content_file(&cfg.site, &rel) {
                Some(p) => p,
                None => return fail(stream, "400 Bad Request", "bad file name"),
            };
            if let Err(e) = util::write_file(&path, text.as_bytes()) {
                return fail(stream, "500 Internal Server Error", &e);
            }
            println!("rablog: admin saved content/{}", rel);
            let built = rebuild_now(cfg, state);
            let url = site::list_content(&cfg.site)
                .ok()
                .and_then(|l| l.into_iter().find(|e| e.file == rel && !e.draft).map(|e| e.url))
                .unwrap_or_default();
            match built {
                Ok(()) => json(
                    stream,
                    "200 OK",
                    "",
                    &format!("{{\"ok\":true,\"file\":\"{}\",\"url\":\"{}\"}}", escape_json(&rel), escape_json(&url)),
                ),
                Err(e) => json(
                    stream,
                    "200 OK",
                    "",
                    &format!("{{\"ok\":true,\"file\":\"{}\",\"url\":\"\",\"warning\":\"{}\"}}", escape_json(&rel), escape_json(&e)),
                ),
            }
        }
        "delete" => {
            let rel = query(target, "file");
            let path = match content_file(&cfg.site, &rel) {
                Some(p) => p,
                None => return fail(stream, "400 Bad Request", "bad file name"),
            };
            if !exists(&path) {
                return fail(stream, "404 Not Found", "no such file");
            }
            // Not gone for good: moved to <site>/.trash/, which the build never reads.
            let trash = format!("{}/.trash", cfg.site);
            let _ = fs::create_dir_all(&trash);
            let dest = format!("{}/{}-{}", trash, now, rel.replace('/', "_"));
            if let Err(e) = fs::rename(&path, &dest) {
                return fail(stream, "500 Internal Server Error", &format!("cannot move to trash: {}", e));
            }
            println!("rablog: admin moved content/{} to .trash/", rel);
            match rebuild_now(cfg, state) {
                Ok(()) => json(stream, "200 OK", "", "{\"ok\":true}"),
                Err(e) => json(stream, "200 OK", "", &format!("{{\"ok\":true,\"warning\":\"{}\"}}", escape_json(&e))),
            }
        }
        "upload" => {
            let name = query(target, "name").to_ascii_lowercase();
            let (stem, ext) = match name.rfind('.') {
                Some(i) => (name[..i].to_string(), name[i + 1..].to_string()),
                None => (name.clone(), String::new()),
            };
            let allowed = ["png", "jpg", "jpeg", "gif", "webp", "avif", "pdf", "mp4"];
            if !allowed.contains(&ext.as_str()) {
                return fail(stream, "400 Bad Request", "only png, jpg, gif, webp, avif, pdf and mp4 files");
            }
            let body = match read_body(stream, rest, head, MAX_UPLOAD) {
                Ok(b) => b,
                Err(e) => return fail(stream, "400 Bad Request", if e == "too large" { "file is larger than 12 MB" } else { e }),
            };
            if body.is_empty() {
                return fail(stream, "400 Bad Request", "empty file");
            }
            let mut clean = String::new();
            for c in stem.chars() {
                if c.is_ascii_alphanumeric() {
                    clean.push(c);
                } else if !clean.is_empty() && !clean.ends_with('-') {
                    clean.push('-');
                }
            }
            let mut clean = clean.trim_end_matches('-').to_string();
            if clean.is_empty() {
                clean = String::from("image");
            }
            clean.truncate(60);
            let d = util::date_from_unix(now);
            let dir = format!("uploads/{}/{:02}", d.year, d.month);
            let mut file = format!("{}.{}", clean, ext);
            let mut n = 2;
            while exists(&format!("{}/static/{}/{}", cfg.site, dir, file)) {
                file = format!("{}-{}.{}", clean, n, ext);
                n += 1;
            }
            if let Err(e) = util::write_file(&format!("{}/static/{}/{}", cfg.site, dir, file), &body) {
                return fail(stream, "500 Internal Server Error", &e);
            }
            println!("rablog: admin uploaded static/{}/{}", dir, file);
            let _ = rebuild_now(cfg, state);
            json(stream, "200 OK", "", &format!("{{\"ok\":true,\"url\":\"{}\"}}", escape_json(&format!("{}/{}/{}", root, dir, file))));
        }
        _ => fail(stream, "404 Not Found", "unknown action"),
    }
}

// ---------------------------------------------------------------- serving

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
    let head_end = match req.windows(4).position(|w| w == b"\r\n\r\n") {
        Some(p) => p + 4,
        None => {
            send(&mut stream, "400 Bad Request", "text/plain; charset=utf-8", "", b"bad request\n", false);
            return;
        }
    };
    let head = String::from_utf8_lossy(&req[..head_end]).to_string();
    let first = head.lines().next().unwrap_or("").to_string();
    let mut parts = first.split(' ');
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let raw_path = target.split('?').next().unwrap_or("/");

    let admin_on = state.lock().map(|s| s.admin.is_some()).unwrap_or(false);
    if admin_on && (raw_path == "/admin" || raw_path.starts_with("/admin/")) {
        let rest = req[head_end..].to_vec();
        handle_admin(&mut stream, cfg, state, method, target, &head, rest);
        return;
    }

    if method != "GET" && method != "HEAD" {
        send(&mut stream, "405 Method Not Allowed", "text/plain; charset=utf-8", "", b"method not allowed\n", false);
        return;
    }
    let head_only = method == "HEAD";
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

    let mut site_cfg = config::load(&cfg.site)?;
    if let Some(b) = cfg.base_url.as_ref() {
        site_cfg.base_url = b.clone();
    }
    let admin = match std::env::var("RABLOG_ADMIN_PASSWORD").map(|p| p.trim().to_string()) {
        Ok(p) if p.chars().count() >= 10 => Some(Admin { password: p, sessions: Vec::new(), fails: Vec::new() }),
        Ok(p) if !p.is_empty() => {
            eprintln!("rablog: admin is off: RABLOG_ADMIN_PASSWORD must be at least 10 characters");
            None
        }
        _ => None,
    };
    let admin_on = admin.is_some();

    let address = format!("{}:{}", cfg.host, cfg.port);
    let listener = TcpListener::bind(address.as_str()).map_err(|e| format!("cannot listen on {}: {}", address, e))?;
    let shown = if cfg.host == "0.0.0.0" { format!("localhost:{}", cfg.port) } else { address.clone() };
    if cfg.watch {
        println!("rablog: serving http://{}  (watching for changes, Ctrl+C to stop)", shown);
    } else {
        println!("rablog: serving http://{}", shown);
    }
    if admin_on {
        println!("rablog: admin at http://{}/admin/  (localhost, or behind an HTTPS proxy)", shown);
    }
    let state = Arc::new(Mutex::new(State {
        version: 1,
        fingerprint: site::fingerprint(&cfg.site),
        checked: util::now_millis(),
        root: site_cfg.base_path(),
        zh: site_cfg.zh(),
        title: site_cfg.title.clone(),
        admin,
    }));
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
