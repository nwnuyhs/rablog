---
title: rablog：用 Rattle 编写的静态博客生成器
image: /covers/introducing-rablog.jpg
date: 2026-12-19 18:00
tags: [rablog, rattle, 静态网站生成器]
description: rablog 是用 Anthropic Rattle 语言编写的 Hugo 式静态博客生成器，1000 篇文章约 0.3 秒生成完，这个网站就是它生成的。
---

**rablog** 是一个用 [Rattle](https://github.com/anthropics/rattle) 编写的静态博客生成器。把它指向一个 Markdown 文件夹，它就会生成完整的网站：文章、页面、标签、归档、RSS、sitemap 和 `llms.txt`。你正在看的就是它的输出。

<!--more-->

## 为什么做静态网站生成器？

Rattle 擅长的正是静态网站生成器这类程序：读文件、处理文本、写文件，不需要数据库，也不需要网络。静态网站也正好绕开了 Rattle 目前的限制：Rattle 程序只能在 x86-64 Linux 上运行，但它生成的 HTML 在哪儿都能用。

## 数据

以下都在 Linux 容器里，用 commit `3237c1496` 的 Rattle 工具链测得：

| 指标 | 数值 |
|---|---|
| 源码 | 约 3000 行，7 个模块，只用标准库 |
| 编译时间 | 1.2 秒（`rattle-run --release`，未做证明） |
| 程序大小 | 约 900 KB，静态链接，无依赖 |
| 生成 1000 篇文章 | 约 0.3 秒（1133 个页面、1140 个文件） |

## 试一试

```sh
rablog new my-blog
cd my-blog
rablog serve
```

修改 `content/posts/hello-rablog.md`，浏览器会自动刷新。写完运行 `rablog build`，把 `public/` 上传到任何地方即可。更多用法见[文档](/zh/rablog/)。

## 它是怎么写的

rablog 用 Rattle 的 **Rust 方言**编写：crate 根文件 `src/main.rs` 看起来就是普通的 Rust，Rattle 编译器把它当作 `#![dialect(Rust)]` 读取。Rattle 能自动证明 Rust 方言代码的内存安全；这次构建跳过了证明（`--unproved`），所以目前没有定理为它背书。

- `markdown.rs`：Markdown 渲染器，约 900 行
- `site.rs`：读取内容，写出页面、RSS 和 sitemap
- `serve.rs`：一个多线程小型 HTTP 服务器，文件变化时重新生成
- `theme.rs`：内置主题，编译进程序里

多文件 crate、`std::fs`、`std::net`、`std::thread`、`std::sync` 和 `std::time` 都能直接用，不需要改代码。

## 同样用 Rattle 做的项目

- [rapaste](https://rapaste.blog.do)：Pastebin + 短链接
- [ranotion](https://ranotion.blog.do)：Notion 克隆
- [rattle-docker](https://github.com/nwnuyhs/rattle-docker)：装在 Docker 镜像里的编译器

更多见[项目页](/zh/projects/)。
