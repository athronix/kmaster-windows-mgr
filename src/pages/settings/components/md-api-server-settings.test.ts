// @vitest-environment happy-dom

import { flushPromises, mount } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { i18n } from '@/i18n';
import { readWebPanelStatus, rotateWebPanelToken, setWebPanelConfig } from '@/lib/services/web-panel/web-panel-service';
import MdApiServerSettings from './md-api-server-settings.vue';

vi.mock('@/lib/services/web-panel/web-panel-service', () => ({
  readWebPanelStatus: vi.fn(),
  setWebPanelConfig: vi.fn(),
  rotateWebPanelToken: vi.fn(),
}));
vi.mock('@/lib/services/diagnostics/logger-service', () => ({
  LoggerService: { warn: vi.fn() },
}));

function status(overrides: Record<string, unknown> = {}) {
  return {
    enabled: true,
    lanEnabled: false,
    bindIp: '127.0.0.1',
    port: 8765,
    bindAddress: '127.0.0.1',
    accessUrl: 'http://127.0.0.1:8765/?token=test',
    token: 'test',
    lastError: null,
    ...overrides,
  };
}

async function mountComponent() {
  const wrapper = mount(MdApiServerSettings, {
    global: {
      plugins: [i18n],
      stubs: {
        MdIcon: true,
        MdCopyButton: { props: ['text'], template: '<span class="copy-stub" />' },
      },
    },
  });
  await flushPromises();
  return wrapper;
}

describe('API server settings', () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(() => vi.restoreAllMocks());

  it('loads the configured address and applies a new address immediately', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    vi.mocked(setWebPanelConfig).mockResolvedValueOnce(
      status({ bindIp: '192.168.1.20', port: 9000, bindAddress: '192.168.1.20' })
    );
    const wrapper = await mountComponent();
    const ipInput = wrapper.find('#api-server-bind-ip');
    const portInput = wrapper.find('#api-server-port');
    expect((ipInput.element as HTMLInputElement).value).toBe('127.0.0.1');
    expect((portInput.element as HTMLInputElement).value).toBe('8765');
    expect(wrapper.find('#api-server-token').text()).toBe('test');
    expect(wrapper.find('#api-server-access-url').text()).toBe('http://127.0.0.1:8765/?token=test');

    await ipInput.setValue('192.168.1.20');
    await portInput.setValue('9000');
    await wrapper.find('button').trigger('click');
    await flushPromises();

    expect(setWebPanelConfig).toHaveBeenCalledExactlyOnceWith('192.168.1.20', 9000);
    expect(wrapper.text()).toContain(i18n.global.t('settings.apiServer.applied'));
    wrapper.unmount();
  });

  it('rejects invalid drafts without calling the native API', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    const wrapper = await mountComponent();
    await wrapper.find('#api-server-bind-ip').setValue('not-an-ip');
    await wrapper.find('button').trigger('click');
    await flushPromises();
    expect(setWebPanelConfig).not.toHaveBeenCalled();
    expect(wrapper.text()).toContain(i18n.global.t('settings.apiServer.invalidIp'));

    await wrapper.find('#api-server-bind-ip').setValue('127.0.0.1');
    await wrapper.find('#api-server-port').setValue('70000');
    await wrapper.find('button').trigger('click');
    await flushPromises();
    expect(setWebPanelConfig).not.toHaveBeenCalled();
    expect(wrapper.text()).toContain(i18n.global.t('settings.apiServer.invalidPort'));
    wrapper.unmount();
  });

  it('surfaces a failed apply and keeps the configured draft for retry', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    vi.mocked(setWebPanelConfig).mockRejectedValueOnce(new Error('port busy'));
    const wrapper = await mountComponent();
    await wrapper.find('#api-server-port').setValue('9000');
    await wrapper.find('button').trigger('click');
    await flushPromises();
    expect(wrapper.text()).toContain(i18n.global.t('settings.apiServer.failed'));
    expect((wrapper.find('#api-server-port').element as HTMLInputElement).value).toBe('9000');
    wrapper.unmount();
  });

  it('rotates the access token from settings and shows the new value', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    vi.mocked(rotateWebPanelToken).mockResolvedValueOnce(
      status({ token: 'rotated', accessUrl: 'http://127.0.0.1:8765/?token=rotated' })
    );
    const wrapper = await mountComponent();
    const rotateButton = wrapper.findAll('button').find(button => button.text().includes('Rotate token'));
    expect(rotateButton).toBeDefined();
    await rotateButton!.trigger('click');
    await flushPromises();
    expect(rotateWebPanelToken).toHaveBeenCalledOnce();
    expect(wrapper.find('#api-server-token').text()).toBe('rotated');
    wrapper.unmount();
  });
});
