import { PROJECT_LINKS } from '@/lib/models/shell/application-shell';

/**
 * The public website has no localized route prefixes; keep the configured
 * language in the signature for callers while always producing root-based URLs.
 */
export function projectWebsiteUrl(_language: string, path = ''): string {
  return `${PROJECT_LINKS.website}${path}`;
}
