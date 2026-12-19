// rablog.toml: a small subset of TOML (key = "string" | number | bool | ["a", "b"]),
// and the front matter at the top of each Markdown file.

use std::collections::HashMap;
use std::fs;

pub struct Config {
    pub title: String,
    pub description: String,
    pub base_url: String,
    pub author: String,
    pub language: String,
    pub menu: Vec<(String, String)>,
    pub per_page: usize,
    pub footer: String,
    /// "classic" (one column, the default) or "columns" (three-column, Q&A-site style).
    pub theme: String,
    /// Default share image (og:image), a site path such as "/og.png" or a full URL.
    pub image: String,
    /// The same site in other languages: (language, path to that site's folder).
    pub translations: Vec<(String, String)>,
}

impl Config {
    /// "https://example.com/blog" -> "/blog"; "" or "https://example.com" -> "".
    pub fn base_path(&self) -> String {
        let rest = match self.base_url.find("://") {
            Some(p) => &self.base_url[p + 3..],
            None => return String::new(),
        };
        match rest.find('/') {
            Some(p) => rest[p..].trim_end_matches('/').to_string(),
            None => String::new(),
        }
    }

    /// Absolute URL for a site path such as "/posts/hello/", or the path itself without base_url.
    pub fn absolute(&self, path: &str) -> String {
        if self.base_url.is_empty() {
            return path.to_string();
        }
        format!("{}{}", self.base_url.trim_end_matches('/'), path.strip_prefix(&self.base_path()).unwrap_or(path))
    }

    pub fn zh(&self) -> bool {
        self.language.to_ascii_lowercase().starts_with("zh")
    }
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    if v.len() >= 2 && ((v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\''))) {
        v[1..v.len() - 1].replace("\\\"", "\"").replace("\\n", "\n")
    } else {
        v.to_string()
    }
}

/// `["a", "b"]` or `a, b` -> ["a", "b"].
pub fn parse_list(v: &str) -> Vec<String> {
    let v = v.trim();
    let inner = if v.starts_with('[') && v.ends_with(']') { &v[1..v.len() - 1] } else { v };
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in inner.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => cur.push(c),
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == ',' => {
                let t = cur.trim().to_string();
                if !t.is_empty() {
                    out.push(t);
                }
                cur = String::new();
            }
            None => cur.push(c),
        }
    }
    let t = cur.trim().to_string();
    if !t.is_empty() {
        out.push(t);
    }
    out
}

fn strip_comment(line: &str) -> &str {
    let mut quote: Option<char> = None;
    for (i, c) in line.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '#' => return &line[..i],
            None => {}
        }
    }
    line
}

pub fn load(site: &str) -> Result<Config, String> {
    let path = format!("{}/rablog.toml", site);
    let text = fs::read_to_string(&path).map_err(|_| format!("{} not found; run `rablog new <dir>` to create a site", path))?;
    let mut map: HashMap<String, String> = HashMap::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        if let Some(eq) = line.find('=') {
            map.insert(line[..eq].trim().to_string(), line[eq + 1..].trim().to_string());
        }
    }
    let get = |k: &str, d: &str| map.get(k).map(|v| unquote(v)).unwrap_or_else(|| d.to_string());
    let mut menu = Vec::new();
    for item in parse_list(&map.get("menu").cloned().unwrap_or_default()) {
        // "Label=/path/"
        if let Some(eq) = item.find('=') {
            menu.push((item[..eq].trim().to_string(), item[eq + 1..].trim().to_string()));
        }
    }
    let per_page = get("posts_per_page", "10").parse::<usize>().unwrap_or(10).max(1);
    Ok(Config {
        title: get("title", "My rablog site"),
        description: get("description", ""),
        base_url: get("base_url", "").trim_end_matches('/').to_string(),
        author: get("author", ""),
        language: get("language", "en"),
        menu,
        per_page,
        footer: get("footer", ""),
        theme: get("theme", "classic").to_ascii_lowercase(),
        image: get("image", ""),
        translations: parse_list(&map.get("translations").cloned().unwrap_or_default())
            .iter()
            .filter_map(|t| t.find('=').map(|eq| (t[..eq].trim().to_string(), t[eq + 1..].trim().to_string())))
            .collect(),
    })
}

/// Splits `---\nkey: value\n---\nbody` into (fields, body).
pub fn front_matter(text: &str) -> (HashMap<String, String>, String) {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut fields = HashMap::new();
    if !text.starts_with("---\n") {
        return (fields, text);
    }
    let rest = &text[4..];
    let end = match rest.find("\n---\n") {
        Some(e) => e,
        None => {
            if rest.ends_with("\n---") {
                rest.len() - 4
            } else {
                return (fields, text.clone());
            }
        }
    };
    for line in rest[..end].lines() {
        if let Some(colon) = line.find(':') {
            let key = line[..colon].trim().to_ascii_lowercase();
            if !key.is_empty() && !key.starts_with('#') {
                fields.insert(key, unquote(line[colon + 1..].trim()));
            }
        }
    }
    let body = rest.get(end + 5..).unwrap_or("").to_string();
    (fields, body)
}
