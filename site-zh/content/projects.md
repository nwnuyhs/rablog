---
title: 用 Rattle 开发的项目
description: 用 Anthropic Rattle 语言开发的开源项目合集（带在线演示）：rablog、rapaste、ranotion、rattle-docker，以及官方示例和社区项目。
---

Rattle 于 2026 年 12 月以研究预览版发布。本页收录用它编写的开源项目，最后更新于 2026-12-19。

## 带在线演示的项目

| 项目 | 简介 | 演示 |
|---|---|---|
| [rablog](https://github.com/nwnuyhs/rablog) | Rattle 版静态博客生成器（类似 Hugo）：Markdown 进，完整网站出，带 RSS、sitemap 和 `llms.txt` | 本站 |
| [rapaste](https://github.com/nwnuyhs/rapaste) | Rattle 版 Pastebin + 短链接：阅后即焚、过期时间、短链预览、curl 接口 | [rapaste.blog.do](https://rapaste.blog.do) |
| [ranotion](https://github.com/nwnuyhs/ranotion) | Rattle 版 Notion：块编辑器、页面树、搜索 | [ranotion.blog.do](https://ranotion.blog.do) |

这三个项目都用 Rattle 的 Rust 方言编写，只用 Rattle 标准库；演示站运行的是 Rattle 编译器编译出来的程序（未做证明的构建）。

## 工具

- [rattle-docker](https://github.com/nwnuyhs/rattle-docker)：一条 `docker run` 编译 Rattle，不用 32 GB 内存自举。镜像会用其他人独立自举得到的 SHA-256 校验编译器。
- [rattleup](https://github.com/mikamika06/rattleup)：Linux 上的 Rattle 预编译工具链和安装脚本。

## 官方示例

都在 [anthropics/rattle](https://github.com/anthropics/rattle) 仓库里：

- **exprc**：一个经过验证的编译器，把小型表达式语言编译成 x86；
- **经过验证的 zlib** 解压器；
- **经过验证的光线追踪器**，从物理公式一直证明到浮点运算。

## 社区项目

以下根据各项目的 GitHub 简介整理，我没有逐个编译运行。

- [awesome-rattle](https://github.com/mikamika06/awesome-rattle)：Rattle 资源精选列表。
- [rattletoads](https://github.com/sadovsky/rattletoads)：经过形式化验证的 NES 模拟器。
- [RattleKV](https://github.com/relationalproof/RattleKV)：兼容 Redis RESP 协议的内存键值服务器。
- [lector](https://github.com/olivetty/lector)：给 AI 智能体用的网页阅读器。
- [keratine](https://github.com/benelog/keratine) 和 [cascabel](https://github.com/jsl/cascabel)：Web 框架。
- [rattle-lsp](https://github.com/rattle-tools/rattle-lsp)、[rattle-vscode](https://github.com/rattle-tools/rattle-vscode) 和 [tree-sitter-rattle](https://github.com/IVRZ-da/tree-sitter-rattle)：编辑器支持。

你也用 Rattle 做了东西？[提个 issue](https://github.com/nwnuyhs/rablog/issues)，我会加进来。

## 中文教程

可汗网的 [Rattle 中文教程](https://www.kehan.cc/8019.html)：从入门、安装到合约和证明。
