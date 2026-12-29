import { defineI18nUI } from 'fumadocs-ui/i18n';
import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { i18n } from '@/lib/i18n';

export const BASE_PATH = '/honk-box';

export const i18nUI = defineI18nUI(i18n, {
  en: {
    displayName: 'English',
  },
  'zh-cn': {
    displayName: '简体中文',
    search: '搜索文档',
    searchNoResult: '未找到相关结果',
    toc: '本页目录',
    tocNoHeadings: '无目录',
    lastUpdate: '最后更新于',
    chooseLanguage: '选择语言',
    nextPage: '下一页',
    previousPage: '上一页',
    chooseTheme: '切换主题',
    editOnGithub: '在 GitHub 上编辑',
  },
  'zh-tw': {
    displayName: '正體中文',
    search: '搜尋文件',
    searchNoResult: '找不到相關結果',
    toc: '本頁目錄',
    tocNoHeadings: '無目錄',
    lastUpdate: '最後更新於',
    chooseLanguage: '選擇語言',
    nextPage: '下一頁',
    previousPage: '上一頁',
    chooseTheme: '切換主題',
    editOnGithub: '在 GitHub 上編輯',
  },
});

export function baseOptions(locale: string): BaseLayoutProps {
  return {
    nav: {
      url: `/${locale}`,
      title: (
        <span className="inline-flex items-center gap-2 font-semibold tracking-tight">
          <img
            src={`${BASE_PATH}/honk-box-icon-512.png`}
            alt="honk-box"
            width={24}
            height={24}
            className="rounded-md"
          />
          <span>honk-box</span>
        </span>
      ),
    },
    githubUrl: 'https://github.com/atpd-project/honk-box',
    links: [
      {
        text: locale === 'zh-cn' ? '文档' : locale === 'zh-tw' ? '文件' : 'Docs',
        url: `/${locale}/docs`,
      },
      {
        text: locale === 'zh-cn' ? '配置参考' : locale === 'zh-tw' ? '配置參考' : 'Reference',
        url: `/${locale}/docs/reference/global`,
      },
    ],
  };
}
