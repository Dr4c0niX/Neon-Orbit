import { describe, it, expect, vi, beforeEach } from 'vitest';
import axios from 'axios';

vi.mock('axios', () => {
  const mockAxios = {
    create: vi.fn(() => mockAxios),
    interceptors: {
      request: { use: vi.fn() },
    },
    get: vi.fn(),
    post: vi.fn(),
    put: vi.fn(),
    patch: vi.fn(),
    delete: vi.fn(),
  };
  return { default: mockAxios };
});

describe('API Service - Extended', () => {
  let channelsApi, membersApi, linksApi, serversApi, authApi;

  beforeEach(async () => {
    vi.clearAllMocks();
    const mod = await import('./api');
    channelsApi = mod.channelsApi;
    membersApi = mod.membersApi;
    linksApi = mod.linksApi;
    serversApi = mod.serversApi;
    authApi = mod.authApi;
  });

  describe('channelsApi', () => {
    it('list calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: [{ id: 'c1' }] });
      const result = await channelsApi.list('s1');
      expect(axios.get).toHaveBeenCalledWith('/servers/s1/channels');
    });

    it('create calls correct endpoint', async () => {
      axios.post.mockResolvedValue({ data: { id: 'c1' } });
      await channelsApi.create('s1', 'general');
      expect(axios.post).toHaveBeenCalledWith('/servers/s1/channels', { name: 'general' });
    });

    it('update calls correct endpoint', async () => {
      axios.put.mockResolvedValue({ data: { id: 'c1' } });
      await channelsApi.update('c1', 'new-name');
      expect(axios.put).toHaveBeenCalledWith('/channels/c1', { name: 'new-name' });
    });

    it('delete calls correct endpoint', async () => {
      axios.delete.mockResolvedValue({});
      await channelsApi.delete('c1');
      expect(axios.delete).toHaveBeenCalledWith('/channels/c1');
    });

    it('getMessages calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: { messages: [] } });
      await channelsApi.getMessages('c1', { limit: 50 });
      expect(axios.get).toHaveBeenCalledWith(expect.stringContaining('/channels/c1/messages'));
    });

    it('getMessages passes before parameter', async () => {
      axios.get.mockResolvedValue({ data: { messages: [] } });
      await channelsApi.getMessages('c1', { limit: 50, before: '2024-01-01' });
      expect(axios.get).toHaveBeenCalledWith(expect.stringContaining('before=2024-01-01'));
    });
  });

  describe('membersApi', () => {
    it('list calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: { members: [] } });
      await membersApi.list('s1');
      expect(axios.get).toHaveBeenCalledWith('/servers/s1/members');
    });

    it('updateRole calls correct endpoint', async () => {
      axios.put.mockResolvedValue({ data: {} });
      await membersApi.updateRole('s1', 'u1', 1);
      expect(axios.put).toHaveBeenCalledWith('/servers/s1/members/u1', { role: 1 });
    });

    it('kick calls correct endpoint', async () => {
      axios.delete.mockResolvedValue({ data: {} });
      await membersApi.kick('s1', 'u1');
      expect(axios.delete).toHaveBeenCalledWith('/servers/s1/members/u1');
    });

    it('leave calls correct endpoint', async () => {
      axios.delete.mockResolvedValue({ data: {} });
      await membersApi.leave('s1');
      expect(axios.delete).toHaveBeenCalledWith('/servers/s1/leave');
    });

    it('transferOwnership calls correct endpoint', async () => {
      axios.post.mockResolvedValue({ data: {} });
      await membersApi.transferOwnership('s1', 'u2');
      expect(axios.post).toHaveBeenCalledWith('/servers/s1/transfer', { new_owner_id: 'u2' });
    });
  });

  describe('linksApi', () => {
    it('create calls correct endpoint', async () => {
      axios.post.mockResolvedValue({ data: { link: { id: 'l1' } } });
      await linksApi.create('s1');
      expect(axios.post).toHaveBeenCalledWith('/servers/s1/links');
    });

    it('list calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: [] });
      await linksApi.list('s1');
      expect(axios.get).toHaveBeenCalledWith('/servers/s1/links');
    });

    it('getCode calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: { code: 'ABC' } });
      const code = await linksApi.getCode('l1');
      expect(axios.get).toHaveBeenCalledWith('/links/l1/code');
      expect(code).toBe('ABC');
    });

    it('delete calls correct endpoint', async () => {
      axios.delete.mockResolvedValue({});
      await linksApi.delete('l1');
      expect(axios.delete).toHaveBeenCalledWith('/links/l1');
    });

    it('regenerate calls correct endpoint', async () => {
      axios.patch.mockResolvedValue({ data: { link: { id: 'l1', code: 'NEW' } } });
      const result = await linksApi.regenerate('l1');
      expect(axios.patch).toHaveBeenCalledWith('/links/l1');
    });

    it('joinWithCode calls correct endpoint', async () => {
      axios.post.mockResolvedValue({ data: { server_id: 's1' } });
      await linksApi.joinWithCode('ABC123');
      expect(axios.post).toHaveBeenCalledWith('/links/join', { code: 'ABC123' });
    });
  });

  describe('serversApi', () => {
    it('get calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: { id: 's1' } });
      await serversApi.get('s1');
      expect(axios.get).toHaveBeenCalledWith('/servers/s1');
    });

    it('list calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: { servers: [] } });
      await serversApi.list();
      expect(axios.get).toHaveBeenCalledWith('/servers');
    });

    it('delete calls correct endpoint', async () => {
      axios.delete.mockResolvedValue({});
      await serversApi.delete('s1');
      expect(axios.delete).toHaveBeenCalledWith('/servers/s1');
    });

    it('update with name calls put', async () => {
      axios.put.mockResolvedValue({});
      await serversApi.update('s1', { name: 'NewName' });
      expect(axios.put).toHaveBeenCalledWith('/servers/s1', { name: 'NewName' });
    });
  });

  describe('authApi', () => {
    it('login calls correct endpoint', async () => {
      axios.post.mockResolvedValue({ data: { token: 'tok' } });
      await authApi.login({ email: 'a@b.com', password: 'p' });
      expect(axios.post).toHaveBeenCalledWith('/auth/login', { email: 'a@b.com', password: 'p' });
    });

    it('me calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: { id: 'u1' } });
      await authApi.me();
      expect(axios.get).toHaveBeenCalledWith('/me');
    });

    it('logout calls correct endpoint', async () => {
      axios.post.mockResolvedValue({});
      await authApi.logout();
      expect(axios.post).toHaveBeenCalledWith('/auth/logout');
    });

    it('getUserProfile calls correct endpoint', async () => {
      axios.get.mockResolvedValue({ data: { id: 'u1' } });
      await authApi.getUserProfile('u1');
      expect(axios.get).toHaveBeenCalledWith('/users/u1');
    });

    it('updateProfile calls correct endpoint', async () => {
      axios.patch.mockResolvedValue({ data: {} });
      await authApi.updateProfile({ username: 'new' });
      expect(axios.patch).toHaveBeenCalledWith('/users/profile', { username: 'new' });
    });

    it('updateAvatar calls correct endpoint', async () => {
      axios.post.mockResolvedValue({ data: {} });
      const file = new File([''], 'avatar.png');
      await authApi.updateAvatar(file);
      expect(axios.post).toHaveBeenCalledWith('/users/avatar', expect.any(FormData));
    });

    it('register calls correct endpoint', async () => {
      axios.post.mockResolvedValue({ data: {} });
      await authApi.register({ email: 'a@b.com', username: 'user', password: 'pass' });
      expect(axios.post).toHaveBeenCalledWith('/auth/signup', expect.any(FormData));
    });
  });
});
