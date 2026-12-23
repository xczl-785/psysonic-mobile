import { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { useTranslation } from 'react-i18next';
import { X } from 'lucide-react';

interface Props {
  src?: string;
  palette?: { bg: string; card: string; accent: string };
  alt: string;
  onClose: () => void;
}

/**
 * Full-screen theme preview for the touch shell. Theme screenshots are wide desktop shots and
 * the app stays upright, so a wide shot is turned on its side to fill the screen; turning the
 * phone then shows it the right way up. A tap anywhere closes it.
 */
export default function MobileThemePreview({ src, palette, alt, onClose }: Props) {
  const { t } = useTranslation();
  const [dimensions, setDimensions] = useState({ width: 0, height: 0 });
  const [portrait, setPortrait] = useState(() => window.innerHeight > window.innerWidth);
  const wide = dimensions.width > dimensions.height && portrait;
  useEffect(() => {
    const resize = () => setPortrait(window.innerHeight > window.innerWidth);
    window.addEventListener('resize', resize);
    return () => window.removeEventListener('resize', resize);
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape') onClose(); };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  return createPortal(
    <div className="mobile-theme-preview" onClick={onClose} role="dialog" aria-modal="true" aria-label={alt}>
      {palette ? (
        <div className="mobile-theme-preview__palette" style={{background: palette.bg, color: palette.accent}} aria-label={alt}>
          <span className="mobile-theme-preview__palette-head">{alt}</span>
          <div className="mobile-theme-preview__palette-cover" style={{background: palette.card}} />
          <div className="mobile-theme-preview__palette-list">
            {[0, 1, 2].map(row => <div key={row} style={{background: palette.card}}><span style={{background: palette.accent}} /><i /></div>)}
          </div>
          <div className="mobile-theme-preview__palette-bar" style={{background: palette.card}}><span style={{background: palette.accent}} /></div>
        </div>
      ) : <img
        className={`mobile-theme-preview__img${wide ? ' mobile-theme-preview__img--turned' : ''}`}
        src={src}
        alt={alt}
        onLoad={e => {
          const img = e.currentTarget;
          setDimensions({ width: img.naturalWidth, height: img.naturalHeight });
        }}
      />}
      <button type="button" className="mobile-theme-preview__close" onClick={e => { e.stopPropagation(); onClose(); }} aria-label={t('common.close')}>
        <X size={22} />
      </button>
    </div>,
    document.body,
  );
}
