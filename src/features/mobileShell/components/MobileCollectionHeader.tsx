import type { ReactNode } from 'react';
import { Play, Shuffle } from 'lucide-react';
import { useTranslation } from 'react-i18next';

interface Props {
  title: ReactNode;
  cover?: ReactNode;
  coverClassName?: string;
  detail?: ReactNode;
  meta?: ReactNode;
}

/** A presentation-only collection hero; callers retain their owned data/actions. */
export default function MobileCollectionHeader({ title, cover, coverClassName, detail, meta }: Props) {
  return (
    <div className="mobile-album__hero mobile-collection-header">
      {cover && <div className={`mobile-album__cover mobile-collection-header__cover ${coverClassName ?? ''}`}>{cover}</div>}
      <div className="mobile-collection-header__info">
        <h1 className="mobile-album__title">{title}</h1>
        {detail}
        {meta && <div className="mobile-album__meta">{meta}</div>}
      </div>
    </div>
  );
}

/** Use the same play/shuffle rail without changing queue ownership or selection. */
export function MobileCollectionActions({ onPlay, onShuffle, disabled = false, playLabel }: {
  onPlay: () => void; onShuffle?: () => void; disabled?: boolean; playLabel?: string;
}) {
  const { t } = useTranslation();
  return (
    <div className="mobile-album__buttons mobile-collection-actions">
      <button type="button" className="mobile-album__btn mobile-album__btn--primary"
        disabled={disabled} onClick={onPlay}>
        <Play size={18} fill="currentColor" aria-hidden="true" />
        {playLabel ?? t('albumDetail.playAll')}
      </button>
      {onShuffle && <button type="button" className="mobile-album__btn"
        disabled={disabled} onClick={onShuffle}>
        <Shuffle size={19} aria-hidden="true" />{t('albumDetail.shuffle')}
      </button>}
    </div>
  );
}
