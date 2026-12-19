---
title: rablog documentation
description: How to install and use rablog, a static blog generator written in Rattle: commands, content layout, front matter, rablog.toml, themes and deployment.
---

rablog turns a folder of Markdown files into a complete static website. It is written in [Rattle](https://github.com/anthropics/rattle) and compiled with the Rattle compiler into one static x86-64 Linux binary of about 900 KB. Source: [github.com/nwnuyhs/rablog](https://github.com/nwnuyhs/rablog).

## What it makes

- Home page with paginated post list, post pages with previous/next links, and standalone pages
- Tag pages, a tag index and a yearly archive
- `feed.xml` (RSS 2.0 with full content), `sitemap.xml`, `robots.txt` and a `404.html`
- `llms.txt` and `llms-full.txt`, so AI assistants can read the site
- Canonical links, Open Graph tags and JSON-LD (`BlogPosting`) on every post
- A clean built-in theme with dark mode, and theme folders for other looks; English or Chinese labels
- Search that runs in the browser, at `/search/`

## Install

Download the binary from the [releases](https://github.com/nwnuyhs/rablog/releases), or build it with the Rattle Docker image:

```sh
git clone https://github.com/nwnuyhs/rablog
cd rablog
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle rattle-run --build-only --release -o rablog .
```

## Commands

| Command | What it does |
|---|---|
| `rablog new my-blog` | Create a site with a sample post |
| `rablog post "My title"` | Create a draft post in `content/posts/` |
| `rablog serve` | Build, serve at `localhost:1313`, rebuild and reload the browser on every save |
| `rablog serve -D` | The same, including drafts |
| `rablog build` | Write the finished site to `public/` |
| `rablog build -b https://example.com` | Build with a different `base_url` |

`rablog serve --no-watch --host 0.0.0.0 -p 8080` serves a site in production without watching; this site runs that way.

## Content

```
my-blog/
  rablog.toml
  content/
    _index.md          # optional intro on the home page
    about.md           # a page at /about/
    docs/install.md    # a page at /docs/install/
    posts/
      hello.md         # a post at /posts/hello/
  static/              # copied as is (images, CNAME, ...)
  themes/              # optional: theme folders
  layouts/base.html    # optional: replaces the page shell
```

## Front matter

```yaml
---
title: Hello, Rattle
date: 2026-12-19 08:30
tags: [rattle, notes]
description: Shown in lists, feeds and search results.
slug: hello            # optional; default is the file name
image: /cover.png      # optional cover: share image, list thumbnail, header image
updated: 2026-12-20    # optional; shown to search engines as dateModified
draft: true            # skipped unless you pass -D
---
```

A file named `2026-12-19-hello.md` gets its date and slug from the name. Without a `description`, rablog uses the text before `<!--more-->`, or the first paragraph.

## rablog.toml

```toml
title = "My Blog"
description = "What the site is about."
base_url = "https://blog.example.com"
author = "Your Name"
language = "en"            # "zh-CN" for Chinese labels
posts_per_page = 10
theme = "classic"          # or a folder name in themes/
image = "/og.png"          # default share image (og:image)
translations = ["zh-CN=../site-zh"]   # other-language sites, for hreflang
menu = ["Home=/", "Archive=/archive/", "Tags=/tags/", "About=/about/"]
footer = "Markdown is allowed here"
```

## Markdown

Headings get ids for linking. rablog supports emphasis, strong, strikethrough, inline code, fenced and indented code blocks, links, images, autolinks, block quotes, nested lists, task lists, tables with alignment, horizontal rules, hard line breaks and raw HTML. `javascript:` links are removed. See the [Markdown cheat sheet](/posts/markdown-cheat-sheet/).

## Write in the browser

Start `rablog serve` with `RABLOG_ADMIN_PASSWORD` set (10 or more characters) and open `/admin/`. After signing in you can write, edit and delete posts and pages with a live preview, mark drafts, and paste or drop images into the text (saved to `static/uploads/`). Every save writes the Markdown file and rebuilds the site; deleted files go to `.trash/`.

```sh
RABLOG_ADMIN_PASSWORD='a long password' rablog serve
```

The admin answers only on localhost or behind a reverse proxy that serves HTTPS and sends `X-Forwarded-Proto: https`. Five wrong passwords from one address lock it for 15 minutes.

## Themes

rablog has one built-in theme, **classic**: one centered column, for reading.

A theme can also be a folder: `themes/<name>/` with `base.html`, `style.css` and `theme.toml`. Set `theme = "<name>"` in `rablog.toml`. If the folder is missing, rablog falls back to classic.

This site uses the **[Agora theme](https://www.ikehan.com/product/agora-theme-rablog/)** (paid, $19): three columns, laid out like a Q&A site. Topics (your most used tags) and years on the left; the post feed in the middle; on the right, a site card with counts, the latest posts and, on long posts, a table of contents that stays in view. A top bar holds the menu and a search box. It follows dark mode and folds to one column on phones.

To restyle a site yourself, put a `static/style.css` in your site to replace the built-in stylesheet, or a `layouts/base.html` to replace the page shell. The shell can use `{{lang}}`, `{{title}}`, `{{description}}`, `{{site_title}}`, `{{root}}`, `{{head}}`, `{{menu}}`, `{{content}}` and `{{footer}}`.

## Deploy

`public/` is plain files: upload it to any web server, GitHub Pages, Cloudflare Pages or Netlify. rablog only empties an output folder it created itself.
