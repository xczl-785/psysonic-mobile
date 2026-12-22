import { describe, expect, it } from 'vitest';
import { nativeLocalTrackUrl } from './nativeLocalSource';

describe('native local source location', () => {
  it('keeps an index identity rather than caching an original path', () => {
    expect(nativeLocalTrackUrl('local-537dcc45-e1f9-4f3f-b00a-1fe8a7386a2f', 'local-track-18a5'))
      .toBe('psysonic-library-local://local-537dcc45-e1f9-4f3f-b00a-1fe8a7386a2f/local-track-18a5');
  });
  it('does not reinterpret real servers or let track IDs encode a path', () => {
    expect(nativeLocalTrackUrl('https://server.test', 'local-track-18a5')).toBeNull();
    expect(nativeLocalTrackUrl('local-537dcc45-e1f9-4f3f-b00a-1fe8a7386a2f', '../../../../secret')).toBeNull();
  });
});
