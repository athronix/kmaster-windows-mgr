import { describe, expect, it } from 'vitest';

import {
  API_SERVER_DEFAULT_BIND_IP,
  API_SERVER_DEFAULT_PORT,
  API_SERVER_DEFAULT_TOKEN_MODE,
  isValidBindIp,
  isValidCustomToken,
  parseApiServerDraft,
  parseCustomTokenDraft,
} from './api-server-config';

describe('api server bind configuration', () => {
  it('keeps loopback as the last-resort fallback and defaults to custom tokens', () => {
    expect(API_SERVER_DEFAULT_BIND_IP).toBe('127.0.0.1');
    expect(API_SERVER_DEFAULT_PORT).toBe(8765);
    expect(API_SERVER_DEFAULT_TOKEN_MODE).toBe('custom');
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

describe('api server token configuration', () => {
  it('accepts bounded visible ASCII tokens and trims drafts', () => {
    expect(isValidCustomToken(' abc-DEF_123 ')).toBe(true);
    expect(parseCustomTokenDraft('  abc-DEF_123  ')).toEqual({
      ok: true,
      customToken: 'abc-DEF_123',
    });
    expect(isValidCustomToken('a'.repeat(256))).toBe(true);
    expect(isValidCustomToken('a'.repeat(257))).toBe(false);
  });

  it('rejects empty tokens, embedded whitespace, and control characters', () => {
    expect(isValidCustomToken('')).toBe(false);
    expect(isValidCustomToken('   ')).toBe(false);
    expect(isValidCustomToken('two words')).toBe(false);
    expect(isValidCustomToken('line\nbreak')).toBe(false);
    expect(parseCustomTokenDraft('')).toEqual({ ok: false, code: 'invalidToken' });
  });
});
