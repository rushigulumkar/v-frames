import type { NextConfig } from "next";

const server = "http://127.0.0.1:3013";

const nextConfig: NextConfig = {
  devIndicators: false,
  turbopack: { root: import.meta.dirname },
  cacheComponents: true,
  partialPrefetching: true,
  // Thumbnails already have the right size, so Next.js needs no picture library.
  images: { unoptimized: true },
  // Live events must arrive one by one, not in compressed blocks.
  compress: false,
  // Making a voiceover or studying a long video can take minutes.
  experimental: { proxyTimeout: 15 * 60 * 1000 },
  // No other website may show v-frames inside its own page and catch the clicks.
  async headers() {
    return [
      {
        source: "/:path*",
        headers: [
          { key: "Content-Security-Policy", value: "frame-ancestors 'none'" },
          { key: "X-Frame-Options", value: "DENY" },
          { key: "X-Content-Type-Options", value: "nosniff" },
        ],
      },
    ];
  },
  async rewrites() {
    return [{ source: "/api/:path*", destination: `${server}/api/:path*` }];
  },
};

export default nextConfig;
