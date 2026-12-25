import './global.css';
import type { ReactNode } from 'react';
import type { Metadata } from 'next';
import { BASE_PATH } from '@/lib/layout.shared';

export const metadata: Metadata = {
  title: {
    template: '%s · honk-box',
    default: 'honk-box',
  },
  description:
    'Unified high-performance Rust proxy engine with Linux eBPF datapath, cross-platform TUN, and native sing-box JSON compatibility.',
  icons: {
    icon: [
      { url: `${BASE_PATH}/favicon.ico` },
      { url: `${BASE_PATH}/favicon-32x32.png`, sizes: '32x32', type: 'image/png' },
      { url: `${BASE_PATH}/favicon-16x16.png`, sizes: '16x16', type: 'image/png' },
    ],
    apple: [{ url: `${BASE_PATH}/apple-touch-icon.png`, sizes: '180x180', type: 'image/png' }],
  },
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return children;
}
