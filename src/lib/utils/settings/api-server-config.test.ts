import { describe, expect, it } from 'vitest';

import {
  API_SERVER_DEFAULT_BIND_IP,
  API_SERVER_DEFAULT_PORT,
  isValidBindIp,
  parseApiServerDraft,
} from './api-server-config';

describe('api server bind configuration', () => {
  it('uses 127.0.0.1:8765 by default', () => {
    expect(API_SERVER_DEFAULT_BIND_IP).toBe('127.0.0.1');
    expect(API_SERVER_DEFAULT_PORT).toBe(8765);
  });

  it('accepts IPv4 and IPv6 literals and rejects invalid addresses', () => {
    expect(isValidBindIp('127.0.0.1')).toBe(true);
    expect(isValidBindIp('192.168.1.20')).toBe(true);
    expect(isValidBindIp('0.0.0.0')).toBe(true);
    expect(isValidBindIp('::1')).toBe(true);
    expect(isValidBindIp('fe80::1')).toBe(true);
    expect(isValidBindIp('127.0.0.256')).toBe(false);
    expect(isValidBindIp('01.2.3.4')).toBe(false);
    expect(isValidBindIp('localhost')).toBe(false);
    expect(isValidBindIp('127.0.0.1 ')).toBe(false);
    expect(isValidBindIp('::zzz')).toBe(false);
  });

  it('trims drafts and validates port range', () => {
    expect(parseApiServerDraft(' 127.0.0.1 ', ' 8765 ')).toEqual({
      ok: true,
      bindIp: '127.0.0.1',
      port: 8765,
    });
    expect(parseApiServerDraft('bad ip', '8765')).toEqual({ ok: false, code: 'invalidIp' });
    expect(parseApiServerDraft('127.0.0.1', '0')).toEqual({ ok: false, code: 'invalidPort' });
    expect(parseApiServerDraft('127.0.0.1', '65536')).toEqual({ ok: false, code: 'invalidPort' });
    expect(parseApiServerDraft('127.0.0.1', 'abc')).toEqual({ ok: false, code: 'invalidPort' });
  });
});
