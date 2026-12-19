// The writing admin served at /admin/ when RABLOG_ADMIN_PASSWORD is set:
// one HTML page, its stylesheet and its script. No inline script, so the
// page can run under a strict Content-Security-Policy.

pub const HTML: &str = r####"<!DOCTYPE html>
<html lang="__LANG__" data-root="__ROOT__">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex, nofollow">
<title>Admin · __TITLE__</title>
<link rel="stylesheet" href="admin.css">
<script src="admin.js" defer></script>
</head>
<body>
<header class="bar">
  <a class="brand" href="./#"><span class="logo">R</span><span class="site">__TITLE__</span></a>
  <nav class="bar-actions" id="nav" hidden>
    <a class="btn primary" href="#new" data-t="new">New post</a>
    <a class="btn ghost" href="__ROOT__" target="_blank" rel="noopener" data-t="view_site">View site</a>
    <button class="btn ghost" id="logout" type="button" data-t="logout">Sign out</button>
  </nav>
</header>

<main id="login" class="login" hidden>
  <form class="card login-card" id="login-form">
    <h1 data-t="sign_in">Sign in</h1>
    <p class="muted" data-t="sign_in_hint">Enter the admin password set on the server.</p>
    <input type="password" id="password" autocomplete="current-password" required>
    <button class="btn primary wide" type="submit" data-t="sign_in">Sign in</button>
    <p class="error" id="login-error" role="alert"></p>
  </form>
</main>

<main id="list" class="wrap" hidden>
  <div class="list-head">
    <div class="tabs" id="filters">
      <button type="button" class="tab active" data-f="all" data-t="all">All</button>
      <button type="button" class="tab" data-f="post" data-t="posts">Posts</button>
      <button type="button" class="tab" data-f="draft" data-t="drafts">Drafts</button>
      <button type="button" class="tab" data-f="page" data-t="pages">Pages</button>
    </div>
    <input type="search" id="filter" data-tp="search">
  </div>
  <div class="card"><ul class="entries" id="entries"></ul></div>
</main>

<main id="editor" class="editor" hidden>
  <div class="ed-head">
    <a class="back" href="#" data-t="back">← All posts</a>
    <span class="file" id="file"></span>
    <span class="spacer"></span>
    <label class="check"><input type="checkbox" id="draft"> <span data-t="draft">Draft</span></label>
    <span class="status" id="status"></span>
    <a class="btn ghost" id="view" target="_blank" rel="noopener" hidden data-t="view">View</a>
    <button class="btn primary" id="save" type="button" data-t="save">Save</button>
  </div>
  <div class="toolbar" id="toolbar">
    <button type="button" data-md="h2" title="H2">H2</button>
    <button type="button" data-md="h3" title="H3">H3</button>
    <button type="button" data-md="bold" title="Ctrl+B"><b>B</b></button>
    <button type="button" data-md="italic" title="Ctrl+I"><i>I</i></button>
    <button type="button" data-md="link" data-t="link" data-tt="link">Link</button>
    <button type="button" data-md="quote" data-tt="quote">“ ”</button>
    <button type="button" data-md="code" data-tt="code">&lt;/&gt;</button>
    <button type="button" data-md="ul" data-tt="list">• —</button>
    <button type="button" data-md="ol" data-tt="numbered">1.</button>
    <button type="button" data-md="image" data-t="image">Image</button>
    <input type="file" id="upload" accept="image/*,.pdf,.mp4" multiple hidden>
    <span class="spacer"></span>
    <div class="tabs mobile-only" id="panes">
      <button type="button" class="tab active" data-p="write" data-t="write">Write</button>
      <button type="button" class="tab" data-p="preview" data-t="preview">Preview</button>
    </div>
  </div>
  <div class="panes show-write" id="pane-box">
    <textarea id="src" spellcheck="false"></textarea>
    <article class="preview prose" id="preview"></article>
  </div>
</main>
</body>
</html>
"####;

pub const CSS: &str = r####":root {
  --accent: #1772f6; --accent-soft: rgba(23,114,246,.1); --bg: #f6f6f6; --card: #fff;
  --text: #191b1f; --muted: #8590a6; --line: #ebebeb; --danger: #e0393e; --ok: #0a8f4f;
  --font: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif;
  --mono: ui-monospace, SFMono-Regular, Menlo, Consolas, "Liberation Mono", monospace;
}
@media (prefers-color-scheme: dark) {
  :root { --bg: #121212; --card: #1c1c1e; --text: #e8e8ea; --muted: #8b8f98; --line: #2c2c2e; --accent-soft: rgba(23,114,246,.2); }
}
* { box-sizing: border-box; }
html, body { margin: 0; background: var(--bg); color: var(--text); font: 15px/1.6 var(--font); }
[hidden] { display: none !important; }
a { color: var(--accent); text-decoration: none; }
button, input, textarea { font: inherit; color: inherit; }
.bar { position: sticky; top: 0; z-index: 5; display: flex; align-items: center; gap: 16px; height: 56px; padding: 0 20px;
  background: var(--card); box-shadow: 0 1px 3px rgba(18,18,18,.1); }
.brand { display: flex; align-items: center; gap: 10px; color: var(--text); font-weight: 600; min-width: 0; }
.logo { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 8px; background: var(--accent); color: #fff; font-weight: 700; flex: none; }
.site { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.bar-actions { margin-left: auto; display: flex; gap: 8px; align-items: center; }
.btn { display: inline-flex; align-items: center; justify-content: center; height: 34px; padding: 0 16px; border-radius: 4px;
  border: 1px solid transparent; background: none; cursor: pointer; white-space: nowrap; font-size: 14px; }
.btn.primary { background: var(--accent); color: #fff; }
.btn.primary:hover { background: #0f65e0; }
.btn.primary:disabled { opacity: .6; cursor: default; }
.btn.ghost { color: var(--muted); border-color: var(--line); }
.btn.ghost:hover { color: var(--accent); border-color: var(--accent); }
.btn.wide { width: 100%; height: 40px; }
.card { background: var(--card); border-radius: 4px; box-shadow: 0 1px 3px rgba(18,18,18,.08); }
.muted { color: var(--muted); }
.error { color: var(--danger); min-height: 1.6em; margin: 8px 0 0; font-size: 14px; }

.login { display: grid; place-items: center; min-height: calc(100vh - 56px); padding: 20px; }
.login-card { width: 100%; max-width: 360px; padding: 32px; }
.login-card h1 { margin: 0 0 4px; font-size: 22px; }
.login-card input { width: 100%; height: 42px; margin: 18px 0 14px; padding: 0 12px; border: 1px solid var(--line);
  border-radius: 4px; background: var(--bg); }
.login-card input:focus, .list-head input:focus { outline: none; border-color: var(--accent); }

.wrap { max-width: 960px; margin: 20px auto; padding: 0 16px; }
.list-head { display: flex; align-items: center; gap: 12px; margin-bottom: 12px; flex-wrap: wrap; }
.list-head input { margin-left: auto; height: 34px; width: 240px; max-width: 100%; padding: 0 14px; border: 1px solid var(--line);
  border-radius: 17px; background: var(--card); }
.tabs { display: flex; gap: 4px; }
.tab { height: 32px; padding: 0 12px; border: 0; border-radius: 16px; background: none; color: var(--muted); cursor: pointer; font-size: 14px; }
.tab.active { background: var(--accent-soft); color: var(--accent); font-weight: 600; }
.tab .n { margin-left: 4px; font-weight: 400; opacity: .8; }
.entries { list-style: none; margin: 0; padding: 0; }
.entries li { display: flex; align-items: center; gap: 12px; padding: 14px 20px; border-bottom: 1px solid var(--line); }
.entries li:last-child { border-bottom: 0; }
.entries .main { flex: 1; min-width: 0; }
.entries .t { display: block; color: var(--text); font-size: 16px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.entries .t:hover { color: var(--accent); }
.entries .meta { font-size: 13px; color: var(--muted); }
.entries .meta span + span::before { content: " · "; }
.badge { display: inline-block; margin-left: 8px; padding: 0 6px; border-radius: 3px; font-size: 12px; font-weight: 400; vertical-align: 2px; }
.badge.draft { background: #fff3e0; color: #c66a00; }
.badge.page { background: var(--accent-soft); color: var(--accent); }
.entries .acts { display: flex; gap: 4px; flex: none; }
.entries .acts a, .entries .acts button { height: 30px; padding: 0 10px; border: 0; border-radius: 4px; background: none;
  color: var(--muted); cursor: pointer; font-size: 13px; display: inline-flex; align-items: center; }
.entries .acts a:hover, .entries .acts button:hover { background: var(--bg); color: var(--accent); }
.entries .acts button.confirm { background: var(--danger); color: #fff; }
.empty { padding: 48px 20px; text-align: center; color: var(--muted); }

.editor { display: flex; flex-direction: column; height: calc(100vh - 56px); }
.ed-head { display: flex; align-items: center; gap: 12px; padding: 10px 20px; background: var(--card); border-bottom: 1px solid var(--line); flex-wrap: wrap; }
.back { color: var(--muted); font-size: 14px; }
.back:hover { color: var(--accent); }
.file { font: 13px var(--mono); color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
.spacer { flex: 1; }
.check { display: inline-flex; align-items: center; gap: 6px; font-size: 14px; color: var(--muted); cursor: pointer; }
.status { font-size: 13px; color: var(--muted); }
.status.ok { color: var(--ok); }
.status.err { color: var(--danger); }
.toolbar { display: flex; align-items: center; gap: 2px; padding: 6px 16px; background: var(--card); border-bottom: 1px solid var(--line); overflow-x: auto; }
.toolbar > button { min-width: 34px; height: 30px; padding: 0 8px; border: 0; border-radius: 4px; background: none; color: var(--muted); cursor: pointer; font-size: 14px; white-space: nowrap; }
.toolbar > button:hover { background: var(--bg); color: var(--accent); }
.panes { flex: 1; display: grid; grid-template-columns: 1fr 1fr; min-height: 0; }
#src { width: 100%; height: 100%; padding: 24px 28px; border: 0; border-right: 1px solid var(--line); resize: none; outline: none;
  background: var(--card); font: 14px/1.75 var(--mono); tab-size: 2; }
#src.drop { background: var(--accent-soft); }
.preview { overflow-y: auto; padding: 24px 32px 80px; background: var(--card); }
.mobile-only { display: none; }

.prose { font-size: 15px; line-height: 1.8; word-wrap: break-word; }
.prose h1.title { font-size: 24px; line-height: 1.4; margin: 0 0 20px; }
.prose h2 { font-size: 20px; margin: 28px 0 12px; }
.prose h3 { font-size: 17px; margin: 22px 0 10px; }
.prose p { margin: 0 0 16px; }
.prose img, .prose video { max-width: 100%; height: auto; border-radius: 4px; }
.prose blockquote { margin: 0 0 16px; padding: 0 0 0 14px; border-left: 3px solid var(--line); color: var(--muted); }
.prose code { padding: 2px 5px; border-radius: 3px; background: var(--bg); font: 13px var(--mono); }
.prose pre { padding: 14px 16px; border-radius: 4px; background: var(--bg); overflow-x: auto; line-height: 1.55; }
.prose pre code { padding: 0; background: none; }
.prose table { border-collapse: collapse; margin: 0 0 16px; display: block; overflow-x: auto; }
.prose th, .prose td { padding: 6px 12px; border: 1px solid var(--line); }
.prose hr { border: 0; border-top: 1px solid var(--line); margin: 24px 0; }

@media (max-width: 760px) {
  .bar { padding: 0 12px; gap: 8px; }
  .bar .btn { padding: 0 10px; }
  .bar .ghost[data-t="view_site"] { display: none; }
  .entries li { padding: 12px 14px; align-items: flex-start; flex-direction: column; gap: 4px; }
  .entries .acts { margin-left: -10px; }
  .list-head input { width: 100%; margin-left: 0; }
  .ed-head { padding: 8px 12px; gap: 8px; }
  .file { display: none; }
  .mobile-only { display: flex; }
  #panes { order: -1; margin-right: 6px; }
  .toolbar .spacer { display: none; }
  .panes { grid-template-columns: 1fr; }
  .panes.show-write .preview, .panes.show-preview #src { display: none; }
  #src { border-right: 0; padding: 16px; }
  .preview { padding: 16px 16px 60px; }
}
"####;

pub const JS: &str = r####"(function () {
  'use strict';
  var root = document.documentElement;
  var zh = /^zh/i.test(root.lang);
  var T = zh ? {
    new: '写文章', view_site: '查看网站', logout: '退出', sign_in: '登录', sign_in_hint: '输入服务器上设置的后台密码。',
    all: '全部', posts: '文章', drafts: '草稿', pages: '页面', search: '搜索标题、文件或标签',
    back: '← 全部文章', draft: '草稿', view: '查看', save: '保存', image: '图片', write: '编辑', preview: '预览',
    link: '链接', quote: '引用', code: '代码', list: '列表', numbered: '编号列表',
    edit: '编辑', del: '删除', confirm_del: '确认删除？', page: '页面', untitled: '（无标题）',
    empty: '还没有内容。点右上角「写文章」开始。', none: '没有符合的结果。',
    saving: '保存中…', saved: '已保存，网站已更新', saved_draft: '已保存为草稿（网站上不显示）', unsaved: '有未保存的修改',
    uploading: '上传中…', uploaded: '已插入', need_title: '请先在 title: 后面填上标题', wrong: '密码不对',
    https: '后台只能在本机或 HTTPS 下使用。', leave: '有未保存的修改，确定离开？', deleted: '已移到回收站（.trash）',
    link_text: '链接文字', bold_text: '粗体', italic_text: '斜体', heading: '小标题', code_text: '代码', list_item: '列表项', quote_text: '引用',
    tags: '标签', modified: '编辑于'
  } : {
    new: 'New post', view_site: 'View site', logout: 'Sign out', sign_in: 'Sign in', sign_in_hint: 'Enter the admin password set on the server.',
    all: 'All', posts: 'Posts', drafts: 'Drafts', pages: 'Pages', search: 'Search titles, files or tags',
    back: '← All posts', draft: 'Draft', view: 'View', save: 'Save', image: 'Image', write: 'Write', preview: 'Preview',
    link: 'Link', quote: 'Quote', code: 'Code', list: 'List', numbered: 'Numbered list',
    edit: 'Edit', del: 'Delete', confirm_del: 'Delete?', page: 'Page', untitled: '(untitled)',
    empty: 'Nothing here yet. Click "New post" to start.', none: 'No matches.',
    saving: 'Saving…', saved: 'Saved; the site is updated', saved_draft: 'Saved as a draft (hidden on the site)', unsaved: 'Unsaved changes',
    uploading: 'Uploading…', uploaded: 'Inserted', need_title: 'Fill in the title: line first', wrong: 'Wrong password',
    https: 'The admin works only on localhost or over HTTPS.', leave: 'You have unsaved changes. Leave anyway?', deleted: 'Moved to .trash',
    link_text: 'link text', bold_text: 'bold', italic_text: 'italic', heading: 'Heading', code_text: 'code', list_item: 'item', quote_text: 'quote',
    tags: 'Tags', modified: 'Edited'
  };
  function $(id) { return document.getElementById(id); }
  // Lets a theme on the same site show a "write" button to whoever signed in here.
  var markKey = 'rablog-admin:' + (root.dataset.root || '/');
  function mark(on) { try { if (on) localStorage.setItem(markKey, '1'); else localStorage.removeItem(markKey); } catch (e) {} }
  function esc(s) { return String(s).replace(/[&<>"']/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]; }); }
  document.querySelectorAll('[data-t]').forEach(function (el) { if (T[el.dataset.t]) el.textContent = T[el.dataset.t]; });
  document.querySelectorAll('[data-tt]').forEach(function (el) { el.title = T[el.dataset.tt] || ''; });
  document.querySelectorAll('[data-tp]').forEach(function (el) { el.placeholder = T[el.dataset.tp] || ''; });

  function api(path, opts) {
    opts = opts || {};
    return fetch('api/' + path, {
      method: opts.method || 'GET', body: opts.body, credentials: 'same-origin', cache: 'no-store',
      headers: { 'X-Rablog': '1' }
    }).then(function (r) {
      if (r.status === 401 && path !== 'login') { mark(false); show('login'); throw new Error('signed out'); }
      if (r.status === 403 && !(r.headers.get('content-type') || '').includes('json')) { throw new Error(T.https); }
      return r;
    });
  }
  function apiJSON(path, opts) {
    return api(path, opts).then(function (r) { return r.json(); }).then(function (j) {
      if (!j.ok) throw new Error(j.error || 'error');
      return j;
    });
  }

  // ---- views
  var views = ['login', 'list', 'editor'];
  function show(name) {
    views.forEach(function (v) { $(v).hidden = v !== name; });
    $('nav').hidden = name === 'login';
    if (name === 'login') setTimeout(function () { $('password').focus(); }, 0);
  }
  var dirty = false;
  function route() {
    var h = location.hash;
    if (h === '#new') openEditor('');
    else if (h.indexOf('#edit=') === 0) openEditor(decodeURIComponent(h.slice(6)));
    else loadList();
  }
  window.addEventListener('hashchange', function () {
    if (dirty && !confirm(T.leave)) return;
    dirty = false;
    route();
  });
  window.addEventListener('beforeunload', function (e) { if (dirty) { e.preventDefault(); e.returnValue = ''; } });

  // ---- sign in
  $('login-form').addEventListener('submit', function (e) {
    e.preventDefault();
    $('login-error').textContent = '';
    api('login', { method: 'POST', body: $('password').value }).then(function (r) {
      return r.json().then(function (j) {
        if (!j.ok) throw new Error(r.status === 401 ? T.wrong : j.error);
        $('password').value = '';
        mark(true);
        route();
      });
    }).catch(function (err) { $('login-error').textContent = err.message; });
  });
  $('logout').addEventListener('click', function () {
    apiJSON('logout', { method: 'POST' }).then(function () { mark(false); show('login'); });
  });

  // ---- list
  var entries = [], filter = 'all';
  function loadList() {
    show('list');
    apiJSON('list').then(function (j) { entries = j.entries; renderList(); }).catch(function () {});
  }
  function renderList() {
    var q = $('filter').value.trim().toLowerCase();
    var counts = { all: entries.length, post: 0, draft: 0, page: 0 };
    entries.forEach(function (e) { if (e.draft) counts.draft++; if (e.post) counts.post++; else counts.page++; });
    document.querySelectorAll('#filters .tab').forEach(function (b) {
      b.classList.toggle('active', b.dataset.f === filter);
      b.innerHTML = esc(T[b.dataset.t]) + '<span class="n">' + counts[b.dataset.f] + '</span>';
    });
    var rows = entries.filter(function (e) {
      if (filter === 'post' && !e.post) return false;
      if (filter === 'page' && e.post) return false;
      if (filter === 'draft' && !e.draft) return false;
      if (!q) return true;
      return (e.title + ' ' + e.file + ' ' + e.tags.join(' ')).toLowerCase().indexOf(q) >= 0;
    });
    if (!rows.length) { $('entries').innerHTML = '<li class="empty">' + esc(entries.length ? T.none : T.empty) + '</li>'; return; }
    $('entries').innerHTML = rows.map(function (e) {
      var href = '#edit=' + encodeURIComponent(e.file);
      var meta = [];
      if (e.date) meta.push(esc(e.date));
      meta.push(esc(e.file));
      if (e.tags.length) meta.push(esc(e.tags.join(', ')));
      return '<li><div class="main"><a class="t" href="' + href + '">' + esc(e.title || T.untitled) +
        (e.draft ? '<span class="badge draft">' + esc(T.draft) + '</span>' : '') +
        (!e.post ? '<span class="badge page">' + esc(T.page) + '</span>' : '') +
        '</a><div class="meta"><span>' + meta.join('</span><span>') + '</span></div></div>' +
        '<div class="acts"><a href="' + href + '">' + esc(T.edit) + '</a>' +
        (!e.draft ? '<a href="' + esc(e.url) + '" target="_blank" rel="noopener">' + esc(T.view) + '</a>' : '') +
        '<button type="button" data-del="' + esc(e.file) + '">' + esc(T.del) + '</button></div></li>';
    }).join('');
  }
  $('filter').addEventListener('input', renderList);
  $('filters').addEventListener('click', function (e) {
    var b = e.target.closest('.tab');
    if (b) { filter = b.dataset.f; renderList(); }
  });
  $('entries').addEventListener('click', function (e) {
    var b = e.target.closest('button[data-del]');
    if (!b) return;
    if (!b.classList.contains('confirm')) {
      b.classList.add('confirm');
      b.textContent = T.confirm_del;
      setTimeout(function () { if (b.isConnected) { b.classList.remove('confirm'); b.textContent = T.del; } }, 4000);
      return;
    }
    apiJSON('delete?file=' + encodeURIComponent(b.dataset.del), { method: 'POST' }).then(loadList).catch(function (err) { alert(err.message); });
  });

  // ---- editor
  var src = $('src'), current = '', previewTimer = null;
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function template() {
    var d = new Date();
    var date = d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()) + ' ' + pad(d.getHours()) + ':' + pad(d.getMinutes());
    return '---\ntitle: \ndate: ' + date + '\ntags: []\ndescription: \n---\n\n';
  }
  function status(text, cls) { var s = $('status'); s.textContent = text || ''; s.className = 'status' + (cls ? ' ' + cls : ''); }
  function openEditor(file) {
    show('editor');
    current = file;
    $('file').textContent = file ? 'content/' + file : 'content/posts/…';
    $('view').hidden = true;
    status('');
    var load = file ? api('get?file=' + encodeURIComponent(file)).then(function (r) {
      if (!r.ok) throw new Error('not found');
      return r.text();
    }) : Promise.resolve(template());
    load.then(function (text) {
      src.value = text;
      dirty = false;
      syncDraft();
      renderPreview();
      if (!file) {
        var i = text.indexOf('title: ') + 7;
        src.focus();
        src.setSelectionRange(i, i);
      }
    }).catch(function (err) { status(err.message, 'err'); });
  }

  // front matter helpers
  function fmRange(text) {
    if (text.indexOf('---\n') !== 0) return null;
    var end = text.indexOf('\n---', 3);
    return end < 0 ? null : [4, end + 1];
  }
  function fmGet(text, key) {
    var r = fmRange(text); if (!r) return '';
    var m = text.slice(r[0], r[1]).match(new RegExp('^' + key + ':\\s*(.*)$', 'm'));
    return m ? m[1].trim().replace(/^["']|["']$/g, '') : '';
  }
  function fmSet(text, key, value) {
    var r = fmRange(text);
    if (!r) return value === null ? text : '---\n' + key + ': ' + value + '\n---\n\n' + text;
    var fm = text.slice(r[0], r[1]), re = new RegExp('^' + key + ':.*\\n?', 'm');
    if (value === null) fm = fm.replace(re, '');
    else if (re.test(fm)) fm = fm.replace(re, key + ': ' + value + '\n');
    else fm = fm + key + ': ' + value + '\n';
    return text.slice(0, r[0]) + fm + text.slice(r[1]);
  }
  function syncDraft() { $('draft').checked = fmGet(src.value, 'draft') === 'true'; }
  $('draft').addEventListener('change', function () {
    var pos = src.selectionStart;
    src.value = fmSet(src.value, 'draft', $('draft').checked ? 'true' : null);
    src.setSelectionRange(pos, pos);
    changed();
  });

  function changed() {
    dirty = true;
    status(T.unsaved);
    clearTimeout(previewTimer);
    previewTimer = setTimeout(renderPreview, 350);
  }
  src.addEventListener('input', function () { syncDraft(); changed(); });
  function renderPreview() {
    api('preview', { method: 'POST', body: src.value }).then(function (r) { return r.text(); })
      .then(function (html) { $('preview').innerHTML = html; }).catch(function () {});
  }

  function save() {
    if (!fmGet(src.value, 'title')) { status(T.need_title, 'err'); src.focus(); return; }
    $('save').disabled = true;
    status(T.saving);
    apiJSON('save?file=' + encodeURIComponent(current), { method: 'POST', body: src.value }).then(function (j) {
      dirty = false;
      if (!current) { current = j.file; history.replaceState(null, '', '#edit=' + encodeURIComponent(j.file)); $('file').textContent = 'content/' + j.file; }
      if (j.warning) status(j.warning, 'err');
      else status($('draft').checked ? T.saved_draft : T.saved, 'ok');
      $('view').hidden = !j.url;
      if (j.url) $('view').href = j.url;
    }).catch(function (err) { status(err.message, 'err'); }).then(function () { $('save').disabled = false; });
  }
  $('save').addEventListener('click', save);

  // toolbar
  function surround(before, after, placeholder) {
    var s = src.selectionStart, e = src.selectionEnd, sel = src.value.slice(s, e) || placeholder;
    src.setRangeText(before + sel + after, s, e, 'end');
    src.setSelectionRange(s + before.length, s + before.length + sel.length);
    src.focus(); changed();
  }
  function linePrefix(prefix, placeholder) {
    var s = src.selectionStart, e = src.selectionEnd, v = src.value;
    var start = v.lastIndexOf('\n', s - 1) + 1;
    var block = v.slice(start, e) || placeholder;
    var n = 0;
    var out = block.split('\n').map(function (l) { n++; return (typeof prefix === 'function' ? prefix(n) : prefix) + l; }).join('\n');
    src.setRangeText(out, start, Math.max(e, start + (v.slice(start, e) ? block.length : 0)), 'end');
    src.focus(); changed();
  }
  function insert(text) {
    var s = src.selectionStart;
    src.setRangeText(text, s, src.selectionEnd, 'end');
    src.focus(); changed();
  }
  var actions = {
    h2: function () { linePrefix('## ', T.heading); },
    h3: function () { linePrefix('### ', T.heading); },
    bold: function () { surround('**', '**', T.bold_text); },
    italic: function () { surround('*', '*', T.italic_text); },
    link: function () { surround('[', '](https://)', T.link_text); },
    quote: function () { linePrefix('> ', T.quote_text); },
    code: function () {
      var s = src.selectionStart, e = src.selectionEnd;
      if (src.value.slice(s, e).indexOf('\n') >= 0) surround('```\n', '\n```', '');
      else surround('`', '`', T.code_text);
    },
    ul: function () { linePrefix('- ', T.list_item); },
    ol: function () { linePrefix(function (n) { return n + '. '; }, T.list_item); },
    image: function () { $('upload').click(); }
  };
  $('toolbar').addEventListener('click', function (e) {
    var b = e.target.closest('button[data-md]');
    if (b) actions[b.dataset.md]();
  });
  $('panes').addEventListener('click', function (e) {
    var b = e.target.closest('.tab');
    if (!b) return;
    document.querySelectorAll('#panes .tab').forEach(function (x) { x.classList.toggle('active', x === b); });
    $('pane-box').className = 'panes show-' + b.dataset.p;
    if (b.dataset.p === 'preview') renderPreview();
  });

  // uploads: the picker, paste and drag-and-drop
  function upload(files) {
    files = Array.prototype.slice.call(files || []);
    if (!files.length) return;
    status(T.uploading);
    files.reduce(function (p, f) {
      return p.then(function () {
        var name = f.name && f.name.indexOf('.') > 0 ? f.name : 'image.' + ((f.type.split('/')[1] || 'png').replace('jpeg', 'jpg'));
        return apiJSON('upload?name=' + encodeURIComponent(name), { method: 'POST', body: f }).then(function (j) {
          var alt = name.replace(/\.[^.]+$/, '').replace(/[-_]+/g, ' ');
          insert(/\.(pdf|mp4)$/i.test(j.url) ? '[' + alt + '](' + j.url + ')' : '![' + alt + '](' + j.url + ')\n');
        });
      });
    }, Promise.resolve()).then(function () { status(T.uploaded, 'ok'); }).catch(function (err) { status(err.message, 'err'); });
  }
  $('upload').addEventListener('change', function () { upload(this.files); this.value = ''; });
  src.addEventListener('paste', function (e) {
    var files = e.clipboardData && e.clipboardData.files;
    if (files && files.length) { e.preventDefault(); upload(files); }
  });
  src.addEventListener('dragover', function (e) { e.preventDefault(); src.classList.add('drop'); });
  src.addEventListener('dragleave', function () { src.classList.remove('drop'); });
  src.addEventListener('drop', function (e) {
    src.classList.remove('drop');
    if (e.dataTransfer && e.dataTransfer.files.length) { e.preventDefault(); upload(e.dataTransfer.files); }
  });

  document.addEventListener('keydown', function (e) {
    if (!(e.ctrlKey || e.metaKey) || $('editor').hidden) return;
    var k = e.key.toLowerCase();
    if (k === 's') { e.preventDefault(); save(); }
    else if (k === 'b' && document.activeElement === src) { e.preventDefault(); actions.bold(); }
    else if (k === 'i' && document.activeElement === src) { e.preventDefault(); actions.italic(); }
  });
  src.addEventListener('keydown', function (e) {
    if (e.key === 'Tab' && !e.shiftKey) { e.preventDefault(); insert('  '); }
  });

  // start: signed in already?
  api('session').then(function (r) {
    if (r.ok) { mark(true); route(); } else show('login');
  }).catch(function (err) {
    show('login');
    if (err.message !== 'signed out') $('login-error').textContent = err.message;
  });
})();
"####;
