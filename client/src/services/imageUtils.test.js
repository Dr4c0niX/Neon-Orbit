import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { getImageUrl } from './imageUtils';

describe('getImageUrl', () => {
  const MINIO_URL = 'http://localhost:9000';

  beforeEach(() => {
    vi.stubEnv('NEXT_PUBLIC_MINIO_URL', MINIO_URL);
  });

  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it('returns MinIO URL when path starts with /chat-assets', () => {
    const path = '/chat-assets/avatar.png';
    expect(getImageUrl(path)).toBe(`${MINIO_URL}/chat-assets/avatar.png`);
  });

  it('returns MinIO URL for nested chat-assets paths', () => {
    const path = '/chat-assets/uploads/images/photo.jpg';
    expect(getImageUrl(path)).toBe(`${MINIO_URL}/chat-assets/uploads/images/photo.jpg`);
  });

  it('returns path unchanged when it does not start with /chat-assets', () => {
    const path = 'https://example.com/image.png';
    expect(getImageUrl(path)).toBe('https://example.com/image.png');
  });

  it('returns path unchanged for relative paths not starting with /chat-assets', () => {
    const path = '/other/path/image.png';
    expect(getImageUrl(path)).toBe('/other/path/image.png');
  });

  it('returns path unchanged when chat-assets is not at the start', () => {
    const path = '/uploads/chat-assets/image.png';
    expect(getImageUrl(path)).toBe('/uploads/chat-assets/image.png');
  });
});