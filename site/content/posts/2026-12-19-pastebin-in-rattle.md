---
title: Building a pastebin and URL shortener in Rattle
image: /covers/pastebin-in-rattle.jpg
date: 2026-12-19 16:00
tags: [rattle, rapaste, web]
description: How rapaste, a pastebin and URL shortener, was written in under 900 lines of Rattle with only the standard library, and what Rattle's std supports today.
---

[rapaste](https://rapaste.blog.do) is a pastebin and URL shortener whose backend is one Rattle file of under 900 lines. It compiles in 0.6 s to a 444 KB static binary.

<!--more-->

## What it does

- Paste text or code; get a line-numbered page and a raw URL
- **Read-once** pastes that delete themselves after the first view
- Expiry from 10 minutes to 30 days
- Short links with custom aliases, and `+` at the end of a short link to **preview** where it goes
- A curl API: `cat hello.rt | curl --data-binary @- https://rapaste.blog.do/api/paste`

## What Rattle's standard library could do

I wrote rapaste in Rattle's Rust dialect and used only `std`. Everything I reached for worked:

| Need | API |
|---|---|
| HTTP server | `std::net::TcpListener`, one thread per connection |
| Storage | `std::fs`, one file per paste, atomic writes with `rename` |
| Random ids | reading `/dev/urandom` with `std::fs::File` |
| Expiry | `std::time::SystemTime` and a sweeper thread |
| Rate limits | `Arc<Mutex<HashMap<..>>>` |

## Read-once, safely

Two readers can open a read-once paste at the same moment. rapaste claims the paste by **renaming** its metadata file first; `rename` succeeds for only one of them, and the other gets a 404. No locks needed.

## Source

[github.com/nwnuyhs/rapaste](https://github.com/nwnuyhs/rapaste), Apache-2.0.
