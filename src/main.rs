// rablog — a static blog generator written in Rattle.
//
// Markdown files in, a complete static site out: posts, pages, tags, archive,
// RSS, sitemap, robots.txt, llms.txt and llms-full.txt, with a built-in theme.
//
// Written in Rattle's Rust dialect (crate root src/main.rs, read by the Rattle
// compiler as `#![dialect(Rust)]`), using only Rattle's standard library.

mod admin_page;
mod config;
mod markdown;
mod serve;
mod site;
mod theme;
mod util;

use std::env;
use std::fs;
use std::process;
use std::time::Instant;

const VERSION: &str = "0.3.1";

const HELP: &str = "rablog — a static blog generator written in Rattle

Usage:
  rablog new <dir>                 create a new site
  rablog post <title> [-s <dir>]   create a new post in <dir>/content/posts
  rablog build [<dir>] [options]   build the site into <dir>/public
  rablog serve [<dir>] [options]   build, serve, and rebuild on changes
  rablog version

Options:
  -o, --output <dir>     output folder (default: <site>/public)
  -b, --base-url <url>   override base_url from rablog.toml
  -D, --drafts           include posts with draft: true
  -p, --port <port>      serve: port (default 1313)
      --host <host>      serve: address to listen on (default 127.0.0.1)
      --no-watch         serve: don't watch for changes (for production)

Writing in the browser:
  Set RABLOG_ADMIN_PASSWORD (10+ characters) before `rablog serve` to open an
  admin at /admin/ for writing, editing and deleting posts and uploading images.
  It answers only on localhost or behind an HTTPS reverse proxy.
";

struct Args {
    positional: Vec<String>,
    output: Option<String>,
    base_url: Option<String>,
    drafts: bool,
    port: String,
    host: String,
    watch: bool,
    site_flag: Option<String>,
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut a = Args {
        positional: Vec::new(),
        output: None,
        base_url: None,
        drafts: false,
        port: String::from("1313"),
        host: String::from("127.0.0.1"),
        watch: true,
        site_flag: None,
    };
    let mut i = 0;
    while i < raw.len() {
        let arg = raw[i].as_str();
        let mut value = || -> Result<String, String> {
            i += 1;
            raw.get(i).cloned().ok_or_else(|| format!("{} needs a value", arg))
        };
        match arg {
            "-o" | "--output" => a.output = Some(value()?),
            "-b" | "--base-url" => a.base_url = Some(value()?),
            "-p" | "--port" => a.port = value()?,
            "--host" => a.host = value()?,
            "-s" | "--site" => a.site_flag = Some(value()?),
            "-D" | "--drafts" => a.drafts = true,
            "--no-watch" => a.watch = false,
            "-h" | "--help" => a.positional.insert(0, String::from("help")),
            "-V" | "--version" => a.positional.insert(0, String::from("version")),
            _ if arg.starts_with('-') && arg.len() > 1 => return Err(format!("unknown option {}", arg)),
            _ => a.positional.push(arg.to_string()),
        }
        i += 1;
    }
    Ok(a)
}

fn site_dir(p: Option<&String>) -> String {
    let s = p.cloned().unwrap_or_else(|| String::from("."));
    let s = s.trim_end_matches('/').to_string();
    if s.is_empty() { String::from("/") } else { s }
}

fn cmd_build(args: &Args) -> Result<(), String> {
    let site = site_dir(args.positional.get(1));
    let out = args.output.clone().unwrap_or_else(|| format!("{}/public", site));
    let t = Instant::now();
    let opts = site::Options { drafts: args.drafts, live_reload: false, base_url: args.base_url.clone() };
    let stats = site::build(&site, out.trim_end_matches('/'), &opts)?;
    println!(
        "rablog: built {} pages ({} posts, {} files) in {:.1} ms -> {}",
        stats.pages,
        stats.posts,
        stats.files,
        t.elapsed().as_micros() as f64 / 1000.0,
        out
    );
    Ok(())
}

fn cmd_serve(args: &Args) -> Result<(), String> {
    let site = site_dir(args.positional.get(1));
    let out = args.output.clone().unwrap_or_else(|| format!("{}/public", site));
    serve::serve(serve::ServeConfig {
        site,
        out: out.trim_end_matches('/').to_string(),
        host: args.host.clone(),
        port: args.port.clone(),
        watch: args.watch,
        drafts: args.drafts,
        base_url: args.base_url.clone(),
    })
}

fn write_new(path: &str, content: &str) -> Result<(), String> {
    if fs::metadata(path).is_ok() {
        return Err(format!("{} already exists", path));
    }
    util::write_file(path, content.as_bytes())
}

fn cmd_new(args: &Args) -> Result<(), String> {
    let dir = match args.positional.get(1) {
        Some(d) => d.trim_end_matches('/').to_string(),
        None => return Err(String::from("usage: rablog new <dir>")),
    };
    if fs::metadata(format!("{}/rablog.toml", dir)).is_ok() {
        return Err(format!("{} already has a rablog.toml", dir));
    }
    let today = util::date_from_unix(util::now_secs()).ymd();
    write_new(
        &format!("{}/rablog.toml", dir),
        "# rablog site settings\ntitle = \"My Blog\"\ndescription = \"Notes, written in Markdown, built with rablog.\"\n# The address the site will live at, e.g. \"https://blog.example.com\". Used for\n# canonical links, the RSS feed and the sitemap.\nbase_url = \"\"\nauthor = \"\"\n# \"en\" or \"zh-CN\" (Chinese labels).\nlanguage = \"en\"\nposts_per_page = 10\n# \"classic\" (built in) or the name of a theme folder in themes/.\ntheme = \"classic\"\nmenu = [\"Home=/\", \"Archive=/archive/\", \"Tags=/tags/\", \"About=/about/\"]\nfooter = \"\"\n",
    )?;
    write_new(&format!("{}/content/_index.md", dir), "Welcome! This intro comes from `content/_index.md`. Posts live in `content/posts/`.\n")?;
    write_new(
        &format!("{}/content/about.md", dir),
        "---\ntitle: About\n---\n\nThis page comes from `content/about.md`. Every Markdown file outside `content/posts/` becomes a page.\n",
    )?;
    write_new(
        &format!("{}/content/posts/hello-rablog.md", dir),
        &format!(
            "---\ntitle: Hello, rablog\ndate: {}\ntags: [rablog, rattle]\ndescription: The first post of a new rablog site.\n---\n\nThis site is built by **rablog**, a static blog generator written in [Rattle](https://github.com/anthropics/rattle).\n\n## Writing\n\n- Posts go in `content/posts/`, one Markdown file each.\n- Put `title`, `date`, `tags` and `description` in the front matter.\n- Run `rablog serve` and the page reloads as you save.\n\n```rust\nfn main() {{\n    println!(\"Hello from Rattle!\");\n}}\n```\n\n> Run `rablog build` to write the finished site to `public/`.\n",
            today
        ),
    )?;
    let _ = fs::create_dir_all(format!("{}/static", dir));
    write_new(&format!("{}/.gitignore", dir), "/public/\n")?;
    println!("rablog: created a new site in {}\n\n  cd {}\n  rablog serve\n", dir, dir);
    Ok(())
}

fn cmd_post(args: &Args) -> Result<(), String> {
    let title = args.positional[1..].join(" ");
    if title.trim().is_empty() {
        return Err(String::from("usage: rablog post <title>"));
    }
    let site = site_dir(args.site_flag.as_ref());
    config::load(&site)?;
    let now = util::date_from_unix(util::now_secs());
    let mut slug = util::slugify(&title);
    if slug.is_empty() {
        slug = String::from("post");
    }
    let path = format!("{}/content/posts/{}.md", site, slug);
    write_new(
        &path,
        &format!(
            "---\ntitle: \"{}\"\ndate: {} {:02}:{:02}\ntags: []\ndescription: \"\"\ndraft: true\n---\n\n",
            title.replace('"', "\\\""),
            now.ymd(),
            now.hour,
            now.minute
        ),
    )?;
    println!("rablog: created {} (draft: true; preview with `rablog serve -D`)", path);
    Ok(())
}

fn main() {
    let raw: Vec<String> = env::args().skip(1).collect();
    let args = match parse_args(&raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("rablog: {}\n\n{}", e, HELP);
            process::exit(2);
        }
    };
    let command = args.positional.first().cloned().unwrap_or_default();
    let result = match command.as_str() {
        "build" => cmd_build(&args),
        "serve" | "server" => cmd_serve(&args),
        "new" => cmd_new(&args),
        "post" => cmd_post(&args),
        "version" | "--version" => {
            println!("rablog {} (written in Rattle)", VERSION);
            Ok(())
        }
        "" | "help" => {
            print!("{}", HELP);
            Ok(())
        }
        other => Err(format!("unknown command {}\n\n{}", other, HELP)),
    };
    if let Err(e) = result {
        eprintln!("rablog: {}", e);
        process::exit(1);
    }
}
