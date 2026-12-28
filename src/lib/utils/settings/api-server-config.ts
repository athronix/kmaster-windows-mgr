export const API_SERVER_DEFAULT_BIND_IP = '127.0.0.1';
export const API_SERVER_DEFAULT_PORT = 8765;
export const API_SERVER_DEFAULT_TOKEN_MODE: ApiServerTokenMode = 'custom';
export const API_SERVER_CUSTOM_TOKEN_MAX_LENGTH = 256;

export type ApiServerTokenMode = 'custom' | 'dynamic';

export type ApiServerConfigErrorCode = 'invalidIp' | 'invalidPort';

export type ApiServerDraftResult =
  { ok: true; bindIp: string; port: number } | { ok: false; code: ApiServerConfigErrorCode };

export type ApiServerTokenDraftResult = { ok: true; customToken: string } | { ok: false; code: 'invalidToken' };

export function isValidBindIp(value: string): boolean {
  const ip = value.trim();
  if (!ip || ip !== value || /\s/.test(ip)) return false;
  if (/^\d{1,3}(\.\d{1,3}){3}$/.test(ip)) {
    return ip.split('.').every(octet => {
      if (octet.length > 1 && octet.startsWith('0')) return false;
      const numeric = Number(octet);
      return Number.isInteger(numeric) && numeric >= 0 && numeric <= 255;
    });
  }
  if (!ip.includes(':')) return false;
  try {
    // The platform IP parser is authoritative; URL parsing rejects malformed IPv6 literals.
    return new URL(`http://[${ip}]/`).hostname.startsWith('[');
  } catch {
    return false;
  }
}

export function isValidCustomToken(value: string): boolean {
  const token = value.trim();
  if (!token || token.length > API_SERVER_CUSTOM_TOKEN_MAX_LENGTH) return false;
  return /^[\x21-\x7e]+$/.test(token);
}

export function parseApiServerDraft(bindIp: string, portText: string): ApiServerDraftResult {
  const ip = bindIp.trim();
  if (!isValidBindIp(ip)) return { ok: false, code: 'invalidIp' };
  const rawPort = portText.trim();
  if (!/^\d{1,5}$/.test(rawPort)) return { ok: false, code: 'invalidPort' };
  const port = Number(rawPort);
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    return { ok: false, code: 'invalidPort' };
  }
  return { ok: true, bindIp: ip, port };
}

export function parseCustomTokenDraft(value: string): ApiServerTokenDraftResult {
  const customToken = value.trim();
  if (!isValidCustomToken(customToken)) return { ok: false, code: 'invalidToken' };
  return { ok: true, customToken };
}
