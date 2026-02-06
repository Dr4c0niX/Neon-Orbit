import { describe, it, expect, vi, beforeEach } from 'vitest';
import axios from 'axios';

vi.mock('axios', () => {
  const interceptors = {
    request: { use: vi.fn() },
    response: { use: vi.fn() },
  };
  const instance = {
    get: vi.fn(),
    post: vi.fn(),
    interceptors,
  };
  return {
    default: {
      create: vi.fn(() => instance),
    },
  };
});

let authApi, serversApi, api;

beforeEach(async () => {
  vi.resetModules();
  // Re-import pour que chaque test ait un module frais
  const mod = await import('./api');
  authApi = mod.authApi;
  serversApi = mod.serversApi;
  api = axios.create();
  // Reset les mocks de l'instance pour éviter l'accumulation des calls
  api.get.mockReset();
  api.post.mockReset();
});

describe('axios interceptor', () => {
  it('registers a request interceptor', () => {
    expect(api.interceptors.request.use).toHaveBeenCalled();
  });

  it('interceptor adds Authorization header when token exists', () => {
    const interceptorFn = api.interceptors.request.use.mock.calls[0][0];
    vi.spyOn(Storage.prototype, 'getItem').mockReturnValue('my-token');

    const config = { headers: {} };
    const result = interceptorFn(config);

    expect(result.headers.Authorization).toBe('Bearer my-token');
    Storage.prototype.getItem.mockRestore();
  });

  it('interceptor does not add Authorization header when no token', () => {
    const interceptorFn = api.interceptors.request.use.mock.calls[0][0];
    vi.spyOn(Storage.prototype, 'getItem').mockReturnValue(null);

    const config = { headers: {} };
    const result = interceptorFn(config);

    expect(result.headers.Authorization).toBeUndefined();
    Storage.prototype.getItem.mockRestore();
  });
});

describe('authApi', () => {
  describe('register', () => {
    it('sends a POST with FormData containing username, email and password', async () => {
      api.post.mockResolvedValue({ data: { id: 1 } });

      const payload = { username: 'user1', email: 'a@b.com', password: 'pass' };
      const result = await authApi.register(payload);

      expect(api.post).toHaveBeenCalledWith('/auth/signup', expect.any(FormData));
      expect(result).toEqual({ id: 1 });
    });

    it('appends file to FormData when avatar_url is provided', async () => {
      api.post.mockResolvedValue({ data: { id: 1 } });
      const fakeFile = new File(['avatar'], 'avatar.png', { type: 'image/png' });

      await authApi.register({
        username: 'user1',
        email: 'a@b.com',
        password: 'pass',
        avatar_url: fakeFile,
      });

      const formData = api.post.mock.calls[0][1];
      expect(formData.has('file')).toBe(true);
      expect(formData.get('username')).toBe('user1');
    });

    it('does not append file when avatar_url is not provided', async () => {
      api.post.mockResolvedValue({ data: { id: 1 } });

      await authApi.register({
        username: 'user1',
        email: 'a@b.com',
        password: 'pass',
      });

      const formData = api.post.mock.calls[0][1];
      expect(formData.has('file')).toBe(false);
    });
  });

  describe('login', () => {
    it('sends credentials and returns data', async () => {
      api.post.mockResolvedValue({ data: { token: 'jwt-token' } });

      const result = await authApi.login({ email: 'a@b.com', password: 'pass' });

      expect(api.post).toHaveBeenCalledWith('/auth/login', { email: 'a@b.com', password: 'pass' });
      expect(result).toEqual({ token: 'jwt-token' });
    });
  });

  describe('me', () => {
    it('sends GET to /me and returns user data', async () => {
      api.get.mockResolvedValue({ data: { id: 1, username: 'user1' } });

      const result = await authApi.me();

      expect(api.get).toHaveBeenCalledWith('/me');
      expect(result).toEqual({ id: 1, username: 'user1' });
    });
  });

  describe('logout', () => {
    it('sends POST to /auth/logout', async () => {
      api.post.mockResolvedValue({});

      await authApi.logout();

      expect(api.post).toHaveBeenCalledWith('/auth/logout');
    });
  });
});

describe('serversApi', () => {
  describe('create', () => {
    it('sends FormData with server name', async () => {
      api.post.mockResolvedValue({ data: { id: 1, name: 'My Server' } });

      const result = await serversApi.create({ name: 'My Server' });

      expect(api.post).toHaveBeenCalledWith('/servers', expect.any(FormData));
      expect(result).toEqual({ id: 1, name: 'My Server' });
    });

    it('appends file when icon is provided', async () => {
      api.post.mockResolvedValue({ data: { id: 1 } });
      const fakeFile = new File(['icon'], 'icon.png', { type: 'image/png' });

      await serversApi.create({ name: 'Server', icon: fakeFile });

      const formData = api.post.mock.calls[0][1];
      expect(formData.has('file')).toBe(true);
      expect(formData.get('name')).toBe('Server');
    });

    it('does not append file when icon is not provided', async () => {
      api.post.mockResolvedValue({ data: { id: 1 } });

      await serversApi.create({ name: 'Server' });

      const formData = api.post.mock.calls[0][1];
      expect(formData.has('file')).toBe(false);
    });
  });

  describe('list', () => {
    it('returns servers array from response', async () => {
      const servers = [{ id: 1, name: 'S1' }, { id: 2, name: 'S2' }];
      api.get.mockResolvedValue({ data: { servers } });

      const result = await serversApi.list();

      expect(api.get).toHaveBeenCalledWith('/servers');
      expect(result).toEqual(servers);
    });
  });
});