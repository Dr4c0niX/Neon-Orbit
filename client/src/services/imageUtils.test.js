import { describe, it, expect, vi, beforeEach } from 'vitest';
import { getImageUrl } from './imageUtils';

describe('getImageUrl', () => {
  beforeEach(() => {
    vi.stubEnv('NEXT_PUBLIC_MINIO_URL', 'http://localhost:9000');
  });

  it('returns MinIO URL for chat-assets paths', () => {
    const result = getImageUrl('/chat-assets/user_avatar/test.png');
    expect(result).toBe('http://localhost:9000/chat-assets/user_avatar/test.png');
  });

  it('returns path as-is for non chat-assets paths', () => {
    const result = getImageUrl('https://example.com/image.png');
    expect(result).toBe('https://example.com/image.png');
  });

  it('handles /chat-assets at start of path', () => {
    const result = getImageUrl('/chat-assets/server_avatar/icon.jpg');
    expect(result).toContain('/chat-assets/server_avatar/icon.jpg');
  });
});
