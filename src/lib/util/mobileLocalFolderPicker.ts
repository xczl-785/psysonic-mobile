import { invoke } from '@tauri-apps/api/core';
import { IS_ANDROID } from '@/lib/util/platform';

interface LocalPickerBridge {
  chooseLocalRoot(): void;
}
declare global {
  interface Window {
    PsysonicLocalFolderPicker?: LocalPickerBridge;
    __psyLocalRootSelected?: (id: string, error?: string | null) => void;
  }
}

export async function chooseMobileMusicRoot(): Promise<string[]> {
  if (!IS_ANDROID) return invoke<string[]>('local_library_choose_root');
  const bridge = window.PsysonicLocalFolderPicker;
  if (!bridge) throw new Error('Local folder picker unavailable');
  if (window.__psyLocalRootSelected) throw new Error('Local folder picker already open');
  return new Promise((resolve, reject) => {
    window.__psyLocalRootSelected = (id, error) => {
      delete window.__psyLocalRootSelected;
      if (error) reject(new Error(error));
      else resolve(id ? [id] : []);
    };
    try {
      bridge.chooseLocalRoot();
    } catch (error) {
      delete window.__psyLocalRootSelected;
      reject(error);
    }
  });
}
