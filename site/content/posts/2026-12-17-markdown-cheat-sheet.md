---
title: Markdown cheat sheet for rablog
image: /covers/markdown-cheat-sheet.jpg
date: 2026-12-17 10:00
tags: [rablog, markdown]
description: Every Markdown feature rablog supports, with the source and how it renders.
---

This post shows what rablog's Markdown renderer supports. View the [source](https://github.com/nwnuyhs/rablog/blob/main/site/content/posts/2026-12-17-markdown-cheat-sheet.md) next to it.

<!--more-->

## Text

**Bold**, *italic*, ***both***, ~~strikethrough~~, `inline code`, a [link](https://github.com/anthropics/rattle "Rattle on GitHub"), an autolink <https://rattle.blog.do>, and a bare one: https://rapaste.blog.do.

A line ending with two spaces  
breaks here.

## Lists

- Rattle
- Rust dialect
  - `.rs` crate roots
  - only `std`
- AnTT proofs

1. Write Markdown
2. Run `rablog serve`
3. Publish `public/`

- [x] Tags, archive, RSS
- [x] `llms.txt`
- [ ] Syntax highlighting

## Quote

> Rattle is a Rust-like language whose compiler proves its output.
>
> > Quotes can nest.

## Code

```rust
fn main() {
    let total: u32 = (1..=10).sum();
    println!("sum = {}", total);
}
```

## Table

| Feature | Supported | Notes |
|:--|:--:|--:|
| Tables | yes | with alignment |
| Raw HTML | yes | block and inline |
| Footnotes | no | maybe later |

---

<p style="text-align:center">Raw HTML passes through.</p>
