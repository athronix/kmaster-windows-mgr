import { describe, expect, it } from 'vitest';

import overviewSource from './index.vue?raw';

describe('overview boost button contrast', () => {
  it('pairs the fixed control-primary background with its fixed foreground token', () => {
    const start = overviewSource.indexOf('.boost-button {');
    const end = overviewSource.indexOf('.boost-button:hover', start);
    expect(start).toBeGreaterThanOrEqual(0);
    expect(end).toBeGreaterThan(start);
    const block = overviewSource.slice(start, end);
    expect(block).toContain('color: var(--control-primary-foreground);');
    expect(block).toContain('var(--control-primary-foreground)');
    expect(block).not.toContain('var(--primary-foreground)');
  });
});
