---
title: 后端用 Rattle 写的 Notion 克隆
image: /covers/notion-clone-in-rattle.jpg
date: 2026-12-18 20:00
tags: [rattle, ranotion, web]
description: ranotion 是一个极简的 Notion 式笔记工具，HTTP 后端用 Rattle 编写，不到 1 秒编译成 334 KB 的程序。
---

[ranotion](https://ranotion.blog.do) 是一个个人用的 Notion 式小工具：支持斜杠命令和 Markdown 快捷键的块编辑器、嵌套页面、搜索和回收站。它的后端是一个用 Rattle 编写、没有任何依赖的 HTTP 服务器。

<!--more-->

## 后端

约 400 行 Rattle 的 Rust 方言代码：基于 `std::net` 的 HTTP/1.1 服务器，每个连接一个线程，每个文档在磁盘上存一个 JSON 文件。编辑都在浏览器里完成，服务器负责保存文档和提供页面。

## 用 Rattle 编译

```sh
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle \
  rattle-run --build-only --release --name ranotion -o ranotion .
```

0.75 秒后得到一个 334 KB 的静态程序（同样的代码用 rustc 编译约 500 KB），它就是 [ranotion.blog.do](https://ranotion.blog.do) 演示站在运行的程序。

## 源码

[github.com/nwnuyhs/ranotion](https://github.com/nwnuyhs/ranotion)，带中英文说明。
