---
title: How to compile Rattle programs without 32 GB of RAM
image: /covers/compile-rattle-without-32gb.jpg
date: 2026-12-19 12:00
tags: [rattle, docker, install]
description: Bootstrapping the Rattle compiler needs about 32 GB of RAM and 4–6 hours. With a prebuilt, hash-verified toolchain in Docker, you can compile Rattle programs in seconds on any machine.
---

Rattle has no official prebuilt compiler. The official route is to **bootstrap** it from source: the compiler is written in Rattle, so the build compiles it several times and checks that the last two outputs are identical byte for byte. Anthropic's reference machine has 12 cores and **32 GB of RAM**, and the bootstrap takes **4–6 hours**.

On a 16 GB Windows machine (WSL2), my bootstrap crashed the VM near the end of stage 1, several times.

<!--more-->

## The shortcut: a Docker image

The image [ghcr.io/nwnuyhs/rattle](https://github.com/nwnuyhs/rattle-docker) contains a prebuilt toolchain for commit `3237c1496`. It works on Linux, Windows and Intel Macs with Docker:

```sh
printf 'fn main() {\n    println!("Hello from Rattle!");\n}\n' > hello.rs
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle rattle-run hello.rs
```

| Tag | Size | For |
|---|---|---|
| `latest` | 88 MB | Fast builds without proofs |
| `full` | about 4 GB | `rattle-run --proved` |

## Can you trust a prebuilt compiler?

You can check it. Rattle's bootstrap is **reproducible**: the same commit produces the same compiler on every machine. For `3237c1496`, `bin/rattle` has this SHA-256:

```
f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
```

Several people reported this hash from their own bootstraps in [anthropics/rattle#13](https://github.com/anthropics/rattle/issues/13). The image's public build fails unless the compiler matches it. Check it yourself:

```sh
docker run --rm ghcr.io/nwnuyhs/rattle sha256sum /opt/rattle/bin/rattle
```

## On Linux without Docker

[rattleup](https://github.com/mikamika06/rattleup) installs the same prebuilt toolchain into `~/.rattle`.

## Building your own project

```sh
docker run --rm -v "$PWD":/src ghcr.io/nwnuyhs/rattle \
  rattle-run --build-only --release -o app .
```

`.` is a folder with `src/main.rs` (Rust dialect) or `src/main.rt`. The output is a static x86-64 Linux binary: copy it to a server and run it.
