/** @type {import('next').NextConfig} */
const nextConfig = {
  images: {
    remotePatterns: [
      {
        protocol: process.env.NEXT_PUBLIC_MINIO_URL?.startsWith('https') ? 'https' : 'http',
        hostname: process.env.NEXT_PUBLIC_MINIO_URL?.replace(/^https?:\/\//, '').split(':')[0],
        pathname: '/chat-assets/**',
      },
    ],
  },
};

export default nextConfig;
