import { describe, expect, it } from 'vitest';

import {
  APP_SHELL_EXPANDED_MIN_WIDTH_PX,
  CLEANUP_PAGE_IDS,
  createSidebarLayoutState,
  isAppShellExpanded,
  isPageAvailableOnPlatform,
  NAV_ITEMS,
  navItemsForPlatform,
  PAGE_IDS,
  residentDestinationPage,
  resizeSidebarLayout,
  SYSTEM_TOOL_TABS,
  toggleSidebarLayout,
} from '@/lib/models/shell/application-shell';
import { ICON_NAMES } from '@/lib/models/presentation/ui';

describe('application shell layout', () => {
  it('expands the sidebar at the desktop shell breakpoint', () => {
    expect(isAppShellExpanded(APP_SHELL_EXPANDED_MIN_WIDTH_PX - 1)).toBe(false);
    expect(isAppShellExpanded(APP_SHELL_EXPANDED_MIN_WIDTH_PX)).toBe(true);
  });

  it('keeps the user toggle stable while resizing within the same responsive range', () => {
    const collapsed = toggleSidebarLayout(createSidebarLayoutState(APP_SHELL_EXPANDED_MIN_WIDTH_PX));

    expect(resizeSidebarLayout(collapsed, APP_SHELL_EXPANDED_MIN_WIDTH_PX + 200)).toEqual(collapsed);
  });

  it('adapts to window width without creating an explicit preference', () => {
    const expanded = createSidebarLayoutState(APP_SHELL_EXPANDED_MIN_WIDTH_PX);
    const narrow = resizeSidebarLayout(expanded, APP_SHELL_EXPANDED_MIN_WIDTH_PX - 1);

    expect(narrow).toMatchObject({ expanded: false, preferredExpanded: null, wideViewport: false });
    expect(resizeSidebarLayout(narrow, APP_SHELL_EXPANDED_MIN_WIDTH_PX)).toMatchObject({
      expanded: true,
      preferredExpanded: null,
      wideViewport: true,
    });
  });

  it.each([true, false])('restores the saved sidebar choice %s at every window width', preferredExpanded => {
    for (const width of [APP_SHELL_EXPANDED_MIN_WIDTH_PX - 1, APP_SHELL_EXPANDED_MIN_WIDTH_PX]) {
      expect(createSidebarLayoutState(width, preferredExpanded)).toMatchObject({
        expanded: preferredExpanded,
        preferredExpanded,
      });
    }
  });

  it.each([true, false])('keeps the explicit choice %s when crossing the breakpoint', preferredExpanded => {
    let layout = createSidebarLayoutState(APP_SHELL_EXPANDED_MIN_WIDTH_PX, !preferredExpanded);
    layout = toggleSidebarLayout(layout);
    for (const width of [APP_SHELL_EXPANDED_MIN_WIDTH_PX - 1, APP_SHELL_EXPANDED_MIN_WIDTH_PX]) {
      layout = resizeSidebarLayout(layout, width);
      expect(layout).toMatchObject({ expanded: preferredExpanded, preferredExpanded });
    }
  });

  it('allows an explicit expansion in a narrow window', () => {
    const narrow = createSidebarLayoutState(APP_SHELL_EXPANDED_MIN_WIDTH_PX - 1);

    expect(toggleSidebarLayout(narrow)).toMatchObject({ expanded: true, preferredExpanded: true });
  });

  it('exposes the redesigned primary navigation including the AI placeholder', () => {
    expect(NAV_ITEMS.map(item => item.id)).toEqual([
      'overview',
      'cleanup-group',
      'system-tools',
      'ai-manager',
      'software-management',
      'settings',
    ]);
    expect(NAV_ITEMS[0]).toMatchObject({ target: PAGE_IDS.overview, icon: ICON_NAMES.home });
    expect(NAV_ITEMS[3]).toMatchObject({ target: null, disabled: true, comingSoon: true });
    expect(isPageAvailableOnPlatform(PAGE_IDS.overview, 'linux')).toBe(true);
  });

  it('groups cleanup tools and system tool categories behind tabbed destinations', () => {
    expect(CLEANUP_PAGE_IDS).toEqual([
      PAGE_IDS.memoryCleanup,
      PAGE_IDS.cleanup,
      PAGE_IDS.largeFiles,
      PAGE_IDS.duplicateFiles,
      PAGE_IDS.analysis,
      PAGE_IDS.privacy,
      PAGE_IDS.startup,
    ]);
    expect(NAV_ITEMS.find(item => item.id === 'cleanup-group')?.target).toBe(PAGE_IDS.memoryCleanup);
    expect(NAV_ITEMS.find(item => item.id === 'system-tools')?.target).toBe(PAGE_IDS.systemOptimization);
    expect(SYSTEM_TOOL_TABS.map(tab => tab.id)).toEqual([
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
    ]);
  });

  it('hides Linux workspaces whose platform operations are unavailable', () => {
    expect(isPageAvailableOnPlatform(PAGE_IDS.applicationUninstall, 'linux')).toBe(false);
    expect(isPageAvailableOnPlatform(PAGE_IDS.startup, 'linux')).toBe(false);
    expect(isPageAvailableOnPlatform(PAGE_IDS.systemOptimization, 'linux')).toBe(false);
    expect(isPageAvailableOnPlatform(PAGE_IDS.systemMaintenance, 'linux')).toBe(true);

    const ids = navItemsForPlatform('linux').map(item => item.id);
    expect(ids).toContain('system-tools');
    expect(ids).not.toContain('software-management');
  });

  it('keeps the complete navigation on supported desktop platforms', () => {
    for (const platform of ['macos', 'windows']) {
      expect(navItemsForPlatform(platform)).toEqual(NAV_ITEMS);
    }
  });

  it('maps resident tray shortcuts to the matching main-window page', () => {
    expect(residentDestinationPage('cleanup')).toBe(PAGE_IDS.cleanup);
    expect(residentDestinationPage('applications')).toBe(PAGE_IDS.applicationUninstall);
    expect(residentDestinationPage('settings')).toBe(PAGE_IDS.settings);
    expect(residentDestinationPage('displaySettings')).toBe(PAGE_IDS.settings);
    expect(residentDestinationPage('main')).toBeNull();
    expect(residentDestinationPage('about')).toBeNull();
  });
});
