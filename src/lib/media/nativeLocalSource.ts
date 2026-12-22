import { isLocalSourceKey } from '@/lib/server/serverBaseUrl';

const LOCAL_TRACK = /^local-track-[\da-f]+$/;

export function isNativeLocalSourceKey(serverKey: string): boolean {
  return isLocalSourceKey(serverKey);
}

/** Stable opaque locator; only the native library can turn it into a file path. */
export function nativeLocalTrackUrl(serverKey: string, trackId: string): string | null {
  return isNativeLocalSourceKey(serverKey) && LOCAL_TRACK.test(trackId)
    ? `psysonic-library-local://${serverKey}/${trackId}`
    : null;
}

export function isNativeLocalTrackUrl(url: string): boolean {
  return url.startsWith('psysonic-library-local://');
}
