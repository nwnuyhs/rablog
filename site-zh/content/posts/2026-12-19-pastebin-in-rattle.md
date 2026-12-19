---
title: 用 Rattle 写一个 Pastebin 和短链接服务
image: /covers/pastebin-in-rattle.jpg
date: 2026-12-19 16:00
tags: [rattle, rapaste, web]
description: rapaste 是一个 Pastebin + 短链接服务，后端不到 900 行 Rattle 代码、只用标准库。本文介绍它的实现，以及 Rattle 标准库目前能做什么。
---

[rapaste](https://rapaste.blog.do) 是一个 Pastebin + 短链接服务，后端只有一个不到 900 行的 Rattle 文件，0.6 秒编译成 444 KB 的静态程序。

<!--more-->

## 功能

- 粘贴文本或代码，得到带行号的页面和原文链接
- **阅后即焚**：第一次查看后自动删除
- 过期时间从 10 分钟到 30 天
- 短链接支持自定义别名；在短链接后面加 `+` 可以先**预览**目标地址
- curl 接口：`cat hello.rt | curl --data-binary @- https://rapaste.blog.do/api/paste`

## Rattle 标准库能做什么

rapaste 用 Rattle 的 Rust 方言编写，只用了 `std`。需要的功能都能直接用：

| 需求 | 用到的 API |
|---|---|
| HTTP 服务器 | `std::net::TcpListener`，每个连接一个线程 |
| 存储 | `std::fs`，一个粘贴一个文件，用 `rename` 原子写入 |
| 随机 ID | 用 `std::fs::File` 读取 `/dev/urandom` |
| 过期清理 | `std::time::SystemTime` 加一个清理线程 |
| 频率限制 | `Arc<Mutex<HashMap<..>>>` |

## 安全的阅后即焚

两个人可能同时打开同一个阅后即焚的粘贴。rapaste 先**重命名**它的元数据文件来“认领”这次查看；`rename` 只会对其中一个人成功，另一个人得到 404。不需要加锁。

## 源码

[github.com/nwnuyhs/rapaste](https://github.com/nwnuyhs/rapaste)，Apache-2.0 许可。
