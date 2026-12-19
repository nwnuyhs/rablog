---
title: "rablog: a static blog generator written in Rattle"
image: /covers/introducing-rablog.jpg
date: 2026-12-19 18:00
tags: [rablog, rattle, static site generator]
description: rablog is a Hugo-style static blog generator written in Anthropic's Rattle language. It builds 1,000 posts in about 0.3 seconds, and it generated this site.
---

**rablog** is a static blog generator written in [Rattle](https://github.com/anthropics/rattle). Point it at a folder of Markdown files and it writes a complete website: posts, pages, tags, an archive, an RSS feed, a sitemap and `llms.txt`. You are reading its output.

<!--more-->

## Why a static site generator?

Rattle is good at the kind of program a static site generator is: it reads files, transforms text and writes files, with no database and no network. Static sites also suit Rattle's current limits. Rattle runs on x86-64 Linux only, but the HTML it produces runs everywhere.

## Numbers

All measured with the Rattle toolchain at commit `3237c1496`, in a Linux container:

| Metric | Value |
|---|---|
| Source | about 3,000 lines in 7 modules, standard library only |
| Compile time | 1.2 s (`rattle-run --release`, unproved) |
| Binary | about 900 KB, static, no dependencies |
| Build 1,000 posts | about 0.3 s (1,133 pages and 1,140 files) |

## Try it

```sh
rablog new my-blog
cd my-blog
rablog serve
```

Edit `content/posts/hello-rablog.md` and the browser reloads. Run `rablog build` when you're done, and upload `public/` anywhere. The [documentation](/rablog/) covers the rest.

## How it's built

rablog is written in Rattle's **Rust dialect**: the crate root `src/main.rs` is ordinary-looking Rust, which the Rattle compiler reads as `#![dialect(Rust)]`. Rattle proves Rust-dialect code memory safe on its own; this build skips that proof (`--unproved`), so no theorem covers it yet.

- `markdown.rs`: a Markdown renderer, about 900 lines
- `site.rs`: reading content and writing pages, feeds and sitemaps
- `serve.rs`: a small threaded HTTP server that rebuilds when files change
- `theme.rs`: the built-in theme, compiled into the binary

Multi-file crates, `std::fs`, `std::net`, `std::thread`, `std::sync` and `std::time` all worked without changes.

## Also built with Rattle

- [rapaste](https://rapaste.blog.do): a pastebin and URL shortener
- [ranotion](https://ranotion.blog.do): a Notion clone
- [rattle-docker](https://github.com/nwnuyhs/rattle-docker): the compiler in a Docker image

More on the [projects page](/projects/).
