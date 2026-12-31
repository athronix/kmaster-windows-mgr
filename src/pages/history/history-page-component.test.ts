// @vitest-environment happy-dom
import { mount } from '@vue/test-utils';
import { createI18n } from 'vue-i18n';
import { describe, expect, it } from 'vitest';

import type { PresentedOperationRecord } from '@/lib/models/history/history';
import { FormatService } from '@/lib/services/presentation/format-service';
import zhCN from '@/locales/zh-CN.json';
import HistoryPage from './index.vue';

const privacyRecord: PresentedOperationRecord = {
  schemaVersion: 1,
  operationId: 'privacy-history',
  category: 'privacyCleanup',
  startedAtMs: 0,
  finishedAtMs: 1000,
  outcome: 'completed',
  dryRun: false,
  selectedItemCount: 7,
  affectedItemCount: 1263,
  expectedBytes: 0,
  releasedBytes: null,
  releasedBytesIsEstimate: false,
  failedItemCount: 0,
  details: {
    type: 'privacyCleanup',
    payload: {
      planId: 'plan',
      timeRange: 'allTime',
      items: [],
    },
  },
};

describe('history page privacy counts', () => {
  it('labels privacy planned and result counts with their own units', () => {
    const i18n = createI18n({ legacy: false, locale: 'zh-CN', messages: { 'zh-CN': zhCN } });
    const wrapper = mount(HistoryPage, {
      props: { history: [privacyRecord], busy: false },
      global: {
        plugins: [i18n],
        stubs: {
          MdPageShell: { template: '<div><slot /></div>' },
          MdResultWorkspace: { template: '<div><slot /></div>' },
          MdResultTable: { template: '<div><slot name="header" /><slot /></div>' },
          MdResultTableRow: { template: '<div><slot /></div>' },
          MdStatusBadge: true,
          MdIcon: true,
          MdHistoryDetailDialog: true,
          MdDestructiveActionDialog: true,
        },
      },
    });
    try {
      const cells = wrapper.findAll('.record-byte').map(cell => cell.text());
      expect(cells).toEqual([
        i18n.global.t(
          'history.privacyCategoryCount',
          { count: FormatService.integer(privacyRecord.selectedItemCount) },
          privacyRecord.selectedItemCount
        ),
        i18n.global.t(
          'privacy.traceCount',
          { count: FormatService.integer(privacyRecord.affectedItemCount) },
          privacyRecord.affectedItemCount
        ),
      ]);
      expect(wrapper.get('.record-main small').text()).toContain(
        i18n.global.t('history.privacyRecordSummary', {
          selected: FormatService.integer(privacyRecord.selectedItemCount),
          changed: FormatService.integer(privacyRecord.affectedItemCount),
        })
      );
    } finally {
      wrapper.unmount();
    }
  });
});
