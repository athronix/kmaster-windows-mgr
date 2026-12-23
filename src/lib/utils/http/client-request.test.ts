import { expect, it } from 'vitest';
import { clientRequestHeaders } from '@/lib/utils/http/client-request';

it('encodes optional collected metadata without inventing missing fields', () => {
  const metadata = { locale: 'fr-FR', distribution: 'installed' as const };
  expect(clientRequestHeaders(metadata)).toEqual({
    'Accept-Language': 'fr-FR',
    'x-kmastermgr-locale': 'fr-FR',
    'x-kmastermgr-distribution': 'installed',
  });
  expect(metadata).toEqual({ locale: 'fr-FR', distribution: 'installed' });
  expect(clientRequestHeaders({ ...metadata, installId: 'fixture', osVersion: '11', timezone: 'UTC' })).toMatchObject({
    'x-kmastermgr-install-id': 'fixture',
    'x-kmastermgr-os-version': '11',
    'x-kmastermgr-timezone': 'UTC',
  });
});
