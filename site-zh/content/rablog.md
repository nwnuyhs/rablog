---
title: rablog 使用文档
description: rablog（用 Rattle 编写的静态博客生成器）的安装和使用方法：命令、目录结构、文章元数据、rablog.toml、主题与部署。
---

rablog 把一个文件夹的 Markdown 文件生成完整的静态网站。它用 [Rattle](https://github.com/anthropics/rattle) 编写，由 Rattle 编译器编译成一个约 900 KB 的 x86-64 Linux 静态程序。源码：[github.com/nwnuyhs/rablog](https://github.com/nwnuyhs/rablog)。

## 能生成什么

- 首页（文章列表分页）、带上一篇/下一篇的文章页、独立页面
- 标签页、标签索引、按年归档
- `feed.xml`（RSS 2.0，含全文）、`sitemap.xml`、`robots.txt` 和 `404.html`
- `llms.txt` 和 `llms-full.txt`，方便 AI 助手读取网站
- 每篇文章都有 canonical、Open Graph 和 JSON-LD（`BlogPosting`）
- 浏览器内搜索（`/search/`）
- 内置简洁主题，支持深色模式；界面可选中文或英文

## 安装

在 [Releases](https://github.com/nwnuyhs/rablog/releases) 下载程序，或者用 Rattle 的 Docker 镜像自己编译：

```sh
git clone https://github.com/nwnuyhs/rablog
cd rablog
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle rattle-run --build-only --release -o rablog .
```

## 命令

| 命令 | 作用 |
|---|---|
| `rablog new my-blog` | 新建网站（带一篇示例文章） |
| `rablog post "我的标题"` | 在 `content/posts/` 新建一篇草稿 |
| `rablog serve` | 生成并在 `localhost:1313` 预览，每次保存自动重新生成并刷新浏览器 |
| `rablog serve -D` | 同上，包含草稿 |
| `rablog build` | 把网站生成到 `public/` |
| `rablog build -b https://example.com` | 用另一个 `base_url` 生成 |

`rablog serve --no-watch --host 0.0.0.0 -p 8080` 可以直接用于正式部署，本站就是这样运行的。

## 目录结构

```
my-blog/
  rablog.toml
  content/
    _index.md          # 可选：首页顶部介绍
    about.md           # 页面 /about/
    docs/install.md    # 页面 /docs/install/
    posts/
      hello.md         # 文章 /posts/hello/
  static/              # 原样复制（图片、CNAME 等）
  themes/              # 可选：主题文件夹
  layouts/base.html    # 可选：替换页面外壳
```

## 文章元数据

```yaml
---
title: 你好，Rattle
date: 2026-12-19 08:30
tags: [rattle, 笔记]
description: 显示在列表、RSS 和搜索结果里的简介。
slug: hello            # 可选，默认用文件名
image: /cover.png      # 可选封面：分享图、列表缩略图、文章头图
updated: 2026-12-20    # 可选，告诉搜索引擎的更新日期
draft: true            # 草稿，加 -D 才会生成
---
```

文件名是 `2026-12-19-hello.md` 时，日期和 slug 会从文件名里取。没有 `description` 时，rablog 用 `<!--more-->` 前面的内容，或者第一段。

## rablog.toml

```toml
title = "我的博客"
description = "这个网站是做什么的。"
base_url = "https://blog.example.com"
author = "你的名字"
language = "zh-CN"         # 中文界面；英文用 "en"
posts_per_page = 10
theme = "classic"          # 或 themes/ 里的主题文件夹名
image = "/og.png"          # 默认分享图（og:image）
translations = ["en=../site"]   # 其他语言版本的网站，用于 hreflang
menu = ["首页=/", "归档=/archive/", "标签=/tags/", "关于=/about/"]
footer = "这里可以写 Markdown"
```

## Markdown

标题会自动生成锚点 id。支持强调、加粗、删除线、行内代码、围栏和缩进代码块、链接、图片、自动链接、引用、嵌套列表、任务列表、带对齐的表格、分隔线、硬换行和原生 HTML。`javascript:` 链接会被过滤。见 [Markdown 速查](/zh/posts/markdown-cheat-sheet/)。

## 在浏览器里写文章

设置环境变量 `RABLOG_ADMIN_PASSWORD`（至少 10 个字符）后运行 `rablog serve`，打开 `/admin/`。登录后可以写、改、删文章和页面，边写边预览，标记草稿，把图片直接粘贴或拖进正文（存到 `static/uploads/`）。每次保存都会写入 Markdown 文件并重新生成网站；删除的文件移到 `.trash/`。

```sh
RABLOG_ADMIN_PASSWORD='一个足够长的密码' rablog serve
```

后台只在本机，或在提供 HTTPS 并发送 `X-Forwarded-Proto: https` 的反向代理后面可用。同一地址输错 5 次密码，锁 15 分钟。

## 主题

rablog 内置 **classic** 主题：单栏居中，适合阅读。

也可以用主题文件夹：放在 `themes/<名字>/` 下，包含 `base.html`、`style.css` 和 `theme.toml`，然后在 `rablog.toml` 里写 `theme = "<名字>"`。主题文件夹不存在时，rablog 会自动改用 classic。

本站用的是 **[Agora 主题](https://www.ikehan.com/product/agora-theme-rablog/)**（付费，19 美元）：问答社区风格的三栏布局，左侧是话题（常用标签）和年份；中间是文章信息流；右侧是网站卡片、最新文章，长文章还有固定在屏幕上的目录。顶栏有菜单和搜索框。支持深色模式，手机上自动变成单栏。

想自己改样式，可以在网站的 `static/style.css` 放自己的样式表，或者用 `layouts/base.html` 替换页面外壳。外壳里可用的变量有 `{{lang}}`、`{{title}}`、`{{description}}`、`{{site_title}}`、`{{root}}`、`{{head}}`、`{{menu}}`、`{{content}}` 和 `{{footer}}`。

## 部署

`public/` 里都是普通文件，可以上传到任何 Web 服务器、GitHub Pages、Cloudflare Pages 或 Netlify。rablog 只会清空它自己创建的输出目录。
