import Link from 'next/link';
import { HomeLayout } from 'fumadocs-ui/layouts/home';
import { BASE_PATH, baseOptions } from '@/lib/layout.shared';
import { i18n } from '@/lib/i18n';

const PROTOCOLS = [
  'VLESS / Vision / REALITY',
  'VMess',
  'Trojan',
  'Shadowsocks / SS-2022',
  'Hysteria2',
  'TUIC v5',
  'Juicity',
  'AnyTLS',
  'ShadowTLS v3',
  'Snell v4/v5',
  'Mieru',
  'Naive',
  'WireGuard',
  'MASQUE',
  'Tailscale',
  'SOCKS5 / HTTP',
  'SSH',
];

const COPY: Record<
  string,
  {
    tagline: string;
    primaryCta: string;
    secondaryCta: string;
    protoTitle: string;
    cards: Array<{ title: string; body: string }>;
  }
> = {
  en: {
    tagline:
      'Unified high-performance Rust proxy engine — Linux eBPF transparent datapath, cross-platform TUN, and native sing-box JSON compatibility.',
    primaryCta: 'Quick Start',
    secondaryCta: 'Configuration Reference',
    protoTitle: '17 Modular Protocol Crates',
    cards: [
      {
        title: 'sing-box JSON Compatible',
        body: 'Accepts canonical honk JSON and native sing-box JSON, including -c / -C multi-file merging, .srs rule-sets, and remote subscription providers.',
      },
      {
        title: 'Linux eBPF + Cross-Platform TUN',
        body: 'Native TC/cgroup eBPF transparent interception on Linux (with NFQUEUE 320 UDP), plus Wintun/TUN and mixed/SOCKS/HTTP inbounds on Windows, macOS, Linux, and Android.',
      },
      {
        title: 'BoringSSL + Quinn QUIC Stack',
        body: '17 isolated protocol crates tracking upstream versions directly in honk-box version, powered by BoringSSL and Quinn QUIC with BBRv3 / Brutal.',
      },
      {
        title: 'Dual Control API & Observability',
        body: 'Ships Clash-compatible HTTP/WebSocket API (Zashboard ready) and Native API with SQLite state persistence, DNS syslog auditing, and MCP.',
      },
    ],
  },
  'zh-cn': {
    tagline:
      '高性能 Rust 统一代理引擎 — Linux eBPF 透明代理数据面、跨平台 TUN，原生兼容 sing-box JSON 配置。',
    primaryCta: '快速开始',
    secondaryCta: '配置参考',
    protoTitle: '17 个模块化协议 Crate',
    cards: [
      {
        title: '原生兼容 sing-box JSON',
        body: '同时支持规范 honk JSON 与原生 sing-box JSON 配置，支持 -c / -C 多文件合并、.srs 规则集与远程订阅。',
      },
      {
        title: 'Linux eBPF + 跨平台 TUN',
        body: 'Linux 原生 TC/cgroup eBPF 透明拦截（含 NFQUEUE 320 UDP），覆盖 Windows / macOS / Linux / Android 的 TUN 与 Mixed/SOCKS/HTTP 入站。',
      },
      {
        title: 'BoringSSL + Quinn QUIC 协议栈',
        body: '17 个独立协议 Crate 追踪上游版本号并在 honk-box version 中展示，底层采用 BoringSSL 与支持 BBRv3 / Brutal 的 Quinn QUIC。',
      },
      {
        title: '双控制面与可观测性',
        body: '同时提供 Clash 兼容 API（无缝对接 Zashboard）与 Native API，支持 SQLite 状态持久化、DNS Syslog 审计与 MCP 工具接口。',
      },
    ],
  },
  'zh-tw': {
    tagline:
      '高效能 Rust 統一代理引擎 — Linux eBPF 透明代理資料面、跨平台 TUN，原生相容 sing-box JSON 配置。',
    primaryCta: '快速開始',
    secondaryCta: '配置參考',
    protoTitle: '17 個模組化協議 Crate',
    cards: [
      {
        title: '原生相容 sing-box JSON',
        body: '同時支援規範 honk JSON 與原生 sing-box JSON 配置，支援 -c / -C 多檔合併、.srs 規則集與遠端訂閱。',
      },
      {
        title: 'Linux eBPF + 跨平台 TUN',
        body: 'Linux 原生 TC/cgroup eBPF 透明攔截（含 NFQUEUE 320 UDP），涵蓋 Windows / macOS / Linux / Android 的 TUN 與 Mixed/SOCKS/HTTP 入站。',
      },
      {
        title: 'BoringSSL + Quinn QUIC 協議棧',
        body: '17 個獨立協議 Crate 追蹤上游版本號並在 honk-box version 中呈現，底層採用 BoringSSL 與支援 BBRv3 / Brutal 的 Quinn QUIC。',
      },
      {
        title: '雙控制面與可觀測性',
        body: '同時提供 Clash 相容 API（無縫對接 Zashboard）與 Native API，支援 SQLite 狀態持久化、DNS Syslog 稽核與 MCP 工具介面。',
      },
    ],
  },
};

export function generateStaticParams() {
  return i18n.languages.map((lang) => ({ lang }));
}

export default async function HomePage({
  params,
}: {
  params: Promise<{ lang: string }>;
}) {
  const { lang } = await params;
  const t = COPY[lang] ?? COPY.en;

  return (
    <HomeLayout {...baseOptions(lang)}>
      <main className="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-12 px-6 py-14 sm:py-20">
        <section className="flex flex-col gap-7">
          <div className="flex flex-col items-center gap-5 text-center sm:flex-row sm:justify-between sm:text-left">
            <div className="flex max-w-2xl flex-col gap-4">
              <div className="flex items-center justify-center gap-3.5 sm:justify-start">
                <img
                  src={`${BASE_PATH}/honk-box-icon-512.png`}
                  alt="honk-box"
                  width={56}
                  height={56}
                  className="h-14 w-14 shrink-0"
                />
                <h1 className="text-4xl font-bold tracking-tight sm:text-5xl">honk-box</h1>
              </div>
              <p className="text-base leading-relaxed text-fd-muted-foreground sm:text-lg">
                {t.tagline}
              </p>
              <div className="flex flex-wrap justify-center gap-3 pt-1 sm:justify-start">
                <Link
                  href={`/${lang}/docs/how-to-start`}
                  className="inline-flex items-center rounded-lg bg-fd-primary px-5 py-2.5 text-sm font-medium text-fd-primary-foreground transition-opacity hover:opacity-90"
                >
                  {t.primaryCta}
                </Link>
                <Link
                  href={`/${lang}/docs/configuration`}
                  className="inline-flex items-center rounded-lg border border-fd-border bg-fd-card px-5 py-2.5 text-sm font-medium text-fd-foreground transition-colors hover:bg-fd-accent"
                >
                  {t.secondaryCta}
                </Link>
              </div>
            </div>
            <img
              src={`${BASE_PATH}/honk-box-badge.png`}
              alt="honk-box badge"
              width={112}
              height={112}
              className="hidden h-28 w-28 shrink-0 sm:block"
            />
          </div>
          <img
            src={`${BASE_PATH}/honk-box-banner.jpg`}
            alt="honk-box banner"
            width={1600}
            height={900}
            className="w-full rounded-2xl border border-fd-border shadow-lg"
          />
        </section>

        <section className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          {t.cards.map((card) => (
            <div
              key={card.title}
              className="rounded-xl border border-fd-border bg-fd-card p-5 text-left"
            >
              <h2 className="mb-2 text-base font-semibold">{card.title}</h2>
              <p className="text-sm leading-relaxed text-fd-muted-foreground">{card.body}</p>
            </div>
          ))}
        </section>

        <section className="flex flex-col gap-3">
          <h2 className="text-lg font-semibold tracking-tight">{t.protoTitle}</h2>
          <div className="flex flex-wrap gap-2">
            {PROTOCOLS.map((proto) => (
              <span
                key={proto}
                className="rounded-md border border-fd-border bg-fd-card px-2.5 py-1 font-mono text-xs text-fd-foreground"
              >
                {proto}
              </span>
            ))}
          </div>
        </section>
      </main>
    </HomeLayout>
  );
}
