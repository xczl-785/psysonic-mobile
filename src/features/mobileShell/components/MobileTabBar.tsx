import { useAuthStore } from '@/store/authStore';
import { useLocation, useNavigate } from 'react-router';
import { useTranslation } from 'react-i18next';
import { Disc3, Library, ListMusic, Orbit as OrbitIcon } from 'lucide-react';
import { APP_MAIN_SCROLL_VIEWPORT_ID } from '@/constants/appScroll';
import { MOBILE_TAB_ROOTS, type MobileTabId } from '@/features/mobileShell/utils/mobileTabs';
import { useMobileActiveTab, useRecordMobileTab } from '@/features/mobileShell/hooks/useMobileActiveTab';
import { useSidebarStore } from '@/features/sidebar';
import { useOrbitPendingApprovalCount, useOrbitStore } from '@/features/orbit';
import { forgetSearchReturn } from '@/features/mobileShell/utils/searchReturn';

const TABS: ReadonlyArray<{ id: MobileTabId; icon: typeof Disc3; labelKey: string }> = [
  { id: 'library', icon: Library, labelKey: 'sidebar.library' },
  { id: 'mainstage', icon: Disc3, labelKey: 'sidebar.mainstage' },
  { id: 'playlists', icon: ListMusic, labelKey: 'sidebar.playlists' },
  { id: 'orbit', icon: OrbitIcon, labelKey: 'orbit.triggerLabel' },
];

/** Fixed, full-width tab row; search belongs to the global top bar. */
export default function MobileTabBar() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { pathname } = useLocation();
  useRecordMobileTab();
  const active = useMobileActiveTab();
  const local=useAuthStore(s=>s.servers.some(server=>server.id===s.activeServerId && server.kind==='local'));
  const orbitLive = useOrbitStore(s => s.role !== null && s.phase === 'active');
  // Host: guest suggestions waiting for approval, shown on the tab wherever you are.
  const pendingApprovals = useOrbitPendingApprovalCount();
  const mainstageVisible = useSidebarStore(s => s.items.find(item => item.id === 'mainstage')?.visible ?? true);

  const openTab = (id: MobileTabId) => {
    forgetSearchReturn();
    const root = MOBILE_TAB_ROOTS[id];
    if (pathname === root) {
      document.getElementById(APP_MAIN_SCROLL_VIEWPORT_ID)?.scrollTo({ top: 0, behavior: 'smooth' });
      return;
    }
    navigate(root);
  };

  return (
    <div className="mobile-tabbar" data-visualizer-overlay-exempt="shell">
      <nav className="mobile-tabbar__tabs">
        {TABS.filter(tab => (!local || tab.id !== 'orbit') && (mainstageVisible || tab.id !== 'mainstage')).map(({ id, icon: Icon, labelKey }) => (
          <button
            key={id}
            type="button"
            className={`mobile-tabbar__tab${active === id ? ' is-active' : ''}${id === 'orbit' && orbitLive ? ' is-live' : ''}`}
            aria-current={active === id ? 'page' : undefined}
            onClick={() => openTab(id)}
          >
            <Icon size={23} strokeWidth={1.8} aria-hidden="true" />
            <span>{t(labelKey)}</span>
            {/* A session is running: the Orbit tab is its room. */}
            {id === 'orbit' && orbitLive && (pendingApprovals > 0 ? (
              <>
                <span className="mobile-tabbar__badge" aria-hidden="true">{pendingApprovals > 99 ? '99+' : pendingApprovals}</span>
                <span className="mobile-visually-hidden">{`${pendingApprovals} ${t('orbit.approvalTitle')}`}</span>
              </>
            ) : (
              <>
                <span className="mobile-tabbar__live-dot" aria-hidden="true" />
                <span className="mobile-visually-hidden">{t('orbit.guestLive')}</span>
              </>
            ))}
          </button>
        ))}
      </nav>
    </div>
  );
}
