import { BASE_PATH } from '@/lib/layout.shared';

export default function RootRedirectPage() {
  const redirectScript = `
    (function () {
      var lang = (navigator.language || 'en').toLowerCase();
      var target = '${BASE_PATH}/en/';
      if (lang.indexOf('zh-tw') === 0 || lang.indexOf('zh-hk') === 0 || lang.indexOf('zh-hant') === 0) {
        target = '${BASE_PATH}/zh-tw/';
      } else if (lang.indexOf('zh') === 0) {
        target = '${BASE_PATH}/zh-cn/';
      }
      window.location.replace(target);
    })();
  `;

  return (
    <html lang="en">
      <head>
        <meta httpEquiv="refresh" content={`0;url=${BASE_PATH}/en/`} />
        <script dangerouslySetInnerHTML={{ __html: redirectScript }} />
      </head>
      <body className="flex min-h-screen items-center justify-center bg-fd-background text-fd-foreground">
        <a href={`${BASE_PATH}/en/`} className="underline">
          Redirecting to honk-box documentation...
        </a>
      </body>
    </html>
  );
}
