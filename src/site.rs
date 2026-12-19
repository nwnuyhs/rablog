// Loads a site (rablog.toml, content/, static/, layouts/) and writes the HTML.

use crate::config::{self, Config};
use crate::markdown;
use crate::theme::{self, Labels};
use crate::util::{self, escape_html, escape_json, Date};
use std::collections::BTreeMap;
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
    Ok(Some(Page { post, title, date, tags, description, url, html, markdown: body, words: util::count_words(&text) }))
}

struct Ctx<'a> {
    cfg: &'a Config,
    layout: String,
    labels: Labels,
    root: String,
    live: bool,
}

impl<'a> Ctx<'a> {
    fn page(&self, title: &str, description: &str, path: &str, head_extra: &str, content: &str) -> String {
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
        head.push_str(&format!(
            "<meta property=\"og:title\" content=\"{}\">\n<meta property=\"og:description\" content=\"{}\">\n<meta property=\"og:site_name\" content=\"{}\">\n<meta name=\"twitter:card\" content=\"summary\">\n",
            escape_html(if title.is_empty() { &self.cfg.title } else { title }),
            escape_html(&desc),
            escape_html(&self.cfg.title)
        ));
        head.push_str(head_extra);
        let mut menu = String::new();
        for (label, href) in self.cfg.menu.iter() {
            let href = if href.starts_with('/') { format!("{}{}", self.root, href) } else { href.clone() };
            menu.push_str(&format!("<a href=\"{}\">{}</a>", escape_html(&href), escape_html(label)));
        }
        let footer = if self.cfg.footer.is_empty() {
            format!("© {} · {}", escape_html(if self.cfg.author.is_empty() { &self.cfg.title } else { &self.cfg.author }), self.labels.powered)
        } else {
            format!("{} · {}", markdown::inline(&self.cfg.footer), self.labels.powered)
        };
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

    fn list_item(&self, p: &Page) -> String {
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
    let layout = fs::read_to_string(format!("{}/layouts/base.html", site)).unwrap_or_else(|_| theme::BASE.to_string());
    let ctx = Ctx { cfg: &cfg, layout, labels: theme::labels(cfg.zh()), root: cfg.base_path(), live: opts.live_reload };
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
        let url = page_url(n);
        let mut ld = String::new();
        if n == 0 {
            ld = format!(
                "<script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@type\":\"WebSite\",\"name\":\"{}\",\"description\":\"{}\",\"url\":\"{}\"}}</script>\n",
                escape_json(&cfg.title),
                escape_json(&cfg.description),
                escape_json(&util::encode_path(&cfg.absolute(&url)))
            );
        }
        let html = ctx.page("", "", &url, &ld, &content);
        write(out_path(out, &root, &url), &html)?;
    }

    // Posts.
    for (k, p) in posts.iter().enumerate() {
        let mut content = format!(
            "<article class=\"post\">\n<h1>{}</h1>\n<p class=\"meta\">{}</p>\n<div class=\"content\">\n{}</div>\n",
            escape_html(&p.title),
            ctx.meta_line(p),
            p.html
        );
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
        let ld = format!(
            "<meta property=\"og:type\" content=\"article\">\n<script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@type\":\"BlogPosting\",\"headline\":\"{}\",\"description\":\"{}\",\"datePublished\":\"{}\",\"url\":\"{}\",\"keywords\":\"{}\",\"author\":{{\"@type\":\"Person\",\"name\":\"{}\"}},\"inLanguage\":\"{}\"}}</script>\n",
            escape_json(&p.title),
            escape_json(&p.description),
            d,
            escape_json(&util::encode_path(&cfg.absolute(&p.url))),
            escape_json(&p.tags.join(", ")),
            escape_json(if cfg.author.is_empty() { &cfg.title } else { &cfg.author }),
            escape_json(&cfg.language)
        );
        let html = ctx.page(&p.title, &p.description, &p.url, &ld, &content);
        write(out_path(out, &root, &p.url), &html)?;
    }

    // Pages.
    for p in pages.iter() {
        let content = format!("<article class=\"page\">\n<h1>{}</h1>\n<div class=\"content\">\n{}</div>\n</article>\n", escape_html(&p.title), p.html);
        let html = ctx.page(&p.title, &p.description, &p.url, "", &content);
        write(out_path(out, &root, &p.url), &html)?;
    }

    // Tags.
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
    let mut cloud = String::from("<div class=\"tags-cloud\">\n");
    for (slug, (name, list)) in tags.iter() {
        cloud.push_str(&format!(
            "<a class=\"tag\" href=\"{}/tags/{}/\">{}<sup>{}</sup></a>\n",
            root,
            escape_html(slug),
            escape_html(name),
            list.len()
        ));
        let mut content = format!("<h1>{}{}</h1>\n<ul class=\"post-list\">\n", ctx.labels.tagged, escape_html(name));
        for &k in list.iter() {
            content.push_str(&ctx.list_item(&posts[k]));
        }
        content.push_str("</ul>\n");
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
            archive.push_str(&format!("<h2>{}</h2>\n<ul>\n", y));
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

    // Theme files, unless the site's static/ provides them, then static/.
    write(format!("{}/style.css", out), theme::STYLE)?;
    write(format!("{}/favicon.svg", out), theme::FAVICON)?;
    let static_dir = format!("{}/static", site);
    let mut statics = Vec::new();
    util::walk(&static_dir, &mut statics);
    for f in statics.iter() {
        let rel = &f[static_dir.len()..];
        let dest = format!("{}{}", out, rel);
        if let Some(slash) = dest.rfind('/') {
            fs::create_dir_all(&dest[..slash]).map_err(|e| format!("cannot create {}: {}", &dest[..slash], e))?;
        }
        fs::copy(f, &dest).map_err(|e| format!("cannot copy {}: {}", f, e))?;
        written += 1;
    }

    Ok(Stats { pages: posts.len() + pages.len() + tags.len() + total_pages + 3, posts: posts.len(), files: written })
}

/// A fingerprint of every input file, to notice edits while serving.
pub fn fingerprint(site: &str) -> u64 {
    let mut files = Vec::new();
    for d in ["content", "static", "layouts"] {
        util::walk(&format!("{}/{}", site, d), &mut files);
    }
    files.push(format!("{}/rablog.toml", site));
    let mut h: u64 = 1469598103934665603;
    for f in files.iter() {
        for b in f.bytes() {
            h = (h ^ b as u64).wrapping_mul(1099511628211);
        }
        h = (h ^ util::mtime(f)).wrapping_mul(1099511628211);
    }
    h
}
