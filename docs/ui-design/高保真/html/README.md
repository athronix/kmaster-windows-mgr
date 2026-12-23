# High-fidelity HTML pages

Generated offline from the local `.fig` file with [fig2html](https://www.npmjs.com/package/fig2html) v1.5.2.

- Open `index.html` in a browser to search and navigate all 86 artboards.
- `*.html`: one artboard per file (HTML + CSS + inline SVG).
- `assets/`: shared embedded images referenced by relative paths.
- The five Windows 11 pages (`06-2`..`06-6`) have the client desktop wallpaper injected as a `.wallpaper-bg` layer because fig2html omits that image-fill node.

Regenerate:

```bash
npx --yes -p fig2html@latest fig2html \
  "docs/ui-design/高保真/电脑管家｜我的电脑 · 清理加速 · 高级工具.fig" \
  "docs/ui-design/高保真/html/design.html" \
  --all-canvases --no-responsive --no-inline-images --assets-dir assets --no-srcset \
  --min-page-width 100 --min-page-height 100 --no-outlier-detection --no-smart-layout
```
