// The built-in theme. A site can override the page shell with layouts/base.html
// and the stylesheet with static/style.css.

pub const BASE: &str = r#"<!doctype html>
<html lang="{{lang}}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{{title}}</title>
<meta name="description" content="{{description}}">
<meta name="generator" content="rablog (Rattle)">
{{head}}<link rel="alternate" type="application/rss+xml" title="{{site_title}}" href="{{root}}/feed.xml">
<link rel="icon" href="{{root}}/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="{{root}}/style.css?v={{asset_version}}">
</head>
<body>
<header class="site">
  <div class="wrap">
    <a class="brand" href="{{root}}/">{{site_title}}</a>
    <nav>{{menu}}</nav>
  </div>
</header>
<main class="wrap">
{{content}}
</main>
<footer class="site">
  <div class="wrap">{{footer}}</div>
</footer>
</body>
</html>
"#;

pub const STYLE: &str = r#":root {
  --bg: #fdfcfa; --fg: #23211d; --muted: #6f6b63; --line: #e8e5de; --accent: #9c3d24;
  --code: #f4f2ed; --max: 720px;
  --sans: system-ui, -apple-system, "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif;
  --mono: ui-monospace, "SF Mono", "Cascadia Code", Consolas, "Liberation Mono", monospace;
}
@media (prefers-color-scheme: dark) {
  :root { --bg: #171614; --fg: #e9e6df; --muted: #9b968c; --line: #2f2d29; --accent: #e07a5a; --code: #211f1c; }
}
* { box-sizing: border-box; }
html { -webkit-text-size-adjust: 100%; }
body { margin: 0; background: var(--bg); color: var(--fg); font: 17px/1.75 var(--sans); }
a { color: var(--accent); text-underline-offset: 3px; }
.wrap { max-width: var(--max); margin: 0 auto; padding: 0 22px; }
header.site { border-bottom: 1px solid var(--line); }
header.site .wrap { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 20px; padding-top: 18px; padding-bottom: 18px; }
.brand { font-weight: 700; font-size: 19px; color: var(--fg); text-decoration: none; }
header.site nav a { color: var(--muted); text-decoration: none; margin-left: 18px; font-size: 15px; }
header.site nav a:first-child { margin-left: 0; }
header.site nav a:hover, header.site nav a.active { color: var(--fg); }
main { padding-top: 36px; padding-bottom: 56px; min-height: 60vh; }
h1, h2, h3, h4 { line-height: 1.3; margin: 1.8em 0 .6em; letter-spacing: -0.01em; }
h1 { font-size: 32px; margin-top: 0; }
h2 { font-size: 24px; } h3 { font-size: 20px; } h4 { font-size: 17px; }
p, ul, ol, blockquote, pre, table { margin: 0 0 1.2em; }
img { max-width: 100%; height: auto; border-radius: 6px; }
hr { border: 0; border-top: 1px solid var(--line); margin: 2.4em 0; }
blockquote { border-left: 3px solid var(--line); padding: 0 0 0 16px; color: var(--muted); }
code { font: .88em/1.5 var(--mono); background: var(--code); padding: .12em .36em; border-radius: 4px; }
pre { background: var(--code); padding: 14px 16px; border-radius: 8px; overflow-x: auto; }
pre code { background: none; padding: 0; font-size: 14px; line-height: 1.6; }
table { border-collapse: collapse; width: 100%; font-size: 15px; display: block; overflow-x: auto; }
th, td { border: 1px solid var(--line); padding: 6px 10px; }
th { background: var(--code); }
li.task { list-style: none; margin-left: -1.3em; }
.meta { color: var(--muted); font-size: 14px; margin: 0 0 1.4em; }
.meta a { color: var(--muted); }
.tag { display: inline-block; font-size: 13px; padding: 0 8px; border: 1px solid var(--line); border-radius: 99px; margin: 0 4px 4px 0; text-decoration: none; color: var(--muted); }
.tag:hover { color: var(--fg); border-color: var(--muted); }
.intro { margin-bottom: 2.4em; }
.post-list { list-style: none; padding: 0; margin: 0; }
.post-list li { padding: 0 0 26px; margin: 0 0 26px; border-bottom: 1px solid var(--line); }
.post-list li:last-child { border-bottom: 0; }
.post-list h2 { font-size: 22px; margin: 0 0 4px; }
.post-list h2 a { color: var(--fg); text-decoration: none; }
.post-list h2 a:hover { color: var(--accent); }
.post-list .meta { margin: 0 0 8px; }
.post-list p.summary { margin: 0; color: var(--fg); }
.pager { display: flex; justify-content: space-between; gap: 16px; margin-top: 2.6em; padding-top: 1.4em; border-top: 1px solid var(--line); font-size: 15px; }
.pager a { text-decoration: none; max-width: 48%; }
.pager .next { margin-left: auto; text-align: right; }
.archive h2 { font-size: 20px; margin-top: 1.6em; }
.archive ul { list-style: none; padding: 0; }
.archive li { display: flex; gap: 14px; padding: 4px 0; }
.archive time { color: var(--muted); font: 14px/1.9 var(--mono); flex: none; }
.tags-cloud { display: flex; flex-wrap: wrap; gap: 6px; }
.tags-cloud .tag { font-size: 15px; padding: 2px 12px; }
.tags-cloud sup { color: var(--muted); margin-left: 3px; }
footer.site { border-top: 1px solid var(--line); color: var(--muted); font-size: 14px; }
footer.site .wrap { padding-top: 22px; padding-bottom: 40px; }
footer.site a { color: var(--muted); }
.content h2 a.anchor, .content h3 a.anchor { visibility: hidden; text-decoration: none; margin-left: 6px; color: var(--muted); }
.content h2:hover a.anchor, .content h3:hover a.anchor { visibility: visible; }
@media (max-width: 560px) {
  body { font-size: 16px; }
  h1 { font-size: 26px; }
  header.site nav a { margin-left: 12px; }
}
"#;

/// The search page's script; `__ROOT__` and the labels are filled in by site.rs.
pub const SEARCH_SCRIPT: &str = r#"<script>(function(){var root="__ROOT__",fmt="__RESULTS__";var box=document.getElementById('q'),out=document.getElementById('results'),info=document.getElementById('info'),data=null;box.value=new URLSearchParams(location.search).get('q')||'';function esc(s){return String(s).replace(/[&<>"]/g,function(c){return{'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]})}function run(){if(!data)return;var words=box.value.trim().toLowerCase().split(/\s+/).filter(Boolean);var hits=words.length?data.filter(function(p){var h=(p.t+' '+p.d+' '+p.g.join(' ')).toLowerCase();return words.every(function(w){return h.indexOf(w)>=0})}):data;info.textContent=words.length?fmt.replace('%n',hits.length):'';out.innerHTML=hits.map(function(p){return '<li><h2><a href="'+esc(p.u)+'">'+esc(p.t)+'</a></h2><p class="summary">'+esc(p.d)+'</p><div class="actions"><span>'+esc(p.a)+'</span></div></li>'}).join('')}fetch(root+'/search.json').then(function(r){return r.json()}).then(function(j){data=j;run()});box.addEventListener('input',function(){history.replaceState(null,'',box.value?'?q='+encodeURIComponent(box.value):location.pathname);run()});box.focus()})();</script>
"#;

pub const FAVICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#9c3d24"/><path d="M10 7h7.5a5.5 5.5 0 0 1 2.2 10.54L24 25h-4.6l-3.7-7H14v7h-4z M14 10.6v3.9h3.3a1.95 1.95 0 0 0 0-3.9z" fill="#fff" fill-rule="evenodd"/></svg>
"##;

/// Shown only by `rablog serve` (with watching on): reloads the page after a rebuild.
pub const LIVE_RELOAD: &str = r#"<script>(function(){var v=null;function poll(){fetch('/__rablog/version',{cache:'no-store'}).then(function(r){return r.text()}).then(function(t){if(v!==null&&t!==v){location.reload()}v=t}).catch(function(){}).then(function(){setTimeout(poll,800)})}poll()})();</script>
"#;

pub struct Labels {
    pub read: &'static str,
    pub min_read: &'static str,
    pub tags: &'static str,
    pub archive: &'static str,
    pub newer: &'static str,
    pub older: &'static str,
    pub prev: &'static str,
    pub next: &'static str,
    pub tagged: &'static str,
    pub posts: &'static str,
    pub not_found: &'static str,
    pub not_found_text: &'static str,
    pub home: &'static str,
    pub powered: &'static str,
    pub search: &'static str,
    pub search_placeholder: &'static str,
    pub results: &'static str,
    pub subscribe: &'static str,
    pub read_more: &'static str,
    pub topics: &'static str,
    pub all_tags: &'static str,
    pub latest: &'static str,
    pub latest_posts: &'static str,
    pub contents: &'static str,
    pub stat_posts: &'static str,
    pub stat_words: &'static str,
    pub published: &'static str,
    pub edited: &'static str,
}

pub fn labels(zh: bool) -> Labels {
    if zh {
        Labels {
            read: "阅读约 ",
            min_read: "分钟",
            tags: "标签",
            archive: "归档",
            newer: "← 较新的文章",
            older: "更早的文章 →",
            prev: "← 上一篇",
            next: "下一篇 →",
            tagged: "标签：",
            posts: "篇",
            not_found: "页面不存在",
            not_found_text: "你要找的页面不存在，可能已被移动或删除。",
            home: "返回首页",
            powered: "由 <a href=\"https://github.com/nwnuyhs/rablog\">rablog</a> 生成（用 Rattle 编写）",
            search: "搜索",
            search_placeholder: "搜索文章",
            results: "找到 %n 篇文章",
            subscribe: "订阅",
            read_more: "阅读全文",
            published: "发布于 ",
            edited: "编辑于 ",
            topics: "话题",
            all_tags: "全部标签 →",
            latest: "最新",
            latest_posts: "最新文章",
            contents: "目录",
            stat_posts: "文章",
            stat_words: "字数",
        }
    } else {
        Labels {
            read: "",
            min_read: "min read",
            tags: "Tags",
            archive: "Archive",
            newer: "← Newer posts",
            older: "Older posts →",
            prev: "← Previous",
            next: "Next →",
            tagged: "Tagged: ",
            posts: "posts",
            not_found: "Page not found",
            not_found_text: "The page you are looking for does not exist. It may have been moved or deleted.",
            home: "Back to the home page",
            powered: "Built with <a href=\"https://github.com/nwnuyhs/rablog\">rablog</a>, written in Rattle",
            search: "Search",
            search_placeholder: "Search posts",
            results: "%n results",
            subscribe: "Subscribe",
            read_more: "Read more",
            published: "Published ",
            edited: "Updated ",
            topics: "Topics",
            all_tags: "All tags →",
            latest: "Latest",
            latest_posts: "Latest posts",
            contents: "Contents",
            stat_posts: "Posts",
            stat_words: "Words",
        }
    }
}

/// Replaces {{name}} placeholders. Unknown names become empty.
pub fn fill(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len() * 2);
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find("}}") {
            Some(end) => {
                let key = after[..end].trim();
                for (k, v) in vars.iter() {
                    if *k == key {
                        out.push_str(v);
                        break;
                    }
                }
                rest = &after[end + 2..];
            }
            None => {
                out.push_str("{{");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}
