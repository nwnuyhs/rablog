---
title: 不用 32 GB 内存，怎么编译 Rattle 程序
image: /covers/compile-rattle-without-32gb.jpg
date: 2026-12-19 12:00
tags: [rattle, docker, 安装]
description: 从源码自举 Rattle 编译器需要约 32 GB 内存和 4–6 小时。用 Docker 里预编译、经过哈希校验的工具链，任何电脑都能在几秒内编译 Rattle 程序。
---

Rattle 官方没有提供预编译的编译器。官方方法是从源码**自举**：编译器本身用 Rattle 写成，构建时要把它编译好几遍，并检查最后两次的输出逐字节相同。Anthropic 的参考机器是 12 核、**32 GB 内存**，自举要 **4–6 小时**。

我在一台 16 GB 内存的 Windows 电脑（WSL2）上自举，好几次都在第一阶段快结束时把虚拟机撑崩了。

<!--more-->

## 捷径：Docker 镜像

镜像 [ghcr.io/nwnuyhs/rattle](https://github.com/nwnuyhs/rattle-docker) 里是 commit `3237c1496` 的预编译工具链，在装了 Docker 的 Linux、Windows 和 Intel Mac 上都能用：

```sh
printf 'fn main() {\n    println!("Hello from Rattle!");\n}\n' > hello.rs
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle rattle-run hello.rs
```

| 标签 | 大小 | 用途 |
|---|---|---|
| `latest` | 88 MB | 快速编译，不做证明 |
| `full` | 约 4 GB | 支持 `rattle-run --proved` |

## 预编译的编译器可信吗？

可以自己验证。Rattle 的自举是**可复现的**：同一个 commit 在任何机器上编译出的编译器都相同。commit `3237c1496` 的 `bin/rattle` 的 SHA-256 是：

```
f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
```

好几位用户在 [anthropics/rattle#13](https://github.com/anthropics/rattle/issues/13) 里报告了自己自举得到的这个哈希。镜像的公开构建流程中，编译器哈希对不上就会失败。你也可以自己检查：

```sh
docker run --rm ghcr.io/nwnuyhs/rattle sha256sum /opt/rattle/bin/rattle
```

## 不用 Docker 的 Linux

[rattleup](https://github.com/mikamika06/rattleup) 会把同一个预编译工具链装到 `~/.rattle`。

## 编译你自己的项目

```sh
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle \
  rattle-run --build-only --release -o app .
```

`.` 是一个包含 `src/main.rs`（Rust 方言）或 `src/main.rt` 的文件夹。输出是 x86-64 Linux 静态程序，复制到服务器上就能运行。

更详细的中文说明见 [Rattle 安装教程](https://www.kehan.cc/8021.html)。
