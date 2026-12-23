# 高保真设计导出（Figma → 本地参考）

- 来源：<https://www.figma.com/design/JrujNdafQWBAdjGlpFhs29/%E7%94%B5%E8%84%91%E7%AE%A1%E5%AE%B6%EF%BD%9C%E6%88%91%E7%9A%84%E7%94%B5%E8%84%91-%C2%B7-%E6%B8%85%E7%90%86%E5%8A%A0%E9%80%9F-%C2%B7-%E9%AB%98%E7%BA%A7%E5%B7%A5%E5%85%B7?node-id=0-1>
- 导出时间：2026-12-23
- 内容：3 个页面、87 个顶层设计块（界面、状态、组件/规范与归档）。

## 目录结构

- `pages/<页面>/screenshots/`：每个设计块的高保真截图（PNG），供视觉对照。
- `pages/<页面>/specs/`：每个设计块的参考文档，含截图链接、Node ID、画布尺寸和完整 Figma 图层 XML。
- `pages/<页面>/metadata.xml`：该页面完整图层树（名称、类型、坐标、尺寸）。
- `pages/<页面>/manifest.json`：机器可读的页面设计块清单。
- `parsed/`：使用开源工具 `fig2design` 对本地 `.fig` 文件做离线解析得到的完整设计数据（4 个页面、113 个设计块、33 个组件、349 个变量、0 个样式、4 张嵌入图片），包含每个设计块的布局、颜色、字体、文本、圆角和矢量 SVG 资源。
- `design-summary.md`：解析摘要（页面/组件/变量/颜色/字体/高频文案/图片清单）。
- `html/`：使用开源工具 `fig2html` 离线生成的完整 HTML 页面集（86 个 artboard + 共享 `assets/`），用浏览器打开 [html/index.html](html/index.html) 即可按名称搜索并浏览全部页面。

## 页面导航

- [01-界面与交互](pages/01-界面与交互/README.md) — 60 个设计块
- [02-组件与规范](pages/02-组件与规范/README.md) — 1 个设计块
- [03-归档-调整前](pages/03-归档-调整前/README.md) — 26 个设计块

## 分辨率与渲染说明

- 86 个设计块通过 `fig2html` 离线生成 HTML，再使用 headless Chrome 按各自画板原始尺寸渲染为 PNG：
  - 77 张 1280×785；
  - 5 张 Windows 11 相关画板 1158×772（补入客户机桌面壁纸背景）；
  - 其余特殊尺寸：`06.8` 800×526、`加速后` 1024×678、`03.11` 1000×330、`设计依据` 912×184。
- `01.2 托盘小窗 · CPU（截图占位）` 源画板为空，保留原 793×800 占位总览图。
- `fig2html` 是离线重建渲染，个别矢量图表/字体可能与 Figma 原始画布存在细微差异；精确视觉验收仍以 Figma 原图/Figma MCP 截图为准。
- 所有页面均附带由 `parsed/` 生成的完整图层 metadata（含名称、类型、坐标、尺寸），可作为界面结构和元素定位参考。

## 可用转换/解析工具

- [fig2design](https://www.npmjs.com/package/fig2design)：离线解析 `.fig` 为 JSON + images/，包含变量、样式、组件、已展开实例的节点树；本目录 `parsed/` 即由其生成。
  ```bash
  npx --yes fig2design@latest parse "电脑管家｜我的电脑 · 清理加速 · 高级工具.fig" --out parsed
  ```
- [fig2html](https://www.npmjs.com/package/fig2html)：离线把 `.fig` 拆成多页 HTML/CSS；已使用 `--no-inline-images --assets-dir assets --no-srcset` 生成在 `html/`（86 个 HTML artboard，共享 `assets/`）。
- [openfig-cli](https://www.npmjs.com/package/openfig-cli)：离线 inspect/export `.fig` / `.deck`，支持 PNG/PDF 渲染（本次验证了 `inspect` 可读取节点树）。
- `fig-kiwi` / `kiwi-schema`：底层 Figma Kiwi 二进制格式读写库；`.fig` 的 `canvas.fig` 由 `fig-kiwi` 头 + deflate schema + zstd 压缩消息组成。

## 使用建议

1. 先看对应页面的 `README.md` 找到目标界面/状态。
2. 打开 `screenshots/` 中的 PNG 对照视觉；高保真截图保留原始界面比例。
3. 需要图层/交互元素名称时查看对应 `specs/<name>.md` 或 `metadata.xml`。
4. 需要精确颜色、字体、坐标、布局、完整文本或矢量资源时，优先查 `parsed/frames/<id>.json` 和 `design-summary.md`。
5. 设计中的文字、尺寸、状态可作为实现参考；实际代码仍需遵循项目现有组件、主题 token 与 i18n 规范。
