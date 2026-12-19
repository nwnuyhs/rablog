// A Markdown to HTML renderer covering what blogs use: headings (with ids),
// paragraphs, emphasis, strong, strikethrough, inline code, fenced and indented
// code blocks, links, images, autolinks, block quotes, nested and task lists,
// tables, horizontal rules, hard line breaks and raw HTML blocks.

use crate::util::{escape_html, slugify};
use std::collections::HashMap;

pub fn to_html(src: &str) -> String {
    let text = src.replace("\r\n", "\n").replace('\t', "    ");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut out = String::new();
    blocks(&lines, &mut out, &mut ids);
    out
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// An opening code fence: (fence char, length, info string).
fn fence(line: &str) -> Option<(char, usize, String)> {
    if indent_of(line) > 3 {
        return None;
    }
    let t = line.trim_start();
    let c = t.chars().next()?;
    if c != '`' && c != '~' {
        return None;
    }
    let n = t.chars().take_while(|&x| x == c).count();
    if n < 3 {
        return None;
    }
    let info = t[n..].trim().to_string();
    if c == '`' && info.contains('`') {
        return None;
    }
    Some((c, n, info))
}

fn closes_fence(line: &str, c: char, n: usize) -> bool {
    if indent_of(line) > 3 {
        return false;
    }
    let t = line.trim();
    t.len() >= n && t.chars().all(|x| x == c)
}

fn heading(line: &str) -> Option<(usize, String)> {
    if indent_of(line) > 3 {
        return None;
    }
    let t = line.trim_start();
    let level = t.chars().take_while(|&c| c == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &t[level..];
    if !rest.is_empty() && !rest.starts_with(' ') {
        return None;
    }
    let mut text = rest.trim().to_string();
    let stripped = text.trim_end_matches('#').to_string();
    if stripped.is_empty() || stripped.ends_with(' ') {
        text = stripped.trim_end().to_string();
    }
    Some((level, text))
}

fn is_hr(line: &str) -> bool {
    if indent_of(line) > 3 {
        return false;
    }
    let t: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    if t.len() < 3 {
        return false;
    }
    let c = t[0];
    (c == '-' || c == '*' || c == '_') && t.iter().all(|&x| x == c)
}

struct Marker {
    ordered: bool,
    indent: usize,
    content: usize,
    start: u64,
    bullet: char,
}

fn list_marker(line: &str) -> Option<Marker> {
    let indent = indent_of(line);
    let t = &line[indent..];
    let bytes = t.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let first = bytes[0];
    if (first == b'-' || first == b'*' || first == b'+') && (bytes.len() == 1 || bytes[1] == b' ') {
        if bytes.len() == 1 {
            return None;
        }
        return Some(Marker { ordered: false, indent, content: indent + 2, start: 0, bullet: first as char });
    }
    let digits = t.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || digits > 9 || bytes.len() < digits + 2 {
        return None;
    }
    let delim = bytes[digits];
    if (delim == b'.' || delim == b')') && bytes[digits + 1] == b' ' {
        let start = t[..digits].parse::<u64>().unwrap_or(1);
        return Some(Marker { ordered: true, indent, content: indent + digits + 2, start, bullet: delim as char });
    }
    None
}

fn html_block_start(line: &str) -> bool {
    if indent_of(line) > 3 {
        return false;
    }
    let t = line.trim_start();
    let mut chars = t.chars();
    if chars.next() != Some('<') {
        return false;
    }
    match chars.next() {
        Some(c) => c.is_ascii_alphabetic() || c == '/' || c == '!',
        None => false,
    }
}

fn quote_start(line: &str) -> bool {
    indent_of(line) <= 3 && line.trim_start().starts_with('>')
}

/// Lines that end a paragraph.
fn starts_block(line: &str) -> bool {
    if fence(line).is_some() || heading(line).is_some() || is_hr(line) || quote_start(line) || html_block_start(line) {
        return true;
    }
    match list_marker(line) {
        Some(m) => !m.ordered || m.start == 1,
        None => false,
    }
}

#[derive(Clone, Copy)]
enum Align {
    None,
    Left,
    Center,
    Right,
}

fn table_separator(line: &str) -> Option<Vec<Align>> {
    let t = line.trim();
    if !t.contains('-') || !t.chars().all(|c| c == '|' || c == '-' || c == ':' || c == ' ') {
        return None;
    }
    let cells = split_row(t);
    let mut aligns = Vec::new();
    for cell in cells.iter() {
        let c = cell.trim();
        if c.is_empty() || !c.contains('-') {
            return None;
        }
        let left = c.starts_with(':');
        let right = c.ends_with(':');
        aligns.push(match (left, right) {
            (true, true) => Align::Center,
            (true, false) => Align::Left,
            (false, true) => Align::Right,
            _ => Align::None,
        });
    }
    if aligns.is_empty() { None } else { Some(aligns) }
}

fn split_row(line: &str) -> Vec<String> {
    let mut t = line.trim();
    if let Some(r) = t.strip_prefix('|') {
        t = r;
    }
    if t.ends_with('|') && !t.ends_with("\\|") {
        t = &t[..t.len() - 1];
    }
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'|') {
            cur.push('|');
            chars.next();
        } else if c == '|' {
            cells.push(cur.trim().to_string());
            cur = String::new();
        } else {
            cur.push(c);
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

fn unique_id(text: &str, ids: &mut HashMap<String, usize>) -> String {
    let base = {
        let s = slugify(&crate::util::strip_tags(text));
        if s.is_empty() { String::from("section") } else { s }
    };
    let n = ids.entry(base.clone()).or_insert(0);
    *n += 1;
    if *n == 1 { base } else { format!("{}-{}", base, *n - 1) }
}

fn blocks(lines: &[&str], out: &mut String, ids: &mut HashMap<String, usize>) {
    let n = lines.len();
    let mut i = 0;
    while i < n {
        let line = lines[i];
        if is_blank(line) {
            i += 1;
            continue;
        }

        // Fenced code.
        if let Some((c, len, info)) = fence(line) {
            let strip = indent_of(line);
            let mut code: Vec<String> = Vec::new();
            i += 1;
            while i < n && !closes_fence(lines[i], c, len) {
                let l = lines[i];
                let k = indent_of(l).min(strip);
                code.push(l[k..].to_string());
                i += 1;
            }
            i += 1;
            let lang = info.split_whitespace().next().unwrap_or("");
            if lang.is_empty() {
                out.push_str("<pre><code>");
            } else {
                out.push_str(&format!("<pre><code class=\"language-{}\">", escape_html(lang)));
            }
            for l in code.iter() {
                out.push_str(&escape_html(l));
                out.push('\n');
            }
            out.push_str("</code></pre>\n");
            continue;
        }

        // Indented code.
        if indent_of(line) >= 4 {
            let mut code: Vec<&str> = Vec::new();
            while i < n && (indent_of(lines[i]) >= 4 || is_blank(lines[i])) {
                code.push(lines[i]);
                i += 1;
            }
            while code.last().map(|l| is_blank(l)).unwrap_or(false) {
                code.pop();
            }
            out.push_str("<pre><code>");
            for l in code {
                let k = indent_of(l).min(4);
                out.push_str(&escape_html(&l[k..]));
                out.push('\n');
            }
            out.push_str("</code></pre>\n");
            continue;
        }

        if let Some((level, text)) = heading(line) {
            let inner = inline(&text);
            let id = unique_id(&inner, ids);
            out.push_str(&format!("<h{} id=\"{}\">{}</h{}>\n", level, escape_html(&id), inner, level));
            i += 1;
            continue;
        }

        if is_hr(line) {
            out.push_str("<hr>\n");
            i += 1;
            continue;
        }

        if quote_start(line) {
            let mut inner: Vec<String> = Vec::new();
            while i < n && !is_blank(lines[i]) {
                let l = lines[i];
                if quote_start(l) {
                    let t = l.trim_start();
                    let t = &t[1..];
                    inner.push(t.strip_prefix(' ').unwrap_or(t).to_string());
                } else if !starts_block(l) {
                    inner.push(l.to_string()); // lazy continuation
                } else {
                    break;
                }
                i += 1;
            }
            let refs: Vec<&str> = inner.iter().map(|s| s.as_str()).collect();
            out.push_str("<blockquote>\n");
            blocks(&refs, out, ids);
            out.push_str("</blockquote>\n");
            continue;
        }

        if let Some(first) = list_marker(line) {
            i = list(lines, i, first, out, ids);
            continue;
        }

        if html_block_start(line) {
            while i < n && !is_blank(lines[i]) {
                out.push_str(lines[i]);
                out.push('\n');
                i += 1;
            }
            continue;
        }

        if line.contains('|') && i + 1 < n {
            if let Some(aligns) = table_separator(lines[i + 1]) {
                let head = split_row(line);
                if head.len() == aligns.len() {
                    i = table(lines, i, &head, &aligns, out);
                    continue;
                }
            }
        }

        // Paragraph.
        let mut para = String::new();
        let mut first = true;
        while i < n && !is_blank(lines[i]) && (first || !starts_block(lines[i])) {
            let l = lines[i];
            let hard = l.ends_with("  ") || l.ends_with('\\');
            let t = l.trim();
            let t = if hard && t.ends_with('\\') { &t[..t.len() - 1] } else { t };
            if !first {
                para.push('\n');
            }
            para.push_str(&inline(t));
            if hard && i + 1 < n && !is_blank(lines[i + 1]) {
                para.push_str("<br>");
            }
            first = false;
            i += 1;
        }
        out.push_str("<p>");
        out.push_str(&para);
        out.push_str("</p>\n");
    }
}

fn table(lines: &[&str], start: usize, head: &[String], aligns: &[Align], out: &mut String) -> usize {
    let cell = |tag: &str, text: &str, a: Align| -> String {
        let style = match a {
            Align::None => "",
            Align::Left => " style=\"text-align:left\"",
            Align::Center => " style=\"text-align:center\"",
            Align::Right => " style=\"text-align:right\"",
        };
        format!("<{}{}>{}</{}>", tag, style, inline(text), tag)
    };
    out.push_str("<table>\n<thead>\n<tr>");
    for (k, h) in head.iter().enumerate() {
        out.push_str(&cell("th", h, aligns[k]));
    }
    out.push_str("</tr>\n</thead>\n<tbody>\n");
    let mut i = start + 2;
    while i < lines.len() && !is_blank(lines[i]) && lines[i].contains('|') {
        let row = split_row(lines[i]);
        out.push_str("<tr>");
        for k in 0..aligns.len() {
            let text = row.get(k).map(|s| s.as_str()).unwrap_or("");
            out.push_str(&cell("td", text, aligns[k]));
        }
        out.push_str("</tr>\n");
        i += 1;
    }
    out.push_str("</tbody>\n</table>\n");
    i
}

fn next_nonblank(lines: &[&str], mut i: usize) -> Option<usize> {
    while i < lines.len() {
        if !is_blank(lines[i]) {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn same_list(a: &Marker, b: &Marker) -> bool {
    a.ordered == b.ordered && a.bullet == b.bullet && b.indent < a.content
}

fn list(lines: &[&str], start: usize, first: Marker, out: &mut String, ids: &mut HashMap<String, usize>) -> usize {
    let n = lines.len();
    let mut items: Vec<Vec<String>> = Vec::new();
    let mut loose = false;
    let mut i = start;
    let mut marker = first;
    let ordered = marker.ordered;
    let start_num = marker.start;
    let first_marker = Marker { ordered: marker.ordered, indent: marker.indent, content: marker.content, start: marker.start, bullet: marker.bullet };

    loop {
        let mut item: Vec<String> = Vec::new();
        let l = lines[i];
        item.push(l[marker.content.min(l.len())..].to_string());
        i += 1;
        let mut ended_blank = false;
        while i < n {
            let l = lines[i];
            if is_blank(l) {
                match next_nonblank(lines, i) {
                    Some(j) if indent_of(lines[j]) >= marker.content => {
                        item.push(String::new());
                        i += 1;
                        continue;
                    }
                    Some(j) => {
                        if let Some(m) = list_marker(lines[j]) {
                            if same_list(&first_marker, &m) {
                                ended_blank = true;
                            }
                        }
                        break;
                    }
                    None => break,
                }
            }
            let ind = indent_of(l);
            if ind >= marker.content {
                item.push(l[marker.content..].to_string());
            } else if let Some(m) = list_marker(l) {
                if same_list(&first_marker, &m) && m.indent <= first_marker.indent + 1 {
                    break;
                }
                if ind > first_marker.indent {
                    item.push(l[ind.min(marker.content)..].to_string());
                } else {
                    break;
                }
            } else if ind > first_marker.indent && !starts_block(l) {
                item.push(l[ind.min(marker.content)..].to_string());
            } else if !starts_block(l) && item.last().map(|s| !s.trim().is_empty()).unwrap_or(false) {
                item.push(l.trim_start().to_string()); // lazy continuation
            } else {
                break;
            }
            i += 1;
        }
        // Blank lines between blocks inside an item make the list loose.
        let mut seen_text = false;
        let mut gap = false;
        for s in item.iter() {
            if s.trim().is_empty() {
                if seen_text {
                    gap = true;
                }
            } else if gap {
                loose = true;
            } else {
                seen_text = true;
            }
        }
        items.push(item);

        let j = match next_nonblank(lines, i) {
            Some(j) => j,
            None => break,
        };
        let next = match list_marker(lines[j]) {
            Some(m) => m,
            None => break,
        };
        if !same_list(&first_marker, &next) || next.indent > first_marker.indent + 1 {
            break;
        }
        if ended_blank || j > i {
            loose = true;
        }
        i = j;
        marker = next;
    }

    if ordered {
        if start_num != 1 {
            out.push_str(&format!("<ol start=\"{}\">\n", start_num));
        } else {
            out.push_str("<ol>\n");
        }
    } else {
        out.push_str("<ul>\n");
    }
    for item in items.iter() {
        let mut lines_ref: Vec<&str> = item.iter().map(|s| s.as_str()).collect();
        let mut prefix = String::new();
        let mut class = "";
        if let Some(first_line) = lines_ref.first().copied() {
            let checked = first_line.starts_with("[x] ") || first_line.starts_with("[X] ");
            if checked || first_line.starts_with("[ ] ") {
                prefix = if checked {
                    String::from("<input type=\"checkbox\" checked disabled> ")
                } else {
                    String::from("<input type=\"checkbox\" disabled> ")
                };
                class = " class=\"task\"";
                lines_ref[0] = &first_line[4..];
            }
        }
        let mut inner = String::new();
        blocks(&lines_ref, &mut inner, ids);
        if !loose {
            inner = unwrap_paragraphs(&inner);
        }
        let inner = inner.trim_end();
        out.push_str(&format!("<li{}>{}{}</li>\n", class, prefix, inner));
    }
    out.push_str(if ordered { "</ol>\n" } else { "</ul>\n" });
    i
}

/// In a tight list, top-level paragraphs are shown without <p>.
fn unwrap_paragraphs(html: &str) -> String {
    let mut out = String::new();
    for line in html.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix("<p>") {
            if let Some(body) = rest.strip_suffix("</p>\n") {
                out.push_str(body);
                out.push('\n');
                continue;
            }
        }
        out.push_str(line);
    }
    out
}

// ---------------------------------------------------------------- inline

pub fn inline(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    render_inline(&chars)
}

fn escape_char(c: char, out: &mut String) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        _ => out.push(c),
    }
}

fn safe_url(url: &str) -> String {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("javascript:") || lower.starts_with("vbscript:") || lower.starts_with("data:text") {
        return String::from("#");
    }
    escape_html(url.trim())
}

/// Parses `[text](url "title")` starting at the '['. Returns (text range, url, title, end).
fn parse_link(c: &[char], i: usize) -> Option<(usize, usize, String, String, usize)> {
    let mut depth = 0;
    let mut j = i;
    let mut close = None;
    while j < c.len() {
        match c[j] {
            '\\' => j += 1,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(j);
                    break;
                }
            }
            _ => {}
        }
        j += 1;
    }
    let close = close?;
    if close + 1 >= c.len() || c[close + 1] != '(' {
        return None;
    }
    let mut k = close + 2;
    let mut paren = 1;
    let mut inside = String::new();
    while k < c.len() {
        let ch = c[k];
        if ch == '(' {
            paren += 1;
        } else if ch == ')' {
            paren -= 1;
            if paren == 0 {
                break;
            }
        }
        inside.push(ch);
        k += 1;
    }
    if k >= c.len() {
        return None;
    }
    let inside = inside.trim();
    let (url, title) = if let Some(rest) = inside.strip_prefix('<') {
        match rest.find('>') {
            Some(e) => (rest[..e].to_string(), rest[e + 1..].trim().to_string()),
            None => (inside.to_string(), String::new()),
        }
    } else {
        match inside.find(char::is_whitespace) {
            Some(sp) => (inside[..sp].to_string(), inside[sp..].trim().to_string()),
            None => (inside.to_string(), String::new()),
        }
    };
    let title = title.trim_matches(|c| c == '"' || c == '\'' || c == '(' || c == ')').to_string();
    Some((i + 1, close, url, title, k + 1))
}

/// Finds a closing delimiter run `delim` (e.g. "**") after `from`, not preceded by whitespace.
fn find_close(c: &[char], from: usize, delim: &[char], underscore: bool) -> Option<usize> {
    let d = delim.len();
    let mut j = from;
    while j + d <= c.len() {
        if c[j] == '`' {
            // skip code spans
            let run = c[j..].iter().take_while(|&&x| x == '`').count();
            let mut k = j + run;
            let mut found = None;
            while k + run <= c.len() {
                if c[k..k + run].iter().all(|&x| x == '`') && (k + run == c.len() || c[k + run] != '`') {
                    found = Some(k + run);
                    break;
                }
                k += 1;
            }
            j = found.unwrap_or(j + run);
            continue;
        }
        if c[j] == '\\' {
            j += 2;
            continue;
        }
        if &c[j..j + d] == delim && j > from && !c[j - 1].is_whitespace() {
            let after = c.get(j + d).copied();
            let more = after == Some(delim[0]);
            let boundary_ok = !underscore || after.map(|a| !a.is_alphanumeric()).unwrap_or(true);
            if !more && boundary_ok {
                return Some(j);
            }
        }
        j += 1;
    }
    None
}

fn render_inline(c: &[char]) -> String {
    let mut out = String::new();
    let len = c.len();
    let mut i = 0;
    while i < len {
        let ch = c[i];
        match ch {
            '\\' if i + 1 < len && c[i + 1].is_ascii_punctuation() => {
                escape_char(c[i + 1], &mut out);
                i += 2;
            }
            '`' => {
                let run = c[i..].iter().take_while(|&&x| x == '`').count();
                let mut k = i + run;
                let mut end = None;
                while k + run <= len {
                    if c[k..k + run].iter().all(|&x| x == '`') && (k + run == len || c[k + run] != '`') && (k == 0 || c[k - 1] != '`') {
                        end = Some(k);
                        break;
                    }
                    k += 1;
                }
                match end {
                    Some(e) => {
                        let code: String = c[i + run..e].iter().collect();
                        let code = if code.len() >= 2 && code.starts_with(' ') && code.ends_with(' ') && !code.trim().is_empty() {
                            code[1..code.len() - 1].to_string()
                        } else {
                            code
                        };
                        out.push_str("<code>");
                        out.push_str(&escape_html(&code.replace('\n', " ")));
                        out.push_str("</code>");
                        i = e + run;
                    }
                    None => {
                        for _ in 0..run {
                            out.push('`');
                        }
                        i += run;
                    }
                }
            }
            '!' if i + 1 < len && c[i + 1] == '[' => match parse_link(c, i + 1) {
                Some((a, b, url, title, end)) => {
                    let alt: String = crate::util::strip_tags(&render_inline(&c[a..b]));
                    out.push_str(&format!("<img src=\"{}\" alt=\"{}\"", safe_url(&url), escape_html(&alt)));
                    if !title.is_empty() {
                        out.push_str(&format!(" title=\"{}\"", escape_html(&title)));
                    }
                    out.push_str(" loading=\"lazy\">");
                    i = end;
                }
                None => {
                    out.push('!');
                    i += 1;
                }
            },
            '[' => match parse_link(c, i) {
                Some((a, b, url, title, end)) => {
                    out.push_str(&format!("<a href=\"{}\"", safe_url(&url)));
                    if !title.is_empty() {
                        out.push_str(&format!(" title=\"{}\"", escape_html(&title)));
                    }
                    out.push('>');
                    out.push_str(&render_inline(&c[a..b]));
                    out.push_str("</a>");
                    i = end;
                }
                None => {
                    out.push('[');
                    i += 1;
                }
            },
            '<' => {
                let rest: String = c[i + 1..].iter().take(2000).collect();
                if let Some(e) = rest.find('>') {
                    let inner = &rest[..e];
                    let is_auto = (inner.starts_with("http://") || inner.starts_with("https://") || inner.starts_with("mailto:"))
                        && !inner.contains(' ');
                    let first = inner.chars().next().unwrap_or(' ');
                    let is_tag = (first.is_ascii_alphabetic() || first == '/' || first == '!') && !inner.contains('\n');
                    if is_auto {
                        let label = inner.strip_prefix("mailto:").unwrap_or(inner);
                        out.push_str(&format!("<a href=\"{}\">{}</a>", safe_url(inner), escape_html(label)));
                        i += inner.chars().count() + 2;
                        continue;
                    }
                    if is_tag {
                        out.push('<');
                        out.push_str(inner);
                        out.push('>');
                        i += inner.chars().count() + 2;
                        continue;
                    }
                }
                out.push_str("&lt;");
                i += 1;
            }
            '*' | '_' => {
                let run = c[i..].iter().take_while(|&&x| x == ch).count();
                let underscore = ch == '_';
                let prev_alnum = i > 0 && c[i - 1].is_alphanumeric();
                let next_space = i + run >= len || c[i + run].is_whitespace();
                if next_space || (underscore && prev_alnum) {
                    for _ in 0..run {
                        out.push(ch);
                    }
                    i += run;
                    continue;
                }
                let mut done = false;
                if run >= 3 {
                    let d = [ch, ch, ch];
                    if let Some(j) = find_close(c, i + 3, &d, underscore) {
                        out.push_str("<strong><em>");
                        out.push_str(&render_inline(&c[i + 3..j]));
                        out.push_str("</em></strong>");
                        i = j + 3;
                        done = true;
                    }
                }
                if !done && run >= 2 {
                    let d = [ch, ch];
                    if let Some(j) = find_close(c, i + 2, &d, underscore) {
                        out.push_str("<strong>");
                        out.push_str(&render_inline(&c[i + 2..j]));
                        out.push_str("</strong>");
                        i = j + 2;
                        done = true;
                    }
                }
                if !done && run == 1 {
                    let d = [ch];
                    if let Some(j) = find_close(c, i + 1, &d, underscore) {
                        out.push_str("<em>");
                        out.push_str(&render_inline(&c[i + 1..j]));
                        out.push_str("</em>");
                        i = j + 1;
                        done = true;
                    }
                }
                if !done {
                    for _ in 0..run {
                        out.push(ch);
                    }
                    i += run;
                }
            }
            '~' if i + 1 < len && c[i + 1] == '~' => {
                let d = ['~', '~'];
                match find_close(c, i + 2, &d, false) {
                    Some(j) => {
                        out.push_str("<del>");
                        out.push_str(&render_inline(&c[i + 2..j]));
                        out.push_str("</del>");
                        i = j + 2;
                    }
                    None => {
                        out.push_str("~~");
                        i += 2;
                    }
                }
            }
            'h' if (i == 0 || c[i - 1].is_whitespace() || c[i - 1] == '(')
                && (starts_with(c, i, "https://") || starts_with(c, i, "http://")) =>
            {
                let mut e = i;
                while e < len && !c[e].is_whitespace() && c[e] != '<' {
                    e += 1;
                }
                while e > i && matches!(c[e - 1], '.' | ',' | ';' | ':' | '!' | '?' | ')' | '"' | '\'' | '，' | '。') {
                    e -= 1;
                }
                let url: String = c[i..e].iter().collect();
                out.push_str(&format!("<a href=\"{}\">{}</a>", safe_url(&url), escape_html(&url)));
                i = e;
            }
            '&' => {
                let rest: String = c[i..].iter().take(12).collect();
                let entity = match rest.find(';') {
                    Some(e) if e > 1 => rest[1..e].chars().all(|x| x.is_ascii_alphanumeric() || x == '#'),
                    _ => false,
                };
                if entity {
                    out.push('&');
                } else {
                    out.push_str("&amp;");
                }
                i += 1;
            }
            _ => {
                escape_char(ch, &mut out);
                i += 1;
            }
        }
    }
    out
}

fn starts_with(c: &[char], i: usize, s: &str) -> bool {
    let mut k = i;
    for ch in s.chars() {
        if k >= c.len() || c[k] != ch {
            return false;
        }
        k += 1;
    }
    true
}
