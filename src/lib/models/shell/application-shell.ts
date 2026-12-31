import { ICON_NAMES } from '@/lib/models/presentation/ui';
import type { ResidentDestination } from '@/lib/models/resident/resident';

export const APP_NAME_KEY = 'common.appName' as const;
export const APP_ICON_PATH = '/kmaster.png' as const;
export const APP_SHELL_EXPANDED_MIN_WIDTH_PX = 1100;

export function isAppShellExpanded(viewportWidth: number): boolean {
  return viewportWidth >= APP_SHELL_EXPANDED_MIN_WIDTH_PX;
}

export interface SidebarLayoutState {
  expanded: boolean;
  preferredExpanded: boolean | null;
  wideViewport: boolean;
}

export function createSidebarLayoutState(
  viewportWidth: number,
  preferredExpanded: boolean | null = null
): SidebarLayoutState {
  const wideViewport = isAppShellExpanded(viewportWidth);
  return {
    expanded: preferredExpanded ?? wideViewport,
    preferredExpanded,
    wideViewport,
  };
}

/**
 * Window width controls the layout until the user makes an explicit choice.
 * Resizing must not override that choice or turn a responsive collapse into a
 * persisted preference.
 */
export function resizeSidebarLayout(state: SidebarLayoutState, viewportWidth: number): SidebarLayoutState {
  const wideViewport = isAppShellExpanded(viewportWidth);
  if (wideViewport === state.wideViewport) return state;
  return {
    expanded: state.preferredExpanded ?? wideViewport,
    preferredExpanded: state.preferredExpanded,
    wideViewport,
  };
}

export function toggleSidebarLayout(state: SidebarLayoutState): SidebarLayoutState {
  const expanded = !state.expanded;
  return {
    expanded,
    preferredExpanded: expanded,
    wideViewport: state.wideViewport,
  };
}

export const PROJECT_LINKS = {
  website: 'https://sanway.tech',
  repository: 'https://github.com/athronix/kmaster-windows-mgr',
  issues: 'https://github.com/athronix/kmaster-windows-mgr/issues',
  license: 'https://github.com/athronix/kmaster-windows-mgr/blob/main/LICENSE',
  aiGuide: 'https://github.com/athronix/kmaster-windows-mgr/blob/main/docs/user-guide.md#10-ai-%E8%A7%A3%E8%AF%BB',
} as const;

export const PAGE_IDS = {
  overview: 'overview',
  memoryCleanup: 'memory-cleanup',
  cleanup: 'cleanup',
  analysis: 'analysis',
  largeFiles: 'large-files',
  duplicateFiles: 'duplicate-files',
  privacy: 'privacy',
  startup: 'startup',
  applicationUninstall: 'application-uninstall',
  systemOptimization: 'system-optimization',
  systemMaintenance: 'system-maintenance',
  history: 'history',
  settings: 'settings',
} as const;

export type PageId = (typeof PAGE_IDS)[keyof typeof PAGE_IDS];

const LINUX_UNAVAILABLE_PAGES: ReadonlySet<PageId> = new Set([
  PAGE_IDS.applicationUninstall,
  PAGE_IDS.startup,
  PAGE_IDS.systemOptimization,
]);

export const CLEANUP_PAGE_IDS = [
  PAGE_IDS.memoryCleanup,
  PAGE_IDS.cleanup,
  PAGE_IDS.largeFiles,
  PAGE_IDS.duplicateFiles,
  PAGE_IDS.analysis,
  PAGE_IDS.privacy,
  PAGE_IDS.startup,
] as const;

export const SYSTEM_TOOL_TAB_IDS = [
  'pending',
  'systemRepair',
  'network',
  'searchAndInterface',
  'performance',
  'productivity',
  'privacy',
  'storage',
  'gaming',
  'appearance',
] as const;

export type SystemToolTabId = (typeof SYSTEM_TOOL_TAB_IDS)[number];

export const SYSTEM_TOOL_TABS: readonly {
  id: SystemToolTabId;
  page: PageId;
  category: string;
  labelKey: string;
}[] = [
  {
    id: 'pending',
    page: PAGE_IDS.systemOptimization,
    category: 'pending',
    labelKey: 'systemOptimization.categories.pending',
  },
  {
    id: 'systemRepair',
    page: PAGE_IDS.systemMaintenance,
    category: 'systemRepair',
    labelKey: 'systemMaintenance.categories.systemRepair',
  },
  {
    id: 'network',
    page: PAGE_IDS.systemMaintenance,
    category: 'network',
    labelKey: 'systemMaintenance.categories.network',
  },
  {
    id: 'searchAndInterface',
    page: PAGE_IDS.systemMaintenance,
    category: 'searchAndInterface',
    labelKey: 'systemMaintenance.categories.searchAndInterface',
  },
  {
    id: 'performance',
    page: PAGE_IDS.systemOptimization,
    category: 'performance',
    labelKey: 'systemOptimization.categories.performance',
  },
  {
    id: 'productivity',
    page: PAGE_IDS.systemOptimization,
    category: 'productivity',
    labelKey: 'systemOptimization.categories.productivity',
  },
  {
    id: 'privacy',
    page: PAGE_IDS.systemOptimization,
    category: 'privacy',
    labelKey: 'systemOptimization.categories.privacy',
  },
  {
    id: 'storage',
    page: PAGE_IDS.systemOptimization,
    category: 'storage',
    labelKey: 'systemOptimization.categories.storage',
  },
  {
    id: 'gaming',
    page: PAGE_IDS.systemOptimization,
    category: 'gaming',
    labelKey: 'systemOptimization.categories.gaming',
  },
  {
    id: 'appearance',
    page: PAGE_IDS.systemOptimization,
    category: 'appearance',
    labelKey: 'systemOptimization.categories.appearance',
  },
];

export function isCleanupPage(page: PageId): boolean {
  return (CLEANUP_PAGE_IDS as readonly PageId[]).includes(page);
}

export function isSystemToolsPage(page: PageId): boolean {
  return page === PAGE_IDS.systemOptimization || page === PAGE_IDS.systemMaintenance;
}

/**
 * Keeps navigation aligned with capabilities that have an actual platform
 * implementation. Programmatic navigation uses the same boundary so tray and
 * window events cannot expose a non-functional workspace.
 */
export function isPageAvailableOnPlatform(page: PageId, platform: string): boolean {
  return platform !== 'linux' || !LINUX_UNAVAILABLE_PAGES.has(page);
}

export function residentDestinationPage(destination: ResidentDestination): PageId | null {
  switch (destination) {
    case 'cleanup':
      return PAGE_IDS.cleanup;
    case 'applications':
      return PAGE_IDS.applicationUninstall;
    case 'settings':
    case 'displaySettings':
      return PAGE_IDS.settings;
    case 'main':
    case 'about':
      return null;
  }
}

export interface NavigationItem {
  readonly id: string;
  readonly target: PageId | null;
  readonly icon: (typeof ICON_NAMES)[keyof typeof ICON_NAMES];
  readonly labelKey: string;
  readonly pages: readonly PageId[];
  readonly disabled?: boolean;
  readonly comingSoon?: boolean;
}

export const NAV_ITEMS: readonly NavigationItem[] = [
  {
    id: 'overview',
    target: PAGE_IDS.overview,
    icon: ICON_NAMES.home,
    labelKey: 'navigation.overview',
    pages: [PAGE_IDS.overview],
  },
  {
    id: 'cleanup-group',
    target: PAGE_IDS.memoryCleanup,
    icon: ICON_NAMES.deepCleanup,
    labelKey: 'navigation.cleanupHub',
    pages: CLEANUP_PAGE_IDS,
  },
  {
    id: 'system-tools',
    target: PAGE_IDS.systemOptimization,
    icon: ICON_NAMES.systemMaintenance,
    labelKey: 'navigation.systemTools',
    pages: [PAGE_IDS.systemOptimization, PAGE_IDS.systemMaintenance],
  },
  {
    id: 'ai-manager',
    target: null,
    icon: ICON_NAMES.aiTools,
    labelKey: 'navigation.aiManager',
    pages: [],
    disabled: true,
    comingSoon: true,
  },
  {
    id: 'software-management',
    target: PAGE_IDS.applicationUninstall,
    icon: ICON_NAMES.application,
    labelKey: 'navigation.softwareManagement',
    pages: [PAGE_IDS.applicationUninstall],
  },
  {
    id: 'settings',
    target: PAGE_IDS.settings,
    icon: ICON_NAMES.settings,
    labelKey: 'navigation.settings',
    pages: [PAGE_IDS.settings],
  },
];

export function navItemsForPlatform(platform: string): readonly NavigationItem[] {
  return NAV_ITEMS.filter(
    item =>
      item.disabled ||
      (item.target !== null && isPageAvailableOnPlatform(item.target, platform)) ||
      item.pages.some(page => isPageAvailableOnPlatform(page, platform))
  );
}

export const SECONDARY_NAV_ITEMS = [{ id: PAGE_IDS.history, icon: ICON_NAMES.history }] as const;
