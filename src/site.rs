// Loads a site (rablog.toml, content/, static/, layouts/) and writes the HTML.

use crate::config::{self, Config};
use crate::markdown;
use crate::theme::{self, Labels};
use crate::util::{self, escape_html, escape_json, Date};
use std::collections::{BTreeMap, HashSet};
use std::fs;

pub struct Options {
    pub drafts: bool,
    pub live_reload: bool,
    pub base_url: Option<String>,
}

pub struct Stats {
    pub pages: usize,
    pub posts: usize,
    pub files: usize,
}

struct Page {
    post: bool,
    title: String,
    date: Option<Date>,
    tags: Vec<String>,
    description: String,
    url: String,
    html: String,
    markdown: String,
    words: usize,
    image: Option<String>,
    /// True when `image` came from front matter (a chosen cover, not just the first picture).
    cover: bool,
    updated: Option<Date>,
}

const OUTPUT_MARK: &str = ".rablog-output";

fn read_page(site: &str, file: &str, cfg: &Config, drafts: bool) -> Result<Option<Page>, String> {
    let text = fs::read_to_string(file).map_err(|e| format!("cannot read {}: {}", file, e))?;
    let (fm, body) = config::front_matter(&text);
    if !drafts && fm.get("draft").map(|v| v == "true").unwrap_or(false) {
        return Ok(None);
    }
    let rel = &file[site.len() + "/content/".len()..];
    let rel_noext = rel.trim_end_matches(".md");
    let post = rel.starts_with("posts/");
    let stem = rel_noext.rsplit('/').next().unwrap_or(rel_noext);

    // A "2026-12-19-hello.md" name gives the date and the slug "hello".
    let mut date = fm.get("date").and_then(|d| util::parse_date(d));
    let mut slug_from_name = stem.to_string();
    if stem.len() > 11 && stem.as_bytes()[10] == b'-' {
        if let Some(d) = util::parse_date(&stem[..10]) {
            if date.is_none() {
                date = Some(d);
            }
            slug_from_name = stem[11..].to_string();
        }
    }
    if post && date.is_none() {
        date = Some(util::date_from_unix(util::mtime(file) / 1000));
    }
    let slug = match fm.get("slug") {
        Some(s) if !util::slugify(s).is_empty() => util::slugify(s),
        _ => {
            let s = util::slugify(&slug_from_name);
            if s.is_empty() { String::from("untitled") } else { s }
        }
    };
    let root = cfg.base_path();
    let url = if post {
        format!("{}/posts/{}/", root, slug)
    } else {
        let dir = match rel_noext.rfind('/') {
            Some(p) => format!("{}/", &rel_noext[..p]),
            None => String::new(),
        };
        format!("{}/{}{}/", root, dir, slug)
    };

    let html = markdown::to_html(&body);
    let title = match fm.get("title") {
        Some(t) if !t.is_empty() => t.clone(),
        _ => {
            // First heading, else the file name.
            match body.lines().find(|l| l.starts_with("# ")) {
                Some(h) => h[2..].trim().to_string(),
                None => slug_from_name.replace('-', " "),
            }
        }
    };
    let text = util::strip_tags(&html);
    let description = match fm.get("description").or_else(|| fm.get("summary")) {
        Some(d) if !d.is_empty() => d.clone(),
        _ => {
            let before_more = match html.find("<!--more-->") {
                Some(p) => util::strip_tags(&html[..p]),
                None => {
                    // The first paragraph.
                    match (html.find("<p>"), html.find("</p>")) {
                        (Some(a), Some(b)) if b > a => util::strip_tags(&html[a..b]),
                        _ => text.clone(),
                    }
                }
            };
            util::truncate_chars(&before_more, 160)
        }
    };
    let tags = fm.get("tags").map(|t| config::parse_list(t)).unwrap_or_default();
    // A share and cover image: front matter `image` (a site path such as
    // "/covers/a.png", or a full URL), else the first image in the post (used as
    // written). Kept as a path from the host, the site's prefix included.
    let image = match fm.get("image") {
        Some(i) if i.starts_with('/') => Some(format!("{}{}", cfg.base_path(), i)),
        Some(i) if !i.is_empty() => Some(i.clone()),
        _ => html.find("<img src=\"").and_then(|i| {
            let rest = &html[i + 10..];
            rest.find('"').map(|e| rest[..e].to_string())
        }),
    }
    .filter(|i| i.starts_with('/') || i.starts_with("http://") || i.starts_with("https://"));
    let cover = image.is_some() && fm.get("image").map(|i| !i.is_empty()).unwrap_or(false);
    let updated = fm.get("updated").or_else(|| fm.get("lastmod")).and_then(|d| util::parse_date(d));
    Ok(Some(Page { post, title, date, tags, description, url, html, markdown: body, words: util::count_words(&text), image, cover, updated }))
}

struct Ctx<'a> {
    cfg: &'a Config,
    layout: String,
    labels: Labels,
    root: String,
    live: bool,
    /// The three-column theme.
    cols: bool,
    left: String,
    right: String,
    /// A hash of the stylesheet, so caches fetch it again when it changes.
    asset_version: String,
    /// Other-language versions: (language, base URL, paths relative to that site's root).
    alternates: Vec<(String, String, HashSet<String>)>,
}

/// Every page path (relative to the site root) that `build` would write for a site.
fn site_paths(site: &str) -> Result<(Config, HashSet<String>), String> {
    let cfg = config::load(site)?;
    let root = cfg.base_path();
    let mut files = Vec::new();
    util::walk(&format!("{}/content", site), &mut files);
    let mut paths: HashSet<String> = HashSet::new();
    let mut posts = 0;
    for f in files.iter().filter(|f| f.ends_with(".md") && !f.ends_with("/content/_index.md")) {
        if let Some(p) = read_page(site, f, &cfg, false)? {
            if p.post {
                posts += 1;
                for t in p.tags.iter() {
                    paths.insert(format!("/tags/{}/", util::slugify(t)));
                }
            }
            paths.insert(p.url.strip_prefix(&root).unwrap_or(&p.url).to_string());
        }
    }
    for p in ["/", "/archive/", "/tags/"] {
        paths.insert(p.to_string());
    }
    for n in 2..=((posts + cfg.per_page - 1) / cfg.per_page) {
        paths.insert(format!("/page/{}/", n));
    }
    Ok((cfg, paths))
}

/// JSON-LD breadcrumbs from (name, absolute URL) pairs.
fn breadcrumbs(items: &[(String, String)]) -> String {
    let list: Vec<String> = items
        .iter()
        .enumerate()
        .map(|(i, (name, url))| {
            format!("{{\"@type\":\"ListItem\",\"position\":{},\"name\":\"{}\",\"item\":\"{}\"}}", i + 1, escape_json(name), escape_json(url))
        })
        .collect();
    format!("<script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@type\":\"BreadcrumbList\",\"itemListElement\":[{}]}}</script>\n", list.join(","))
}

fn short_hash(data: &[u8]) -> String {
    let mut h: u64 = 1469598103934665603;
    for b in data {
        h = (h ^ *b as u64).wrapping_mul(1099511628211);
    }
    format!("{:016x}", h)[..10].to_string()
}

/// A table of contents from the h2/h3 headings of rendered HTML.
fn toc(html: &str, title: &str) -> String {
    let mut items = String::new();
    let mut count = 0;
    let mut rest = html;
    while let Some(i) = rest.find("<h") {
        let tail = &rest[i..];
        let level = match tail.as_bytes().get(2) {
            Some(b'2') => 2,
            Some(b'3') => 3,
            _ => 0,
        };
        if level > 0 && tail[3..].starts_with(" id=\"") {
            if let Some(q) = tail[8..].find('"') {
                let id = &tail[8..8 + q];
                let close = format!("</h{}>", level);
                if let (Some(gt), Some(end)) = (tail.find('>'), tail.find(&close)) {
                    if gt < end {
                        let text = util::strip_tags(&tail[gt + 1..end]);
                        items.push_str(&format!("<li class=\"h{}\"><a href=\"#{}\">{}</a></li>", level, id, text.trim()));
                        count += 1;
                        rest = &tail[end..];
                        continue;
                    }
                }
            }
        }
        rest = &tail[2..];
    }
    if count < 2 {
        return String::new();
    }
    format!("<div class=\"card toc\"><h3>{}</h3><ul>{}</ul></div>\n", title, items)
}

impl<'a> Ctx<'a> {
    fn page(&self, title: &str, description: &str, path: &str, head_extra: &str, content: &str) -> String {
        self.page_side(title, description, path, head_extra, content, "")
    }

    fn page_side(&self, title: &str, description: &str, path: &str, head_extra: &str, content: &str, side: &str) -> String {
        self.page_full(title, description, path, head_extra, content, side, None)
    }

    /// An absolute URL for a path from the host ("/blog/og.png") or a full URL.
    fn abs_url(&self, u: &str) -> String {
        if u.starts_with("http://") || u.starts_with("https://") {
            u.to_string()
        } else {
            util::encode_path(&self.cfg.absolute(u))
        }
    }

    /// The site's default share image (`image` in rablog.toml) as a path from the host.
    fn default_image(&self) -> Option<String> {
        let i = &self.cfg.image;
        if i.is_empty() {
            None
        } else if i.starts_with("http://") || i.starts_with("https://") {
            Some(i.clone())
        } else {
            Some(format!("{}{}", self.root, i))
        }
    }

    fn page_full(&self, title: &str, description: &str, path: &str, head_extra: &str, content: &str, side: &str, image: Option<&str>) -> String {
        let full_title = if title.is_empty() || title == self.cfg.title {
            self.cfg.title.clone()
        } else {
            format!("{} | {}", title, self.cfg.title)
        };
        let desc = if description.is_empty() { self.cfg.description.clone() } else { description.to_string() };
        let mut head = String::new();
        if !self.cfg.base_url.is_empty() {
            let abs = escape_html(&util::encode_path(&self.cfg.absolute(path)));
            head.push_str(&format!("<link rel=\"canonical\" href=\"{}\">\n<meta property=\"og:url\" content=\"{}\">\n", abs, abs));
        }
        let image = image.map(|s| s.to_string()).or_else(|| self.default_image());
        head.push_str(&format!(
            "<meta property=\"og:title\" content=\"{}\">\n<meta property=\"og:description\" content=\"{}\">\n<meta property=\"og:site_name\" content=\"{}\">\n<meta property=\"og:locale\" content=\"{}\">\n<meta name=\"twitter:card\" content=\"{}\">\n",
            escape_html(if title.is_empty() { &self.cfg.title } else { title }),
            escape_html(&desc),
            escape_html(&self.cfg.title),
            escape_html(&self.cfg.language.replace('-', "_")),
            if image.is_some() { "summary_large_image" } else { "summary" }
        ));
        if let Some(img) = image.as_ref() {
            let u = escape_html(&self.abs_url(img));
            head.push_str(&format!(
                "<meta property=\"og:image\" content=\"{}\">\n<meta property=\"og:image:alt\" content=\"{}\">\n<meta name=\"twitter:image\" content=\"{}\">\n",
                u,
                escape_html(if title.is_empty() { &self.cfg.title } else { title }),
                u
            ));
        }
        // hreflang: link the same path in the other-language sites.
        let rel = path.strip_prefix(&self.root).unwrap_or(path);
        let matches: Vec<&(String, String, HashSet<String>)> = self.alternates.iter().filter(|a| a.2.contains(rel)).collect();
        if !matches.is_empty() && !self.cfg.base_url.is_empty() {
            let mut links: Vec<(String, String)> = vec![(self.cfg.language.clone(), util::encode_path(&self.cfg.absolute(path)))];
            for a in matches.iter() {
                links.push((a.0.clone(), util::encode_path(&format!("{}{}", a.1.trim_end_matches('/'), rel))));
            }
            let x_default = links.iter().find(|l| l.0.to_ascii_lowercase().starts_with("en")).map(|l| l.1.clone());
            for (lang, href) in links.iter() {
                head.push_str(&format!("<link rel=\"alternate\" hreflang=\"{}\" href=\"{}\">\n", escape_html(lang), escape_html(href)));
                if lang != &self.cfg.language {
                    head.push_str(&format!("<meta property=\"og:locale:alternate\" content=\"{}\">\n", escape_html(&lang.replace('-', "_"))));
                }
            }
            if let Some(x) = x_default {
                head.push_str(&format!("<link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\">\n", escape_html(&x)));
            }
        }
        // Breadcrumbs for everything below the home page (not search or 404).
        let home = format!("{}/", self.root);
        if !self.cfg.base_url.is_empty() && path != home && !path.starts_with(&format!("{}/page/", self.root)) && !path.ends_with("/search/") && !path.ends_with("404.html") {
            let mut items = vec![(self.cfg.title.clone(), util::encode_path(&self.cfg.absolute(&home)))];
            let tags_url = format!("{}/tags/", self.root);
            if path.starts_with(&tags_url) && path != tags_url {
                items.push((self.labels.tags.to_string(), util::encode_path(&self.cfg.absolute(&tags_url))));
            }
            items.push((if title.is_empty() { self.cfg.title.clone() } else { title.to_string() }, util::encode_path(&self.cfg.absolute(path))));
            head.push_str(&breadcrumbs(&items));
        }
        head.push_str(head_extra);
        let mut menu = String::new();
        for (label, href) in self.cfg.menu.iter() {
            let internal = href.starts_with('/');
            let href = if internal { format!("{}{}", self.root, href) } else { href.clone() };
            let home = format!("{}/", self.root);
            let active = internal
                && if href == home { path == home || path.starts_with(&format!("{}/page/", self.root)) } else { path.starts_with(&href) };
            menu.push_str(&format!(
                "<a{} href=\"{}\">{}</a>",
                if active { " class=\"active\"" } else { "" },
                escape_html(&href),
                escape_html(label)
            ));
        }
        let footer = if self.cfg.footer.is_empty() {
            format!("© {} · {}", escape_html(if self.cfg.author.is_empty() { &self.cfg.title } else { &self.cfg.author }), self.labels.powered)
        } else {
            format!("{} · {}", markdown::inline(&self.cfg.footer), self.labels.powered)
        };
        let content_owned;
        let content = if self.cols && !content.starts_with("<div class=\"card") && !content.starts_with("<article class=\"card") {
            content_owned = format!("<div class=\"card pad\">\n{}</div>\n", content);
            &content_owned
        } else {
            content
        };
        let mark = format!("href=\"{}\"", escape_html(path));
        let left = self.left.replacen(&mark, &format!("class=\"active\" {}", mark), 1);
        let initial: String = self.cfg.title.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        let mut html = theme::fill(
            &self.layout,
            &[
                ("lang", &escape_html(&self.cfg.language)),
                ("title", &escape_html(&full_title)),
                ("description", &escape_html(&desc)),
                ("site_title", &escape_html(&self.cfg.title)),
                ("root", &self.root),
                ("head", &head),
                ("menu", &menu),
                ("content", content),
                ("footer", &footer),
                ("left", &left),
                ("right", &self.right),
                ("side", side),
                ("initial", &escape_html(&initial)),
                ("search_placeholder", self.labels.search_placeholder),
                ("subscribe", self.labels.subscribe),
                ("asset_version", &self.asset_version),
            ],
        );
        if self.live {
            if let Some(p) = html.rfind("</body>") {
                html.insert_str(p, theme::LIVE_RELOAD);
            }
        }
        html
    }

    fn tag_url(&self, tag: &str) -> String {
        format!("{}/tags/{}/", self.root, util::slugify(tag))
    }

    fn meta_line(&self, p: &Page) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(d) = p.date {
            parts.push(format!("<time datetime=\"{}\">{}</time>", d.iso(), d.ymd()));
        }
        if p.post {
            let minutes = (p.words / if self.cfg.zh() { 400 } else { 220 }).max(1);
            parts.push(format!("{}{} {}", self.labels.read, minutes, self.labels.min_read).trim().to_string());
        }
        let mut line = parts.join(" · ");
        if !p.tags.is_empty() {
            line.push_str(" · ");
            for t in p.tags.iter() {
                line.push_str(&format!("<a class=\"tag\" href=\"{}\">{}</a>", escape_html(&self.tag_url(t)), escape_html(t)));
            }
        }
        line
    }

    fn reading(&self, p: &Page) -> String {
        let minutes = (p.words / if self.cfg.zh() { 400 } else { 220 }).max(1);
        format!("{}{} {}", self.labels.read, minutes, self.labels.min_read).trim().to_string()
    }

    fn tag_links(&self, p: &Page) -> String {
        let mut out = String::new();
        for t in p.tags.iter() {
            out.push_str(&format!("<a class=\"tag\" href=\"{}\">{}</a>", escape_html(&self.tag_url(t)), escape_html(t)));
        }
        out
    }

    fn list_item(&self, p: &Page) -> String {
        if self.cols {
            let url = escape_html(&p.url);
            let date = p.date.map(|d| format!("<time datetime=\"{}\">{}</time>", d.iso(), d.ymd())).unwrap_or_default();
            // A card with the post's own image gets a thumbnail beside the summary.
            let thumb = match p.image.as_ref() {
                Some(i) => format!(
                    "<a class=\"thumb\" href=\"{}\" tabindex=\"-1\" aria-hidden=\"true\"><img src=\"{}\" alt=\"\" loading=\"lazy\" decoding=\"async\"></a>",
                    url,
                    escape_html(i)
                ),
                None => String::new(),
            };
            return format!(
                "<li{}><h2><a href=\"{}\">{}</a></h2><div class=\"excerpt\">{}<p class=\"summary\">{}<a class=\"more\" href=\"{}\">{} ›</a></p></div><div class=\"actions\">{}<span>{}</span>{}</div></li>\n",
                if thumb.is_empty() { "" } else { " class=\"has-thumb\"" },
                url,
                escape_html(&p.title),
                thumb,
                escape_html(&p.description),
                url,
                self.labels.read_more,
                date,
                self.reading(p),
                self.tag_links(p)
            );
        }
        format!(
            "<li><h2><a href=\"{}\">{}</a></h2><p class=\"meta\">{}</p><p class=\"summary\">{}</p></li>\n",
            escape_html(&p.url),
            escape_html(&p.title),
            self.meta_line(p),
            escape_html(&p.description)
        )
    }
}

fn out_path(out: &str, root: &str, url: &str) -> String {
    let path = url.strip_prefix(root).unwrap_or(url);
    format!("{}{}index.html", out, path)
}

/// Empties the output folder, but only one rablog made (or an empty one).
fn prepare_output(out: &str) -> Result<(), String> {
    match fs::read_dir(out) {
        Ok(entries) => {
            let names: Vec<String> = entries.filter_map(|e| e.ok()).filter_map(|e| e.file_name().into_string().ok()).collect();
            if !names.is_empty() && !names.iter().any(|n| n == OUTPUT_MARK) {
                return Err(format!("{} is not empty and was not made by rablog; refusing to overwrite it", out));
            }
            for name in names {
                let p = format!("{}/{}", out, name);
                let is_dir = fs::metadata(&p).map(|m| m.is_dir()).unwrap_or(false);
                let r = if is_dir { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
                r.map_err(|e| format!("cannot clean {}: {}", p, e))?;
            }
        }
        Err(_) => fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {}", out, e))?,
    }
    util::write_file(&format!("{}/{}", out, OUTPUT_MARK), b"This folder is generated by rablog and is emptied on every build.\n")
}

pub fn build(site: &str, out: &str, opts: &Options) -> Result<Stats, String> {
    let mut cfg = config::load(site)?;
    if let Some(b) = opts.base_url.as_ref() {
        cfg.base_url = b.trim_end_matches('/').to_string();
    }
    // A theme folder (themes/<name>/ or a path) with base.html, style.css and theme.toml.
    let tdir = theme_dir(site, &cfg.theme);
    let cols = tdir
        .as_ref()
        .and_then(|d| fs::read_to_string(format!("{}/theme.toml", d)).ok())
        .map(|t| t.lines().any(|l| l.trim_start().starts_with("layout") && l.contains("columns")))
        .unwrap_or(false);
    let from_theme = |file: &str| tdir.as_ref().and_then(|d| fs::read(format!("{}/{}", d, file)).ok());
    let layout = match fs::read_to_string(format!("{}/layouts/base.html", site)) {
        Ok(l) => l,
        Err(_) => from_theme("base.html").map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_else(|| theme::BASE.to_string()),
    };
    let mut ctx = Ctx {
        cfg: &cfg,
        layout,
        labels: theme::labels(cfg.zh()),
        root: cfg.base_path(),
        live: opts.live_reload,
        cols,
        left: String::new(),
        right: String::new(),
        asset_version: String::new(),
        alternates: Vec::new(),
    };
    for (lang, dir) in cfg.translations.iter() {
        let other = if dir.starts_with('/') { dir.clone() } else { format!("{}/{}", site, dir.trim_end_matches('/')) };
        match site_paths(&other) {
            Ok((ocfg, paths)) if !ocfg.base_url.is_empty() => ctx.alternates.push((lang.clone(), ocfg.base_url.clone(), paths)),
            Ok(_) => eprintln!("rablog: translation {} ({}) has no base_url; skipping hreflang", lang, other),
            Err(e) => eprintln!("rablog: translation {} ({}): {}; skipping hreflang", lang, other, e),
        }
    }
    // The stylesheet: static/style.css if the site has one, else the theme's.
    let style = fs::read(format!("{}/static/style.css", site))
        .ok()
        .or_else(|| from_theme("style.css"))
        .unwrap_or_else(|| theme::STYLE.as_bytes().to_vec());
    // The version in "?v=" changes with the stylesheet and with any script or file in the
    // theme's static folder, so a cache in front of the site never serves an old copy.
    let mut assets = style.clone();
    if let Some(d) = tdir.as_ref() {
        let mut tfiles = Vec::new();
        util::walk(&format!("{}/static", d), &mut tfiles);
        tfiles.sort();
        for f in tfiles.iter() {
            if f.ends_with(".js") || f.ends_with(".css") {
                if let Ok(b) = fs::read(f) {
                    assets.extend_from_slice(&b);
                }
            }
        }
    }
    ctx.asset_version = short_hash(&assets);
    let root = ctx.root.clone();

    // Content.
    let mut files = Vec::new();
    util::walk(&format!("{}/content", site), &mut files);
    let mut posts: Vec<Page> = Vec::new();
    let mut pages: Vec<Page> = Vec::new();
    let mut intro = String::new();
    for f in files.iter() {
        if !f.ends_with(".md") {
            continue;
        }
        if f.ends_with("/content/_index.md") {
            let text = fs::read_to_string(f).unwrap_or_default();
            intro = markdown::to_html(&config::front_matter(&text).1);
            continue;
        }
        if let Some(p) = read_page(site, f, &cfg, opts.drafts)? {
            if p.post { posts.push(p) } else { pages.push(p) }
        }
    }
    posts.sort_by(|a, b| b.date.cmp(&a.date).then(a.title.cmp(&b.title)));
    let mut tags: BTreeMap<String, (String, Vec<usize>)> = BTreeMap::new();
    for (k, p) in posts.iter().enumerate() {
        for t in p.tags.iter() {
            let slug = util::slugify(t);
            if slug.is_empty() {
                continue;
            }
            tags.entry(slug).or_insert_with(|| (t.clone(), Vec::new())).1.push(k);
        }
    }

    if cols {
        // Left: topics (the most used tags) and years.
        let mut by_count: Vec<(&String, &String, usize)> = tags.iter().map(|(slug, (name, l))| (slug, name, l.len())).collect();
        by_count.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.to_lowercase().cmp(&b.1.to_lowercase())));
        let mut left = format!("<div class=\"card\"><h3>{}</h3><ul class=\"nav-list\">\n", ctx.labels.topics);
        for (slug, name, n) in by_count.iter().take(14) {
            left.push_str(&format!(
                "<li><a href=\"{}/tags/{}/\">{}<span class=\"n\">{}</span></a></li>\n",
                ctx.root,
                escape_html(slug),
                escape_html(name),
                n
            ));
        }
        left.push_str(&format!("</ul><a class=\"all\" href=\"{}/tags/\">{}</a></div>\n", ctx.root, ctx.labels.all_tags));
        let mut years: Vec<(i64, usize)> = Vec::new();
        for p in posts.iter() {
            let y = p.date.map(|d| d.year).unwrap_or(0);
            match years.last_mut() {
                Some(last) if last.0 == y => last.1 += 1,
                _ => years.push((y, 1)),
            }
        }
        if !years.is_empty() {
            left.push_str(&format!("<div class=\"card\"><h3>{}</h3><ul class=\"nav-list years\">\n", ctx.labels.archive));
            for (y, n) in years.iter() {
                left.push_str(&format!("<li><a href=\"{}/archive/#y{}\">{}<span class=\"n\">{}</span></a></li>\n", ctx.root, y, y, n));
            }
            left.push_str("</ul></div>\n");
        }
        ctx.left = left;

        // Right: the site card with counts, then the latest posts.
        let author = if cfg.author.is_empty() { cfg.title.clone() } else { cfg.author.clone() };
        let initial: String = cfg.title.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        let words: usize = posts.iter().map(|p| p.words).sum();
        let words_text = if words >= 10000 { format!("{:.1}{}", words as f64 / if cfg.zh() { 10000.0 } else { 1000.0 }, if cfg.zh() { "万" } else { "k" }) } else if words >= 1000 && !cfg.zh() { format!("{:.1}k", words as f64 / 1000.0) } else { words.to_string() };
        let mut right = format!(
            "<div class=\"card profile\"><div class=\"who\"><span class=\"avatar big\">{}</span><div><b>{}</b><span class=\"by\">{}</span></div></div>\n<p>{}</p>\n<div class=\"stats\"><a href=\"{}/archive/\"><b>{}</b>{}</a><a href=\"{}/tags/\"><b>{}</b>{}</a><a href=\"{}/llms-full.txt\"><b>{}</b>{}</a></div></div>\n",
            escape_html(&initial),
            escape_html(&cfg.title),
            escape_html(&author),
            escape_html(&cfg.description),
            ctx.root,
            posts.len(),
            ctx.labels.stat_posts,
            ctx.root,
            tags.len(),
            ctx.labels.tags,
            ctx.root,
            words_text,
            ctx.labels.stat_words
        );
        if !posts.is_empty() {
            right.push_str(&format!("<div class=\"card\"><h3>{}</h3><ol class=\"hot\">\n", ctx.labels.latest_posts));
            for p in posts.iter().take(6) {
                right.push_str(&format!("<li><a href=\"{}\">{}</a></li>\n", escape_html(&p.url), escape_html(&p.title)));
            }
            right.push_str("</ol></div>\n");
        }
        ctx.right = right;
    }
    let ctx = ctx;
    let publisher = format!(
        "{{\"@type\":\"Organization\",\"name\":\"{}\",\"url\":\"{}\"{}}}",
        escape_json(&cfg.title),
        escape_json(&util::encode_path(&cfg.absolute(&format!("{}/", ctx.root)))),
        if cfg.image.is_empty() { String::new() } else { format!(",\"logo\":{{\"@type\":\"ImageObject\",\"url\":\"{}\"}}", escape_json(&ctx.abs_url(&ctx.default_image().unwrap_or_default()))) }
    );

    prepare_output(out)?;
    let mut written = 0;
    let mut write = |path: String, body: &str| -> Result<(), String> {
        written += 1;
        util::write_file(&path, body.as_bytes())
    };

    // Home, paginated.
    let per = cfg.per_page;
    let total_pages = ((posts.len() + per - 1) / per).max(1);
    for n in 0..total_pages {
        let mut content = String::new();
        if cols {
            content.push_str(&format!(
                "<div class=\"card feed\">\n<nav class=\"feed-tabs\"><a class=\"active\" href=\"{}/\">{}</a><a href=\"{}/archive/\">{}</a><a href=\"{}/tags/\">{}</a></nav>\n",
                root, ctx.labels.latest, root, ctx.labels.archive, root, ctx.labels.tags
            ));
        }
        if n == 0 && !intro.is_empty() {
            content.push_str(&format!("<section class=\"intro content\">\n{}</section>\n", intro));
        }
        content.push_str("<ul class=\"post-list\">\n");
        for p in posts.iter().skip(n * per).take(per) {
            content.push_str(&ctx.list_item(p));
        }
        content.push_str("</ul>\n");
        let page_url = |k: usize| if k == 0 { format!("{}/", root) } else { format!("{}/page/{}/", root, k + 1) };
        if total_pages > 1 {
            content.push_str("<nav class=\"pager\">");
            if n > 0 {
                content.push_str(&format!("<a class=\"prev\" href=\"{}\">{}</a>", page_url(n - 1), ctx.labels.newer));
            }
            if n + 1 < total_pages {
                content.push_str(&format!("<a class=\"next\" href=\"{}\">{}</a>", page_url(n + 1), ctx.labels.older));
            }
            content.push_str("</nav>\n");
        }
        if cols {
            content.push_str("</div>\n");
        }
        let url = page_url(n);
        let mut ld = String::new();
        if n == 0 {
            ld = format!(
                "<script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@type\":\"WebSite\",\"name\":\"{}\",\"description\":\"{}\",\"url\":\"{}\",\"inLanguage\":\"{}\",\"publisher\":{},\"potentialAction\":{{\"@type\":\"SearchAction\",\"target\":{{\"@type\":\"EntryPoint\",\"urlTemplate\":\"{}?q={{search_term_string}}\"}},\"query-input\":\"required name=search_term_string\"}}}}</script>\n",
                escape_json(&cfg.title),
                escape_json(&cfg.description),
                escape_json(&util::encode_path(&cfg.absolute(&url))),
                escape_json(&cfg.language),
                publisher,
                escape_json(&cfg.absolute(&format!("{}/search/", root)))
            );
        }
        let html = ctx.page("", "", &url, &ld, &content);
        write(out_path(out, &root, &url), &html)?;
    }

    // Posts.
    for (k, p) in posts.iter().enumerate() {
        let mut content = if cols {
            let author = if cfg.author.is_empty() { cfg.title.clone() } else { cfg.author.clone() };
            let initial: String = author.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
            let mut date = p
                .date
                .map(|d| format!("<span class=\"pub\">{}<time datetime=\"{}\">{}</time></span> · ", ctx.labels.published, d.iso(), d.ymd()))
                .unwrap_or_default();
            if let Some(u) = p.updated.filter(|u| Some(*u) != p.date && p.date.map(|d| u.ymd() != d.ymd()).unwrap_or(true)) {
                date.push_str(&format!("<span class=\"upd\">{}<time datetime=\"{}\">{}</time></span> · ", ctx.labels.edited, u.iso(), u.ymd()));
            }
            let tags_html = if p.tags.is_empty() { String::new() } else { format!("<div class=\"post-tags\">{}</div>\n", ctx.tag_links(p)) };
            let cover = match (p.cover, p.image.as_ref()) {
                (true, Some(i)) => format!("<figure class=\"cover\"><img src=\"{}\" alt=\"\"></figure>\n", escape_html(i)),
                _ => String::new(),
            };
            format!(
                "<article class=\"card post\">\n<h1>{}</h1>\n<div class=\"byline\"><span class=\"avatar\">{}</span><div><b>{}</b>{}{}</div></div>\n<div class=\"content\">\n{}</div>\n{}",
                escape_html(&p.title),
                escape_html(&initial),
                escape_html(&author),
                date,
                ctx.reading(p),
                p.html,
                tags_html
            )
            .replacen("<article class=\"card post\">\n", &format!("<article class=\"card post{}\">\n{}", if cover.is_empty() { "" } else { " has-cover" }, cover), 1)
        } else {
            format!(
                "<article class=\"post\">\n<h1>{}</h1>\n<p class=\"meta\">{}</p>\n<div class=\"content\">\n{}</div>\n",
                escape_html(&p.title),
                ctx.meta_line(p),
                p.html
            )
        };
        let newer = if k > 0 { posts.get(k - 1) } else { None };
        let older = posts.get(k + 1);
        if newer.is_some() || older.is_some() {
            content.push_str("<nav class=\"pager\">");
            if let Some(o) = older {
                content.push_str(&format!("<a class=\"prev\" href=\"{}\">{}<br>{}</a>", escape_html(&o.url), ctx.labels.prev, escape_html(&o.title)));
            }
            if let Some(nw) = newer {
                content.push_str(&format!("<a class=\"next\" href=\"{}\">{}<br>{}</a>", escape_html(&nw.url), ctx.labels.next, escape_html(&nw.title)));
            }
            content.push_str("</nav>\n");
        }
        content.push_str("</article>\n");
        let d = p.date.map(|d| d.iso()).unwrap_or_default();
        let m = p.updated.or(p.date).map(|d| d.iso()).unwrap_or_default();
        let abs = util::encode_path(&cfg.absolute(&p.url));
        let img = p.image.clone().or_else(|| ctx.default_image());
        let mut ld = format!("<meta property=\"og:type\" content=\"article\">\n<meta property=\"article:published_time\" content=\"{}\">\n<meta property=\"article:modified_time\" content=\"{}\">\n", d, m);
        for t in p.tags.iter() {
            ld.push_str(&format!("<meta property=\"article:tag\" content=\"{}\">\n", escape_html(t)));
        }
        ld.push_str(&format!(
            "<script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@type\":\"BlogPosting\",\"headline\":\"{}\",\"description\":\"{}\",\"datePublished\":\"{}\",\"dateModified\":\"{}\",\"url\":\"{}\",\"mainEntityOfPage\":{{\"@type\":\"WebPage\",\"@id\":\"{}\"}},{}\"keywords\":\"{}\",\"wordCount\":{},\"author\":{{\"@type\":\"Person\",\"name\":\"{}\"}},\"publisher\":{},\"inLanguage\":\"{}\"}}</script>\n",
            escape_json(&p.title),
            escape_json(&p.description),
            d,
            m,
            escape_json(&abs),
            escape_json(&abs),
            img.as_ref().map(|i| format!("\"image\":[\"{}\"],", escape_json(&ctx.abs_url(i)))).unwrap_or_default(),
            escape_json(&p.tags.join(", ")),
            p.words,
            escape_json(if cfg.author.is_empty() { &cfg.title } else { &cfg.author }),
            publisher,
            escape_json(&cfg.language)
        ));
        let side = if cols { toc(&p.html, ctx.labels.contents) } else { String::new() };
        let html = ctx.page_full(&p.title, &p.description, &p.url, &ld, &content, &side, p.image.as_deref());
        write(out_path(out, &root, &p.url), &html)?;
    }

    // Pages.
    for p in pages.iter() {
        let content = format!(
            "<article class=\"{}page\">\n<h1>{}</h1>\n<div class=\"content\">\n{}</div>\n</article>\n",
            if cols { "card pad " } else { "" },
            escape_html(&p.title),
            p.html
        );
        let side = if cols { toc(&p.html, ctx.labels.contents) } else { String::new() };
        let html = ctx.page_full(&p.title, &p.description, &p.url, "", &content, &side, p.image.as_deref());
        write(out_path(out, &root, &p.url), &html)?;
    }

    // Tags.
    let mut cloud = String::from("<div class=\"tags-cloud\">\n");
    for (slug, (name, list)) in tags.iter() {
        cloud.push_str(&format!(
            "<a class=\"tag\" href=\"{}/tags/{}/\">{}<sup>{}</sup></a>\n",
            root,
            escape_html(slug),
            escape_html(name),
            list.len()
        ));
        let mut content = if cols {
            format!(
                "<div class=\"card feed\">\n<div class=\"feed-head\"><h1># {}</h1><span>{} {}</span></div>\n<ul class=\"post-list\">\n",
                escape_html(name),
                list.len(),
                ctx.labels.posts
            )
        } else {
            format!("<h1>{}{}</h1>\n<ul class=\"post-list\">\n", ctx.labels.tagged, escape_html(name))
        };
        for &k in list.iter() {
            content.push_str(&ctx.list_item(&posts[k]));
        }
        content.push_str("</ul>\n");
        if cols {
            content.push_str("</div>\n");
        }
        let url = format!("{}/tags/{}/", root, slug);
        let html = ctx.page(&format!("{}{}", ctx.labels.tagged, name), "", &url, "", &content);
        write(out_path(out, &root, &url), &html)?;
    }
    cloud.push_str("</div>\n");
    let tags_url = format!("{}/tags/", root);
    let html = ctx.page(ctx.labels.tags, "", &tags_url, "", &format!("<h1>{}</h1>\n{}", ctx.labels.tags, cloud));
    write(out_path(out, &root, &tags_url), &html)?;

    // Archive.
    let mut archive = format!("<section class=\"archive\">\n<h1>{}</h1>\n", ctx.labels.archive);
    let mut year: Option<i64> = None;
    for p in posts.iter() {
        let y = p.date.map(|d| d.year).unwrap_or(0);
        if year != Some(y) {
            if year.is_some() {
                archive.push_str("</ul>\n");
            }
            archive.push_str(&format!("<h2 id=\"y{}\">{}</h2>\n<ul>\n", y, y));
            year = Some(y);
        }
        archive.push_str(&format!(
            "<li><time>{}</time><a href=\"{}\">{}</a></li>\n",
            p.date.map(|d| d.ymd()[5..].to_string()).unwrap_or_default(),
            escape_html(&p.url),
            escape_html(&p.title)
        ));
    }
    if year.is_some() {
        archive.push_str("</ul>\n");
    }
    archive.push_str("</section>\n");
    let archive_url = format!("{}/archive/", root);
    let html = ctx.page(ctx.labels.archive, "", &archive_url, "", &archive);
    write(out_path(out, &root, &archive_url), &html)?;

    // Search: a page that filters search.json in the browser.
    let mut sj = String::from("[");
    for (k, p) in posts.iter().enumerate() {
        if k > 0 {
            sj.push_str(",\n");
        }
        let tags_json: Vec<String> = p.tags.iter().map(|t| format!("\"{}\"", escape_json(t))).collect();
        sj.push_str(&format!(
            "{{\"t\":\"{}\",\"u\":\"{}\",\"d\":\"{}\",\"g\":[{}],\"a\":\"{}\"{}}}",
            escape_json(&p.title),
            escape_json(&p.url),
            escape_json(&p.description),
            tags_json.join(","),
            p.date.map(|d| d.ymd()).unwrap_or_default(),
            // "i": the post's cover image, for themes that show related posts with pictures.
            match (p.cover, p.image.as_ref()) {
                (true, Some(i)) => format!(",\"i\":\"{}\"", escape_json(i)),
                _ => String::new(),
            }
        ));
    }
    sj.push_str("]\n");
    write(format!("{}/search.json", out), &sj)?;
    let search_url = format!("{}/search/", root);
    let script = theme::SEARCH_SCRIPT.replace("__ROOT__", &escape_json(&root)).replace("__RESULTS__", &escape_json(ctx.labels.results));
    let html = ctx.page(
        ctx.labels.search,
        "",
        &search_url,
        "<meta name=\"robots\" content=\"noindex\">\n",
        &format!(
            "<section class=\"search-page\">\n<h1>{}</h1>\n<input id=\"q\" type=\"search\" placeholder=\"{}\" autocomplete=\"off\">\n<p class=\"info\" id=\"info\"></p>\n<ul class=\"post-list\" id=\"results\"></ul>\n</section>\n{}",
            ctx.labels.search,
            ctx.labels.search_placeholder,
            script
        ),
    );
    write(out_path(out, &root, &search_url), &html)?;

    // 404.
    let html = ctx.page(
        ctx.labels.not_found,
        "",
        &format!("{}/404.html", root),
        "<meta name=\"robots\" content=\"noindex\">\n",
        &format!("<h1>{}</h1>\n<p>{}</p>\n<p><a href=\"{}/\">{}</a></p>\n", ctx.labels.not_found, ctx.labels.not_found_text, root, ctx.labels.home),
    );
    write(format!("{}/404.html", out), &html)?;

    // RSS.
    let mut rss = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\" xmlns:content=\"http://purl.org/rss/1.0/modules/content/\">\n<channel>\n<title>{}</title>\n<link>{}</link>\n<description>{}</description>\n<language>{}</language>\n<generator>rablog (Rattle)</generator>\n<atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\"/>\n",
        escape_html(&cfg.title),
        escape_html(&cfg.absolute(&format!("{}/", root))),
        escape_html(&cfg.description),
        escape_html(&cfg.language),
        escape_html(&cfg.absolute(&format!("{}/feed.xml", root)))
    );
    if let Some(d) = posts.first().and_then(|p| p.date) {
        rss.push_str(&format!("<lastBuildDate>{}</lastBuildDate>\n", d.rfc822()));
    }
    for p in posts.iter().take(20) {
        let link = escape_html(&util::encode_path(&cfg.absolute(&p.url)));
        rss.push_str(&format!(
            "<item>\n<title>{}</title>\n<link>{}</link>\n<guid isPermaLink=\"true\">{}</guid>\n{}<description>{}</description>\n<content:encoded><![CDATA[{}]]></content:encoded>\n</item>\n",
            escape_html(&p.title),
            link,
            link,
            p.date.map(|d| format!("<pubDate>{}</pubDate>\n", d.rfc822())).unwrap_or_default(),
            escape_html(&p.description),
            p.html.replace("]]>", "]]]]><![CDATA[>")
        ));
    }
    rss.push_str("</channel>\n</rss>\n");
    write(format!("{}/feed.xml", out), &rss)?;

    // Sitemap.
    let mut sm = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    let latest = posts.first().and_then(|p| p.date).map(|d| d.ymd());
    let mut add = |url: &str, lastmod: Option<String>| {
        sm.push_str(&format!("<url><loc>{}</loc>", escape_html(&util::encode_path(&cfg.absolute(url)))));
        if let Some(m) = lastmod {
            sm.push_str(&format!("<lastmod>{}</lastmod>", m));
        }
        sm.push_str("</url>\n");
    };
    add(&format!("{}/", root), latest.clone());
    for p in posts.iter() {
        add(&p.url, p.date.map(|d| d.ymd()));
    }
    for p in pages.iter() {
        add(&p.url, None);
    }
    add(&tags_url, latest.clone());
    for slug in tags.keys() {
        add(&format!("{}/tags/{}/", root, slug), None);
    }
    add(&archive_url, latest);
    sm.push_str("</urlset>\n");
    write(format!("{}/sitemap.xml", out), &sm)?;

    // robots.txt, llms.txt and llms-full.txt for search engines and AI assistants.
    let mut robots = String::from("User-agent: *\nAllow: /\n");
    if !cfg.base_url.is_empty() {
        robots.push_str(&format!("\nSitemap: {}\n", cfg.absolute(&format!("{}/sitemap.xml", root))));
    }
    write(format!("{}/robots.txt", out), &robots)?;

    let mut llms = format!("# {}\n\n", cfg.title);
    if !cfg.description.is_empty() {
        llms.push_str(&format!("> {}\n\n", cfg.description.replace('\n', " ")));
    }
    if !pages.is_empty() {
        llms.push_str("## Pages\n\n");
        for p in pages.iter() {
            llms.push_str(&format!("- [{}]({}): {}\n", p.title, util::encode_path(&cfg.absolute(&p.url)), p.description));
        }
        llms.push('\n');
    }
    llms.push_str("## Posts\n\n");
    for p in posts.iter() {
        llms.push_str(&format!(
            "- [{}]({}){}: {}\n",
            p.title,
            util::encode_path(&cfg.absolute(&p.url)),
            p.date.map(|d| format!(" ({})", d.ymd())).unwrap_or_default(),
            p.description
        ));
    }
    llms.push_str(&format!("\nFull text of every post: {}\n", cfg.absolute(&format!("{}/llms-full.txt", root))));
    for (lang, base, _) in ctx.alternates.iter() {
        llms.push_str(&format!("This site in {}: {}/llms.txt\n", lang, base.trim_end_matches('/')));
    }
    write(format!("{}/llms.txt", out), &llms)?;

    let mut full = format!("# {}\n\n", cfg.title);
    for p in posts.iter().chain(pages.iter()) {
        full.push_str(&format!("---\n\n# {}\n\nURL: {}\n", p.title, util::encode_path(&cfg.absolute(&p.url))));
        if let Some(d) = p.date {
            full.push_str(&format!("Date: {}\n", d.ymd()));
        }
        full.push_str(&format!("\n{}\n\n", p.markdown.trim()));
    }
    write(format!("{}/llms-full.txt", out), &full)?;

    // The stylesheet and favicon, then the theme's static/, then the site's static/.
    write(format!("{}/style.css", out), &String::from_utf8_lossy(&style))?;
    write(format!("{}/favicon.svg", out), theme::FAVICON)?;
    let mut statics: Vec<(usize, String)> = Vec::new();
    let mut dirs = Vec::new();
    if let Some(d) = tdir.as_ref() {
        dirs.push(format!("{}/static", d));
    }
    dirs.push(format!("{}/static", site));
    for dir in dirs.iter() {
        let mut found = Vec::new();
        util::walk(dir, &mut found);
        statics.extend(found.into_iter().map(|f| (dir.len(), f)));
    }
    for (cut, f) in statics.iter() {
        let rel = &f[*cut..];
        let dest = format!("{}{}", out, rel);
        if let Some(slash) = dest.rfind('/') {
            fs::create_dir_all(&dest[..slash]).map_err(|e| format!("cannot create {}: {}", &dest[..slash], e))?;
        }
        fs::copy(f, &dest).map_err(|e| format!("cannot copy {}: {}", f, e))?;
        written += 1;
    }

    Ok(Stats { pages: posts.len() + pages.len() + tags.len() + total_pages + 4, posts: posts.len(), files: written })
}

/// Where a theme's files are: themes/<name>/, or <name> as a path from the site
/// when it contains a slash. None for the built-in "classic" theme or a missing one.
fn theme_dir(site: &str, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() || name == "classic" {
        return None;
    }
    let dir = if name.contains('/') { format!("{}/{}", site, name.trim_end_matches('/')) } else { format!("{}/themes/{}", site, name) };
    if fs::metadata(format!("{}/base.html", dir)).is_ok() || fs::metadata(format!("{}/style.css", dir)).is_ok() {
        Some(dir)
    } else {
        eprintln!("rablog: theme \"{}\" not found in {}; using the built-in classic theme", name, dir);
        None
    }
}

/// A fingerprint of every input file, to notice edits while serving.
pub fn fingerprint(site: &str) -> u64 {
    let mut files = Vec::new();
    for d in ["content", "static", "layouts", "themes"] {
        util::walk(&format!("{}/{}", site, d), &mut files);
    }
    files.push(format!("{}/rablog.toml", site));
    // A theme given as a path ("../shared/themes/x") lives outside the site: watch it too.
    if let Ok(cfg) = config::load(site) {
        let t = cfg.theme.trim();
        if t.contains('/') {
            util::walk(&format!("{}/{}", site, t.trim_end_matches('/')), &mut files);
        }
    }
    let mut h: u64 = 1469598103934665603;
    for f in files.iter() {
        for b in f.bytes() {
            h = (h ^ b as u64).wrapping_mul(1099511628211);
        }
        h = (h ^ util::mtime(f)).wrapping_mul(1099511628211);
    }
    h
}

/// One Markdown file under content/, for the admin's list.
pub struct Entry {
    pub file: String,
    pub title: String,
    pub date: String,
    pub draft: bool,
    pub post: bool,
    pub url: String,
    pub tags: Vec<String>,
}

/// Every Markdown file under content/, drafts included: posts newest first, then pages.
pub fn list_content(site: &str) -> Result<Vec<Entry>, String> {
    let cfg = config::load(site)?;
    let mut files = Vec::new();
    util::walk(&format!("{}/content", site), &mut files);
    let mut out: Vec<Entry> = Vec::new();
    for f in files.iter().filter(|f| f.ends_with(".md")) {
        let rel = f[site.len() + "/content/".len()..].to_string();
        let text = fs::read_to_string(f).unwrap_or_default();
        let (fm, _) = config::front_matter(&text);
        let draft = fm.get("draft").map(|v| v == "true").unwrap_or(false);
        if rel == "_index.md" {
            out.push(Entry {
                file: rel,
                title: fm.get("title").cloned().unwrap_or_else(|| String::from("_index")),
                date: String::new(),
                draft,
                post: false,
                url: format!("{}/", cfg.base_path()),
                tags: Vec::new(),
            });
            continue;
        }
        if let Some(p) = read_page(site, f, &cfg, true)? {
            out.push(Entry { file: rel, title: p.title, date: p.date.map(|d| d.ymd()).unwrap_or_default(), draft, post: p.post, url: p.url, tags: p.tags });
        }
    }
    out.sort_by(|a, b| b.post.cmp(&a.post).then(b.date.cmp(&a.date)).then(a.file.cmp(&b.file)));
    Ok(out)
}
