import { describe, expect, it } from 'vitest';
import { PROJECT_LINKS } from '@/lib/models/shell/application-shell';
import { projectWebsiteUrl } from '@/lib/utils/shell/project-website';

describe('project website links', () => {
  it.each(['zh-CN', 'zh-TW', 'ja-JP', 'ko-KR', 'ru-RU', 'en-US', 'tr-TR', 'pt-BR', 'unknown'])(
    'maps %s to the public website root without a broken locale prefix',
    locale => {
      expect(projectWebsiteUrl(locale)).toBe('https://sanway.tech');
      expect(projectWebsiteUrl(locale, '/#contact')).toBe('https://sanway.tech/#contact');
    }
  );

  it('uses live GitHub destinations for repository, feedback and license actions', () => {
    expect(PROJECT_LINKS.repository).toBe('https://github.com/athronix/kmaster-windows-mgr');
    expect(PROJECT_LINKS.issues).toBe('https://github.com/athronix/kmaster-windows-mgr/issues');
    expect(PROJECT_LINKS.license).toBe('https://github.com/athronix/kmaster-windows-mgr/blob/main/LICENSE');
    expect(PROJECT_LINKS.aiGuide).toContain('docs/user-guide.md#10-ai-');
  });
});
