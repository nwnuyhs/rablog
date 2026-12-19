---
title: A Notion clone with a Rattle backend
image: /covers/notion-clone-in-rattle.jpg
date: 2026-12-18 20:00
tags: [rattle, ranotion, web]
description: ranotion is a minimal Notion-style workspace whose HTTP backend is written in Rattle and compiled into a 334 KB binary in under a second.
---

[ranotion](https://ranotion.blog.do) is a small Notion-style workspace for personal notes: a block editor with slash commands and Markdown shortcuts, nested pages, search and a trash bin. Its backend is a zero-dependency HTTP server written in Rattle.

<!--more-->

## The backend

About 400 lines of Rattle's Rust dialect: an HTTP/1.1 server on `std::net`, a thread per connection, and one JSON file per document on disk. The browser does the editing; the server stores documents and serves the app.

## Compiled with Rattle

```sh
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle \
  rattle-run --build-only --release --name ranotion -o ranotion .
```

0.75 s later there is a 334 KB static binary (rustc's build of the same code was about 500 KB). It runs the demo at [ranotion.blog.do](https://ranotion.blog.do).

## Source

[github.com/nwnuyhs/ranotion](https://github.com/nwnuyhs/ranotion), with English and Chinese READMEs.
