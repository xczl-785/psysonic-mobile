import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Check, Maximize2, Palette } from 'lucide-react';
import { useThemeScheduler } from '@/store/useThemeScheduler';
import { useThemeStore } from '@/store/themeStore';
import { FIXED_THEMES } from '@/lib/themes/fixedThemes';
import { MobileThemePreview } from '@/features/mobileShell';
import { SettingsGroup } from './SettingsGroup';
import { SettingsToggle } from './SettingsToggle';

const ids = ['netease-light', 'netease-dark'];
const variants = FIXED_THEMES.filter(t => ids.includes(t.id));

export default function MobileNetEaseThemePicker() {
  const { t } = useTranslation();
  const active = useThemeScheduler();
  const state = useThemeStore();
  const [preview, setPreview] = useState<string | null>(null);
  const automatic = state.enableThemeScheduler && state.schedulerMode === 'system'
    && state.themeDay === 'netease-light' && state.themeNight === 'netease-dark';
  const selected = variants.find(v => v.id === preview);
  return (
    <div className="settings-card mobile-netease-picker">
      <SettingsGroup icon={<Palette size={16} />} title={t('settings.tabThemes')}>
        <SettingsToggle label={t('settings.themeSchedulerModeSystem')} checked={automatic} onChange={enabled => {
          if (enabled) {
            state.setFollowDesktopTheme(false);
            state.setThemeDay('netease-light');
            state.setThemeNight('netease-dark');
            state.setSchedulerMode('system');
            state.setEnableThemeScheduler(true);
          } else {
            state.setTheme(active);
            state.setEnableThemeScheduler(false);
          }
        }} />
        <div className="mobile-netease-picker__grid">
          {variants.map(v => (
            <div className="mobile-netease-picker__choice" key={v.id}>
              <button className="mobile-netease-picker__card" type="button" aria-pressed={active === v.id} onClick={() => {
                state.setFollowDesktopTheme(false);
                state.setEnableThemeScheduler(false);
                state.setTheme(v.id);
              }}>
                <span className="mobile-netease-picker__sample" style={{background: v.bg, color: v.accent}}>
                  <span style={{background: v.card}} />
                  <span style={{background: v.card}} />
                  <span style={{background: v.accent}} />
                  {active === v.id && <Check size={18} />}
                </span>
                {v.label}
              </button>
              <button type="button" className="mobile-netease-picker__preview" aria-label={v.label + ' · ' + t('visualizer.settings.preview')} onClick={() => setPreview(v.id)}><Maximize2 size={16} /></button>
            </div>
          ))}
        </div>
      </SettingsGroup>
      {selected && <MobileThemePreview alt={selected.label} palette={selected} onClose={() => setPreview(null)} />}
    </div>
  );
}
