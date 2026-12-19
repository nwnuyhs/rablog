# rablog：Rattle 版静态博客生成器

[English](README.md) | **中文**

rablog 是一个类似 Hugo、Jekyll 的**静态博客生成器**：把一个文件夹的 Markdown 文件生成完整的静态网站。它用 Anthropic 推出的可验证、类 Rust 编程语言 [Rattle](https://github.com/anthropics/rattle) 编写，并**用 Rattle 编译器编译**成一个独立的程序文件。

**演示站：** 中文 https://rattle.blog.do/zh/ ，英文 https://rattle.blog.do 。分别由 rablog 从 [`site-zh/`](site-zh/) 和 [`site/`](site/) 生成，并由 rablog 自带的服务器提供访问。

- 文章、独立页面、标签、按年归档、首页分页
- RSS（`feed.xml`，含全文）、`sitemap.xml`、`robots.txt`、`404.html`
- 自动生成 **`llms.txt` 和 `llms-full.txt`**，方便 AI 助手读取；每页带 canonical、Open Graph 和 JSON-LD 结构化数据
- 内置简洁主题，支持深色模式；也可以用主题文件夹换外观；中英文界面
- 浏览器内搜索（`/search/`，数据来自 `search.json`）
- `rablog serve`：保存文件后自动重新生成并刷新浏览器
- **在浏览器里写文章**：可选的 `/admin/` 后台，能写、改、删文章和上传图片
- 中英文版本之间的 hreflang、分享图（`og:image`）和面包屑导航
- **1000 篇文章约 0.3 秒生成完**；单个约 1.1 MB 的程序，没有任何依赖

## 快速开始

```sh
rablog new my-blog
cd my-blog
rablog serve          # 打开 http://localhost:1313 ，保存即刷新
rablog build          # 生成网站到 public/
```

Linux x86-64 程序可以在 [Releases](https://github.com/nwnuyhs/rablog/releases) 下载，也可以自己编译（见下文）。中文博客在 `rablog.toml` 里设 `language = "zh-CN"` 即可显示中文界面。

## 命令

| 命令 | 作用 |
|---|---|
| `rablog new <目录>` | 新建网站（带一篇示例文章） |
| `rablog post "<标题>"` | 在 `content/posts/` 新建一篇草稿 |
| `rablog serve [目录]` | 生成、预览，并在修改后自动重新生成（`-p` 端口、`--host`、`-D` 含草稿、`--no-watch` 用于正式部署） |
| `rablog build [目录]` | 生成到 `public/`（`-o` 输出目录、`-b` 网站地址、`-D` 含草稿） |

## 网站结构

```
my-blog/
  rablog.toml              # 标题、简介、base_url、语言、主题、菜单等
  content/_index.md        # 可选：首页顶部介绍
  content/about.md         # 页面 /about/
  content/posts/hello.md   # 文章 /posts/hello/
  static/                  # 原样复制
  layouts/base.html        # 可选：替换页面外壳
```

文章开头的元数据：

```yaml
---
title: 你好，Rattle
date: 2026-12-19 08:30
tags: [rattle, 笔记]
description: 显示在列表、RSS 和搜索结果里的简介。
draft: true
---
```

演示站用的是 **[Agora 主题](https://www.ikehan.com/product/agora-theme-rablog/)**：付费的问答社区风格三栏主题（左侧话题、中间信息流、右侧侧栏和文章目录），不在本仓库里；没有它时，`site/` 会用内置的 classic 主题生成。

完整文档（英文）：https://rattle.blog.do/rablog/

## 在浏览器里写文章

`rablog serve` 还可以开一个写作后台：

```sh
RABLOG_ADMIN_PASSWORD='一个足够长的密码' rablog serve
```

打开 `http://localhost:1313/admin/` 登录后，可以写、改、删文章和页面，边写边预览，标记草稿，直接粘贴或拖入图片（存到 `static/uploads/`）。保存时写入 `content/` 里的 Markdown 文件并重新生成网站。删除的文件移到 `.trash/`，不会真的丢。

- 没设 `RABLOG_ADMIN_PASSWORD`（至少 10 个字符）就不开启。
- 只在本机，或在提供 HTTPS 并发送 `X-Forwarded-Proto: https` 的反向代理后面可用，其他来源一律 403。
- 同一地址输错 5 次密码，锁 15 分钟；登录有效期 7 天。
- 一切仍然是普通文件，不需要数据库。

## 用 Rattle 编译

源码在 [`src/`](src/)，约 3000 行 Rattle 的 Rust 方言代码（Markdown 解析、网站生成、HTTP 服务、主题），只用 Rattle 标准库。装了 Docker 的话：

```sh
./scripts/build-rattle.sh
# 或者
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle rattle-run --build-only --release -o rablog .
```

编译约 **1.2 秒**。镜像 [rattle-docker](https://github.com/nwnuyhs/rattle-docker) 里是官方 commit `3237c1496` 的工具链，编译器哈希与 [anthropics/rattle#13](https://github.com/anthropics/rattle/issues/13) 中多人独立自举的结果一致。这是**未做证明**的构建。同一份源码也能用 rustc 编译（`cargo build --release`）。

rablog 程序只能在 x86-64 Linux 上运行，但它生成的网站可以部署到任何地方。

## 更多 Rattle 项目

- [rapaste](https://github.com/nwnuyhs/rapaste)：Rattle 版 Pastebin + 短链（[演示](https://rapaste.blog.do)）
- [ranotion](https://github.com/nwnuyhs/ranotion)：Rattle 版 Notion（[演示](https://ranotion.blog.do)）
- [rattle-docker](https://github.com/nwnuyhs/rattle-docker)：一条 `docker run` 编译 Rattle
- [Rattle 中文教程](https://www.kehan.cc/8019.html)

## 许可证

Apache-2.0。个人开源项目，与 Anthropic 无关。
