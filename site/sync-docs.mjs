import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '..');
const docRoot = path.join(repoRoot, 'doc');
const outRoot = path.join(__dirname, 'content', 'docs');
// Next.js `basePath: '/honk-box'` automatically prefixes internal MDX `<Link>` hrefs.
const BASE = '';

const LOCALES = [
  {
    key: 'en',
    srcDir: path.join(docRoot, 'en'),
    migDir: path.join(docRoot, 'migration', 'en'),
    labels: {
      gettingStarted: 'Getting Started',
      reference: 'Configuration Reference',
      design: 'Architecture & Design',
      operations: 'Operations',
      migration: 'Migration',
    },
  },
  {
    key: 'zh-cn',
    srcDir: path.join(docRoot, 'zh'),
    migDir: path.join(docRoot, 'migration', 'zh'),
    labels: {
      gettingStarted: '快速开始',
      reference: '配置参考',
      design: '架构与设计',
      operations: '运维指南',
      migration: '版本迁移',
    },
  },
  {
    key: 'zh-tw',
    srcDir: path.join(docRoot, 'zh-TW'),
    migDir: path.join(docRoot, 'migration', 'zh'),
    labels: {
      gettingStarted: '快速開始',
      reference: '配置參考',
      design: '架構與設計',
      operations: '維運指南',
      migration: '版本遷移',
    },
  },
];

const MIGRATION_SLUG_MAP = {
  'v0.1.0-beta.21.md': 'v010-beta21',
  'v0.1.0-beta.3.md': 'v010-beta3',
  'v0.1.0-beta.1.md': 'v010-beta1',
};

function cleanDir(dir) {
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
}

function walkMd(dir, rel = '') {
  const results = [];
  if (!fs.existsSync(dir)) return results;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const relPath = rel ? path.posix.join(rel, entry.name) : entry.name;
    const absPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      results.push(...walkMd(absPath, relPath));
    } else if (entry.isFile() && entry.name.endsWith('.md')) {
      results.push(relPath);
    }
  }
  return results;
}

function convertGithubAlerts(markdown) {
  const map = {
    NOTE: 'info',
    TIP: 'info',
    IMPORTANT: 'info',
    WARNING: 'warn',
    CAUTION: 'error',
  };
  const lines = markdown.split('\n');
  const out = [];
  let inFence = false;
  let i = 0;

  while (i < lines.length) {
    const line = lines[i];
    if (/^\s*```/.test(line)) {
      inFence = !inFence;
      out.push(line);
      i++;
      continue;
    }
    if (!inFence) {
      const m = line.match(/^>\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*$/i);
      if (m) {
        const type = map[m[1].toUpperCase()];
        const body = [];
        i++;
        while (i < lines.length && /^>/.test(lines[i])) {
          body.push(lines[i].replace(/^>\s?/, ''));
          i++;
        }
        out.push(`<Callout type="${type}">`);
        out.push(...body);
        out.push('</Callout>');
        continue;
      }
    }
    out.push(line);
    i++;
  }
  return out.join('\n');
}

function escapeMdxSegment(text) {
  // Preserve allowed JSX/HTML tags while escaping raw <placeholders> and {braces}
  const allowedTagRe =
    /^<\/?(?:Callout|br|details|summary|kbd|sup|sub|img|a|code|pre|table|thead|tbody|tr|th|td)\b/i;

  let out = '';
  let i = 0;
  while (i < text.length) {
    const ch = text[i];
    if (ch === '<') {
      const rest = text.slice(i);
      // Auto-link like <https://...>
      const autoLink = rest.match(/^<(https?:\/\/[^>\s]+)>/);
      if (autoLink) {
        out += `[${autoLink[1]}](${autoLink[1]})`;
        i += autoLink[0].length;
        continue;
      }
      if (allowedTagRe.test(rest)) {
        const closeIdx = rest.indexOf('>');
        if (closeIdx !== -1) {
          out += rest.slice(0, closeIdx + 1);
          i += closeIdx + 1;
          continue;
        }
      }
      out += '&lt;';
      i++;
      continue;
    }
    if (ch === '{') {
      out += '\\{';
      i++;
      continue;
    }
    if (ch === '}') {
      out += '\\}';
      i++;
      continue;
    }
    out += ch;
    i++;
  }
  return out;
}

function sanitizeMdxLine(line) {
  const isTableRow = line.trimStart().startsWith('|');
  // Split by inline code spans `...` (including multi-backtick spans)
  let result = '';
  let i = 0;
  while (i < line.length) {
    if (line[i] === '`') {
      let ticks = 0;
      while (i + ticks < line.length && line[i + ticks] === '`') ticks++;
      const delim = '`'.repeat(ticks);
      const end = line.indexOf(delim, i + ticks);
      if (end !== -1) {
        let codeSpan = line.slice(i, end + ticks);
        if (isTableRow) {
          codeSpan = codeSpan.replace(/(?<!\\)\|/g, '\\|');
        }
        result += codeSpan;
        i = end + ticks;
        continue;
      }
    }
    let nextTick = line.indexOf('`', i);
    if (nextTick === -1) nextTick = line.length;
    result += escapeMdxSegment(line.slice(i, nextTick));
    i = nextTick;
  }
  return result;
}

function sanitizeAndRewrite(markdown, currentRelPosix, locale) {
  const lines = markdown.split('\n');
  let inFence = false;
  const currentDir = path.posix.dirname(currentRelPosix);
  const urlPrefix = `${BASE}/${locale.key}/docs`;

  return lines
    .map((line) => {
      if (/^\s*```/.test(line)) {
        inFence = !inFence;
        if (inFence) {
          return line.replace(/^(\s*```)(dae|fstab)\b/, '$1text');
        }
        return line;
      }
      if (inFence) return line;

      const rewritten = line.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (full, text, href) => {
        if (/^(https?:|mailto:|#)/i.test(href)) return full;
        const [rawPath, hash] = href.split('#');
        if (!rawPath || !rawPath.endsWith('.md')) return full;

        const resolved = path.posix.normalize(
          currentDir === '.' ? rawPath : path.posix.join(currentDir, rawPath)
        );
        const anchor = hash ? `#${hash}` : '';

        if (resolved.startsWith('..')) {
          const migMatch = resolved.match(/migration\/(?:en|zh)\/(v[^/]+\.md)$/);
          if (migMatch && MIGRATION_SLUG_MAP[migMatch[1]]) {
            return `[${text}](${urlPrefix}/migration/${MIGRATION_SLUG_MAP[migMatch[1]]}/${anchor})`;
          }
          const srcLangDir = locale.key === 'en' ? 'en' : locale.key === 'zh-cn' ? 'zh' : 'zh-TW';
          const repoRel = path.posix.normalize(path.posix.join('doc', srcLangDir, currentDir, rawPath));
          return `[${text}](https://github.com/atpd-project/honk-box/blob/testing/${repoRel}${anchor})`;
        }

        const slug = resolved.replace(/\.md$/, '').toLowerCase();
        return `[${text}](${urlPrefix}/${slug}/${anchor})`;
      });

      return sanitizeMdxLine(rewritten);
    })
    .join('\n');
}

function transformDoc(raw, fallbackTitle, relPosix, locale, extraNotice = '') {
  let content = raw.replace(/\r\n/g, '\n');
  let title = fallbackTitle;

  if (content.startsWith('---\n')) {
    const end = content.indexOf('\n---\n', 4);
    if (end !== -1) {
      content = content.slice(end + 5);
    }
  }

  const h1Match = content.match(/^#\s+(.+?)\s*$/m);
  if (h1Match) {
    title = h1Match[1].replace(/`/g, '').trim();
    content = content.replace(/^#\s+.+?\n+/, '');
  }

  content = convertGithubAlerts(content);
  content = sanitizeAndRewrite(content, relPosix, locale);

  const noticeBlock = extraNotice ? `${extraNotice}\n\n` : '';
  const frontmatter = `---\ntitle: ${JSON.stringify(title)}\n---\n\n`;
  return frontmatter + noticeBlock + content.trimStart();
}

function writeFile(filePath, content) {
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, content, 'utf8');
}

function writeMetaFiles(localeDir, labels) {
  writeFile(
    path.join(localeDir, 'meta.json'),
    JSON.stringify(
      {
        title: 'Documentation',
        pages: [
          'index',
          `---${labels.gettingStarted}---`,
          'how-to-start',
          'configuration',
          `---${labels.reference}---`,
          'reference',
          `---${labels.design}---`,
          'design',
          `---${labels.operations}---`,
          'operations',
          `---${labels.migration}---`,
          'migration',
        ],
      },
      null,
      2
    )
  );

  writeFile(
    path.join(localeDir, 'reference', 'meta.json'),
    JSON.stringify(
      {
        title: labels.reference,
        defaultOpen: true,
        pages: [
          'global',
          'nodes',
          'groups',
          'routing',
          'dns',
          'endpoints',
          'tailscale',
          'subscription',
          'assets',
          'experimental',
          'api',
          'cli',
          'dialect',
          'mcp',
        ],
      },
      null,
      2
    )
  );

  writeFile(
    path.join(localeDir, 'design', 'meta.json'),
    JSON.stringify(
      {
        title: labels.design,
        defaultOpen: false,
        pages: [
          'overview',
          'datapath',
          'routing',
          'nfqueue',
          'control-plane',
          'dns',
          'dns-syslog',
          'outbound',
          'groups',
          'tailscale',
        ],
      },
      null,
      2
    )
  );

  writeFile(
    path.join(localeDir, 'operations', 'meta.json'),
    JSON.stringify(
      {
        title: labels.operations,
        defaultOpen: false,
        pages: ['dns-rollout', 'long-connections'],
      },
      null,
      2
    )
  );

  writeFile(
    path.join(localeDir, 'migration', 'meta.json'),
    JSON.stringify(
      {
        title: labels.migration,
        defaultOpen: false,
        pages: ['v010-beta21', 'v010-beta3', 'v010-beta1'],
      },
      null,
      2
    )
  );
}

function writeDocsIndexPages() {
  writeFile(
    path.join(outRoot, 'en', 'index.mdx'),
    `---
title: Introduction
description: Unified high-performance Rust proxy engine with Linux eBPF datapath, cross-platform TUN, and native sing-box JSON compatibility.
---

Welcome to the **honk-box** documentation.

\`honk-box\` is a unified Rust proxy engine combining a Linux **eBPF** transparent datapath (TC / cgroup / NFQUEUE 320), cross-platform **TUN** and proxy server inbounds (Windows, macOS, Linux, Android), and native **sing-box JSON** configuration compatibility.

## Where to Start

- [Quick Start](${BASE}/en/docs/how-to-start/) — Install, validate, and run your first configuration.
- [Configuration Guide](${BASE}/en/docs/configuration/) — Understand top-level JSON keys, multi-file merging, and runtime data layout.
- [Configuration Reference](${BASE}/en/docs/reference/global/) — Field-by-field reference for nodes, groups, routing, DNS, endpoints, and APIs.
- [Architecture & Design](${BASE}/en/docs/design/overview/) — Deep dive into the eBPF datapath, control plane, DNS engine, and outbound stack.
`
  );

  writeFile(
    path.join(outRoot, 'zh-cn', 'index.mdx'),
    `---
title: 简介
description: 高性能 Rust 统一代理引擎，支持 Linux eBPF 透明代理、跨平台 TUN 与原生 sing-box JSON 配置兼容。
---

欢迎阅读 **honk-box** 官方文档。

\`honk-box\` 是一款高性能 Rust 统一代理引擎，融合了 Linux **eBPF** 透明代理数据面（TC / cgroup / NFQUEUE 320）、跨平台 **TUN** 与代理入站（Windows / macOS / Linux / Android），以及原生 **sing-box JSON** 配置兼容。

## 从这里开始

- [快速开始](${BASE}/zh-cn/docs/how-to-start/) — 安装、校验并运行第一份配置。
- [配置指南](${BASE}/zh-cn/docs/configuration/) — 了解顶层 JSON 字段、多文件合并与运行时目录。
- [配置参考](${BASE}/zh-cn/docs/reference/global/) — 逐字段查阅节点、策略组、路由、DNS、端点与 API 参考。
- [架构与设计](${BASE}/zh-cn/docs/design/overview/) — 深入理解 eBPF 数据面、控制面、DNS 与出站协议栈。
`
  );

  writeFile(
    path.join(outRoot, 'zh-tw', 'index.mdx'),
    `---
title: 簡介
description: 高效能 Rust 統一代理引擎，支援 Linux eBPF 透明代理、跨平台 TUN 與原生 sing-box JSON 配置相容。
---

歡迎閱讀 **honk-box** 官方文件。

\`honk-box\` 是一款高效能 Rust 統一代理引擎，融合了 Linux **eBPF** 透明代理資料面（TC / cgroup / NFQUEUE 320）、跨平台 **TUN** 與代理入站（Windows / macOS / Linux / Android），以及原生 **sing-box JSON** 配置相容。

## 從這裡開始

- [快速開始](${BASE}/zh-tw/docs/how-to-start/) — 安裝、驗證並執行第一份配置。
- [配置指南](${BASE}/zh-tw/docs/configuration/) — 了解頂層 JSON 欄位、多檔合併與執行期目錄。
- [配置參考](${BASE}/zh-tw/docs/reference/global/) — 逐欄位查閱節點、策略組、路由、DNS、端點與 API 參考。
- [架構與設計](${BASE}/zh-tw/docs/design/overview/) — 深入理解 eBPF 資料面、控制面、DNS 與出站協議棧。
`
  );
}

function main() {
  cleanDir(outRoot);
  writeDocsIndexPages();

  const enFiles = walkMd(path.join(docRoot, 'en'));
  let count = 3;

  for (const locale of LOCALES) {
    const localeDir = path.join(outRoot, locale.key);
    writeMetaFiles(localeDir, locale.labels);

    for (const relPosix of enFiles) {
      const localPath = path.join(locale.srcDir, relPosix);
      const enPath = path.join(docRoot, 'en', relPosix);
      let srcPath = localPath;
      let extraNotice = '';

      if (!fs.existsSync(localPath)) {
        srcPath = enPath;
        extraNotice =
          locale.key === 'zh-cn'
            ? '<Callout type="info">本页暂仅提供英文版本。</Callout>'
            : '<Callout type="info">本頁暫僅提供英文版本。</Callout>';
      }

      const raw = fs.readFileSync(srcPath, 'utf8');
      const fallbackTitle = path.posix.basename(relPosix, '.md');
      const transformed = transformDoc(raw, fallbackTitle, relPosix, locale, extraNotice);
      const destPath = path.join(localeDir, relPosix.replace(/\.md$/, '.mdx'));
      writeFile(destPath, transformed);
      count++;
    }

    for (const [filename, slug] of Object.entries(MIGRATION_SLUG_MAP)) {
      const migPath = path.join(locale.migDir, filename);
      if (!fs.existsSync(migPath)) continue;
      const raw = fs.readFileSync(migPath, 'utf8');
      const extraNotice =
        locale.key === 'zh-tw'
          ? '<Callout type="info">遷移指南目前提供簡體中文版本。</Callout>'
          : '';
      const transformed = transformDoc(
        raw,
        filename.replace(/\.md$/, ''),
        `migration/${slug}.md`,
        locale,
        extraNotice
      );
      writeFile(path.join(localeDir, 'migration', `${slug}.mdx`), transformed);
      count++;
    }
  }

  console.log(`Synced ${count} documentation pages into ${path.relative(repoRoot, outRoot)}`);
}

main();
