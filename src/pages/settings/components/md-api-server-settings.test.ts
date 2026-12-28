// @vitest-environment happy-dom

import { flushPromises, mount } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { Select } from '@/components/ui/select';
import { i18n } from '@/i18n';
import {
  readWebPanelStatus,
  rotateWebPanelToken,
  setWebPanelConfig,
  setWebPanelTokenConfig,
  type WebPanelStatus,
} from '@/lib/services/web-panel/web-panel-service';
import MdApiServerSettings from './md-api-server-settings.vue';

vi.mock('@/lib/services/web-panel/web-panel-service', () => ({
  readWebPanelStatus: vi.fn(),
  setWebPanelConfig: vi.fn(),
  setWebPanelTokenConfig: vi.fn(),
  rotateWebPanelToken: vi.fn(),
}));
vi.mock('@/lib/services/diagnostics/logger-service', () => ({
  LoggerService: { warn: vi.fn() },
}));

function status(overrides: Partial<WebPanelStatus> = {}): WebPanelStatus {
  return {
    enabled: true,
    lanEnabled: true,
    bindIp: '172.16.100.2',
    defaultBindIp: '172.16.100.2',
    port: 8765,
    bindAddress: '172.16.100.2',
    accessUrl: 'http://172.16.100.2:8765/?token=default-custom',
    token: 'default-custom',
    tokenMode: 'custom',
    customToken: 'default-custom',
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

  it('shows the detected Ethernet default address and custom token mode', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    const wrapper = await mountComponent();
    expect((wrapper.find('#api-server-bind-ip').element as HTMLInputElement).value).toBe('172.16.100.2');
    expect((wrapper.find('#api-server-port').element as HTMLInputElement).value).toBe('8765');
    expect((wrapper.find('#api-server-custom-token').element as HTMLInputElement).value).toBe('default-custom');
    expect(wrapper.find('#api-server-token').text()).toBe('default-custom');
    expect(wrapper.find('#api-server-access-url').text()).toBe('http://172.16.100.2:8765/?token=default-custom');
    expect(wrapper.getComponent(Select).props('modelValue')).toBe('custom');
    wrapper.unmount();
  });

  it('falls back to the reported default IP when the current address is empty', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status({ bindIp: '', defaultBindIp: '10.20.30.40' }));
    const wrapper = await mountComponent();
    expect((wrapper.find('#api-server-bind-ip').element as HTMLInputElement).value).toBe('10.20.30.40');
    wrapper.unmount();
  });

  it('loads the configured address and applies a new address immediately', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    vi.mocked(setWebPanelConfig).mockResolvedValueOnce(
      status({
        bindIp: '192.168.1.20',
        bindAddress: '192.168.1.20',
        accessUrl: 'http://192.168.1.20:8765/?token=default-custom',
        port: 9000,
      })
    );
    const wrapper = await mountComponent();
    const ipInput = wrapper.find('#api-server-bind-ip');
    const portInput = wrapper.find('#api-server-port');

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

  it('applies a user-provided custom token and shows it for copying', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    vi.mocked(setWebPanelTokenConfig).mockResolvedValueOnce(
      status({
        token: 'user-token',
        customToken: 'user-token',
        accessUrl: 'http://172.16.100.2:8765/?token=user-token',
      })
    );
    const wrapper = await mountComponent();
    await wrapper.find('#api-server-custom-token').setValue('user-token');
    await wrapper.find('#api-server-apply-token').trigger('click');
    await flushPromises();

    expect(setWebPanelTokenConfig).toHaveBeenCalledExactlyOnceWith('custom', 'user-token');
    expect(wrapper.find('#api-server-token').text()).toBe('user-token');
    expect(wrapper.text()).toContain(i18n.global.t('settings.apiServer.tokenApplied'));
    wrapper.unmount();
  });

  it('rejects invalid custom tokens without calling the native API', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    const wrapper = await mountComponent();
    await wrapper.find('#api-server-custom-token').setValue('two words');
    await wrapper.find('#api-server-apply-token').trigger('click');
    await flushPromises();
    expect(setWebPanelTokenConfig).not.toHaveBeenCalled();
    expect(wrapper.text()).toContain(i18n.global.t('settings.apiServer.invalidToken'));
    wrapper.unmount();
  });

  it('switches to dynamic tokens without sending the custom token draft', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    vi.mocked(setWebPanelTokenConfig).mockResolvedValueOnce(
      status({
        token: 'dynamic-token',
        customToken: 'default-custom',
        tokenMode: 'dynamic',
        accessUrl: 'http://172.16.100.2:8765/?token=dynamic-token',
      })
    );
    const wrapper = await mountComponent();
    wrapper.getComponent(Select).vm.$emit('update:modelValue', 'dynamic');
    await flushPromises();
    expect((wrapper.find('#api-server-custom-token').element as HTMLInputElement).disabled).toBe(true);
    await wrapper.find('#api-server-apply-token').trigger('click');
    await flushPromises();

    expect(setWebPanelTokenConfig).toHaveBeenCalledExactlyOnceWith('dynamic', undefined);
    expect(wrapper.find('#api-server-token').text()).toBe('dynamic-token');
    wrapper.unmount();
  });

  it('rotates the access token from settings and shows the new value', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    vi.mocked(rotateWebPanelToken).mockResolvedValueOnce(
      status({
        token: 'rotated',
        customToken: 'rotated',
        accessUrl: 'http://172.16.100.2:8765/?token=rotated',
      })
    );
    const wrapper = await mountComponent();
    await wrapper.find('#api-server-rotate-token').trigger('click');
    await flushPromises();
    expect(rotateWebPanelToken).toHaveBeenCalledOnce();
    expect(wrapper.find('#api-server-token').text()).toBe('rotated');
    wrapper.unmount();
  });

  it('surfaces a failed token update and keeps the custom token draft', async () => {
    vi.mocked(readWebPanelStatus).mockResolvedValueOnce(status());
    vi.mocked(setWebPanelTokenConfig).mockRejectedValueOnce(new Error('save failed'));
    const wrapper = await mountComponent();
    await wrapper.find('#api-server-custom-token').setValue('new-token');
    await wrapper.find('#api-server-apply-token').trigger('click');
    await flushPromises();
    expect(wrapper.text()).toContain(i18n.global.t('settings.apiServer.tokenApplyFailed'));
    expect((wrapper.find('#api-server-custom-token').element as HTMLInputElement).value).toBe('new-token');
    wrapper.unmount();
  });
});
