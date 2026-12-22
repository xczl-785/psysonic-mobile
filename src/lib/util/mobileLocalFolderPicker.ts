import { invoke } from '@tauri-apps/api/core';
import { IS_ANDROID } from '@/lib/util/platform';

interface LocalPickerBridge {
  chooseLocalRoot(): void;
}
declare global {
  interface Window {
    PsysonicLocalFolderPicker?: LocalPickerBridge;
    __psyLocalRootSelected?: (id: string) => void;
  }
}

export async function chooseMobileMusicRoot(): Promise<string[]> {
  if (!IS_ANDROID) return invoke<string[]>('local_library_choose_root');
  const bridge = window.PsysonicLocalFolderPicker;
  if (!bridge) throw new Error('Local folder picker unavailable');
  return new Promise(resolve => {
    window.__psyLocalRootSelected = id => {
      delete window.__psyLocalRootSelected;
      resolve(id ? [id] : []);
    };
    bridge.chooseLocalRoot();
  });
}
