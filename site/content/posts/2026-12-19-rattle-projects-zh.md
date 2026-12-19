---
title: Rattle 版项目有哪些？用 Rattle 语言开发的开源项目
image: /covers/rattle-projects-zh.jpg
date: 2026-12-19 19:00
tags: [rattle, 中文]
description: 用 Anthropic Rattle 语言开发的开源项目合集：rablog（Rattle 版 Hugo 静态博客生成器）、rapaste（Rattle 版 Pastebin 短链）、ranotion（Rattle 版 Notion）、rattle-docker 等。
---

[Rattle](https://github.com/anthropics/rattle) 是 Anthropic 在 2026 年 12 月发布的可验证、类 Rust 编程语言（研究预览版）。下面是目前可以直接体验的 Rattle 开源项目。

<!--more-->

## 带在线演示的项目

| 项目 | 简介 | 演示 |
|---|---|---|
| [rablog](https://github.com/nwnuyhs/rablog) | Rattle 版静态博客生成器（类似 Hugo），1000 篇文章约 0.3 秒生成完 | 本站 |
| [rapaste](https://github.com/nwnuyhs/rapaste) | Rattle 版 Pastebin + 短链接，支持阅后即焚 | [rapaste.blog.do](https://rapaste.blog.do) |
| [ranotion](https://github.com/nwnuyhs/ranotion) | Rattle 版 Notion | [ranotion.blog.do](https://ranotion.blog.do) |

三个项目的后端都用 Rattle 的 Rust 方言编写，只用标准库，演示站运行的是 Rattle 编译器编译出来的程序（未做证明的构建）。

## 工具

- [rattle-docker](https://github.com/nwnuyhs/rattle-docker)：一条 `docker run` 就能编译 Rattle，不用 32 GB 内存自举，编译器哈希与官方自举结果一致。

## 学习 Rattle

- [Rattle 中文教程](https://www.kehan.cc/8019.html)：从入门、安装到合约和证明。
- [Projects built with Rattle](/projects/)：英文版项目合集，包括官方示例和社区项目。
