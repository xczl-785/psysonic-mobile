import { useLocation, useNavigate } from 'react-router';
import { useTranslation } from 'react-i18next';
import { Search, Shuffle, TrendingUp } from 'lucide-react';
import { requestOpenSearch } from '@/lib/dom/openSearch';
import { useAuthStore } from '@/store/authStore';
import { useOfflineBrowseActive } from '@/features/offline';
import type { ConnectionStatus } from '@/lib/hooks/useConnectionStatus';
import MobileHeaderActions from '@/features/mobileShell/components/MobileHeaderActions';
import MobileBackButton from '@/features/mobileShell/components/MobileBackButton';
import MobilePullToRefresh from '@/features/mobileShell/components/MobilePullToRefresh';
import { useShellLayout } from '@/features/mobileShell/hooks/useShellLayout';
import { hasOwnMobileHeader, isMobileTabRoot } from '@/features/mobileShell/utils/mobileTabs';
import { isTouchSidebarRoot } from '@/features/mobileShell/utils/sidebarRoutes';

interface Props {
  serverName: string;
  connStatus: ConnectionStatus;
  isLan: boolean;
}

function MainstageHeader() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const randomNavMode = useAuthStore(s => s.randomNavMode);
  // Mix and Most Played come from the server; offline the Mainstage shows only what is on the device.
  const offline = useOfflineBrowseActive();
  const mixHub = randomNavMode === 'hub';
  const mixRoute = mixHub ? '/random' : '/random/mix';

  return (
    <header className="mobile-mainstage-header">
      <MobilePullToRefresh />
      <h1 className="mobile-large-title">{t('sidebar.mainstage')}</h1>
      {!offline && (
        <div className="mobile-quick-cards">
          <button type="button" className="mobile-quick-card" onClick={() => navigate(mixRoute)}>
            <span className="mobile-quick-card__icon"><Shuffle size={20} aria-hidden="true" /></span>
            <span>{t(mixHub ? 'sidebar.randomPicker' : 'sidebar.randomMix')}</span>
          </button>
          <button type="button" className="mobile-quick-card" onClick={() => navigate('/most-played')}>
            <span className="mobile-quick-card__icon"><TrendingUp size={20} aria-hidden="true" /></span>
            <span>{t('sidebar.mostPlayed')}</span>
          </button>
        </div>
      )}
    </header>
  );
}

/** Phone-wide search and source/settings entry. Outside page scrollers. */
export function MobileGlobalHeader(props: Props) {
  const { t } = useTranslation();
  return (
    <header className="mobile-global-header">
      <button type="button" className="mobile-search-field mobile-global-header__search" onClick={() => requestOpenSearch()}>
        <Search size={18} aria-hidden="true" />
        <span>{t('search.title')}</span>
      </button>
      <MobileHeaderActions {...props} />
    </header>
  );
}

/** Route-dependent top of the scroll area: Mainstage content and sub-page back bar. */
export default function MobileTopBar() {
  const { pathname } = useLocation();
  // Tablets: a page the sidebar opens is a top level and needs no back bar.
  const sidebarRoot = useShellLayout() !== 'narrow' && isTouchSidebarRoot(pathname);
  if (pathname === '/' || pathname === '/mainstage') return <MainstageHeader />;
  if (sidebarRoot || isMobileTabRoot(pathname) || hasOwnMobileHeader(pathname)) return null;
  return (
    <div className="mobile-back-bar">
      <MobileBackButton />
    </div>
  );
}
