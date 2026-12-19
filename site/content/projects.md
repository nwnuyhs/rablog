---
title: Projects built with Rattle
description: A list of open-source projects written in Anthropic's Rattle language, with live demos: rablog, rapaste, ranotion, rattle-docker, the official examples and community projects.
---

Rattle was released as a research preview in December 2026. This page lists open-source projects written in it. Last updated 2026-12-19.

## Projects with live demos

| Project | What it is | Demo |
|---|---|---|
| [rablog](https://github.com/nwnuyhs/rablog) | A static blog generator (like Hugo): Markdown in, a full site with RSS, sitemap and `llms.txt` out | this site |
| [rapaste](https://github.com/nwnuyhs/rapaste) | A pastebin and URL shortener: read-once pastes, expiry, link preview, curl API | [rapaste.blog.do](https://rapaste.blog.do) |
| [ranotion](https://github.com/nwnuyhs/ranotion) | A minimal Notion clone: block editor, page tree, search | [ranotion.blog.do](https://ranotion.blog.do) |

All three are written in Rattle's Rust dialect with only Rattle's standard library, and the demos run binaries compiled by the Rattle compiler (unproved builds).

## Tools

- [rattle-docker](https://github.com/nwnuyhs/rattle-docker): the Rattle compiler in one `docker run`, so you can compile Rattle without a 32 GB bootstrap. The image checks the compiler's SHA-256 against independent bootstraps.
- [rattleup](https://github.com/mikamika06/rattleup): prebuilt Rattle toolchains and an installer for Linux.

## Official examples

In [anthropics/rattle](https://github.com/anthropics/rattle):

- **exprc**, a verified compiler from a small expression language to x86;
- a **verified zlib** decompressor;
- a **verified ray tracer**, proved from the physics down to floating point.

## Community projects

These are listed from their GitHub descriptions; I have not built them all.

- [awesome-rattle](https://github.com/mikamika06/awesome-rattle): a curated list of Rattle resources.
- [rattletoads](https://github.com/sadovsky/rattletoads): a formally verified NES emulator.
- [RattleKV](https://github.com/relationalproof/RattleKV): an in-memory key-value server speaking Redis RESP.
- [lector](https://github.com/olivetty/lector): a web reader for AI agents.
- [keratine](https://github.com/benelog/keratine) and [cascabel](https://github.com/jsl/cascabel): web frameworks.
- [rattle-lsp](https://github.com/rattle-tools/rattle-lsp), [rattle-vscode](https://github.com/rattle-tools/rattle-vscode) and [tree-sitter-rattle](https://github.com/IVRZ-da/tree-sitter-rattle): editor support.

Built something with Rattle? [Open an issue](https://github.com/nwnuyhs/rablog/issues) and I'll add it.

## In Chinese

A Chinese tutorial series: [Rattle 中文教程](https://www.kehan.cc/8019.html).
