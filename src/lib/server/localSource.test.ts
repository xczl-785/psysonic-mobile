import { describe, expect, it } from 'vitest';
import type { ServerProfile } from '@/store/authStoreTypes';
import { serverIndexKeyForProfile, serverProfileBaseUrl } from './serverBaseUrl';
import { serverAddressEndpoints } from './serverAddress';

const local = {
  id: 'local-00112233-4455-4677-a899-aabbccddeeff',
  kind: 'local',
  name: 'Local Library',
  url: '',
  username: '',
  password: '',
} as const satisfies ServerProfile;

describe('local source identity', () => {
  it('derives the durable index key without using a server address', () => {
    expect(serverIndexKeyForProfile(local)).toBe(local.id);
  });

  it('ignores endpoint-shaped data on the local profile', () => {
    const imported = { ...local, url: 'https://example.invalid', alternateUrl: 'http://localhost' };
    expect(serverProfileBaseUrl(imported)).toBe('');
    expect(serverAddressEndpoints(imported)).toEqual([]);
  });

  it('does not reinterpret an existing Subsonic profile by its id', () => {
    const remote: ServerProfile = { ...local, kind: undefined, url: 'https://music.example.invalid/' };
    expect(serverIndexKeyForProfile(remote)).toBe('music.example.invalid');
    expect(serverAddressEndpoints(remote)).toHaveLength(1);
  });
});
