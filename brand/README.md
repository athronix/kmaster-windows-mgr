# 品牌资产目录

本目录存放「铠大师 Windows 系统管家」的品牌源文件。`brand/product.json` 是产品身份的唯一事实源，
`scripts/apply-brand.mjs` / `scripts/render-icons.mjs` 由它及本目录的源图派生各端资源。

## 需要的文件

| 文件 | 要求 |
| --- | --- |
| `logo.png` 或 `logo.svg` | 原始标志：矢量优先；位图需 ≥1024px、透明或满版圆角底、sRGB |
| `logo-mono.png`（可选） | 单色版本，用于系统托盘/浅色任务栏；缺省时由脚本自动去色生成 |

> 当前标志仅以对话附件形式存在，尚未取得源文件。请将原始文件放到本目录后再执行图标派生。

## 派生目标（由脚本生成，不手工维护）

- `src-tauri/icons/`：`32x32.png`、`128x128.png`、`128x128@2x.png`、`icon.ico`、`icon.icns`
- `src-tauri/icons/nsis/`：`installer-header.bmp`、`installer-sidebar.bmp`
- 托盘/任务栏：16/20/24/32 px（含单色版）
- 前端：`public/kmaster.svg`、`public/kmaster.png`
