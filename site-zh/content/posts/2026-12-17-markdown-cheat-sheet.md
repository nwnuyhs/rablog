---
title: rablog Markdown 速查
image: /covers/markdown-cheat-sheet.jpg
date: 2026-12-17 10:00
tags: [rablog, markdown]
slug: markdown-cheat-sheet
description: rablog 支持的所有 Markdown 语法，以及它们的显示效果。
---

这篇文章展示 rablog 的 Markdown 渲染器支持哪些语法，可以对照[源文件](https://github.com/nwnuyhs/rablog/blob/main/site-zh/content/posts/2026-12-17-markdown-cheat-sheet.md)看。

<!--more-->

## 文字

**加粗**、*斜体*、***加粗斜体***、~~删除线~~、`行内代码`、[链接](https://github.com/anthropics/rattle "GitHub 上的 Rattle")、自动链接 <https://rattle.blog.do>，以及直接写的网址：https://rapaste.blog.do。

行末加两个空格  
就会换行。

## 列表

- Rattle
- Rust 方言
  - `.rs` crate 根文件
  - 只用 `std`
- AnTT 证明

1. 写 Markdown
2. 运行 `rablog serve`
3. 发布 `public/`

- [x] 标签、归档、RSS
- [x] `llms.txt`
- [ ] 语法高亮

## 引用

> Rattle 是一门类 Rust 语言，它的编译器会证明输出的正确性。
>
> > 引用可以嵌套。

## 代码

```rust
fn main() {
    let total: u32 = (1..=10).sum();
    println!("sum = {}", total);
}
```

## 表格

| 功能 | 支持 | 说明 |
|:--|:--:|--:|
| 表格 | 是 | 支持对齐 |
| 原生 HTML | 是 | 块级和行内 |
| 脚注 | 否 | 以后可能支持 |

---

<p style="text-align:center">原生 HTML 会原样输出。</p>
