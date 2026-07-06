---
kind: frontend_style
name: SVG 程序化渲染与暗色主题风格系统
category: frontend_style
scope:
    - '**'
source_files:
    - src/render.rs
    - Cargo.toml
    - assets/fonts/NotoSansSC-Regular.ttf
    - assets/fonts/NotoSansSC-Bold.ttf
---

本项目为 Rust CLI，不依赖任何前端框架或 CSS 样式表，而是通过程序化生成 SVG 并借助 resvg/usvg + tiny_skia 直接光栅化为 PNG 图片。视觉风格完全由 Rust 代码中的常量、布局函数和 SVG 字符串拼接决定，属于无 CSS 的纯代码驱动 UI。

### 1. 使用的系统与工具链
- 渲染管线：Rust → 手写 SVG 字符串 → resvg::usvg::Tree::from_str 解析 → tiny_skia 像素绘制 → pixmap.save_png() 输出 PNG。
- 字体：通过 include_bytes! 将 Noto Sans CJK SC 的 .ttf 文件内嵌到二进制中；fontdb.set_sans_serif_family("Noto Sans CJK SC") 指定默认族名。.woff2 文件仅为占位，不可替换（ttf_parser 无法解析 WOFF2）。
- 依赖：Cargo.toml 仅引入 resvg = "0.44" 作为图形后端，无任何 CSS/SCSS/Tailwind 等前端样式库。

### 2. 核心样式文件与位置
- 颜色与主题常量：集中在 src/render.rs 顶部，定义全局调色板：
  - 强调色：BLUE_ACCENT="#60a5fa"、PINK_ACCENT="#f472b6"
  - 背景层：BG_DARK="#0d1117"、BG_CARD="#131820"、BG_CELL="#161d27"
  - 边框：BORDER="#1e2a38"
  - 文本层级：TEXT_DIM="#5a6472"、TEXT_MID="#8b949e"、TEXT_BRIGHT="#e0e5eb"
- 渐变定义：SPECTRUM_GRADIENTS 为六组双端渐变色对，配合 gradient_def() 在 <defs> 中注册为 spec-{i}。
- 字体族名：FONT_FAMILY="Noto Sans CJK SC"，所有 <text> 统一使用此族名 + fallback sans-serif。
- 资源目录：assets/fonts/NotoSansSC-Regular.ttf、NotoSansSC-Bold.ttf 为真实 OpenType/CFF 字体。

### 3. 架构与设计约定
- 布局模式：提供两种固定尺寸布局，分别对应横版与竖版卡片：
  - 横版 render_landscape：1200×820，三列（雷达 420px / 统计 460px / 光谱 320px），字体 10–13px。
  - 竖版 render_portrait：540×1400，单列堆叠（统计→雷达→光谱），字体略大（14/12/11px）以适配窄屏。
- 组件式 SVG 构建器：通过小函数封装常用元素——svg_rect、svg_text、svg_line、section_label、stat_cell、render_spectrum_row、render_radar，每个负责一个视觉块，组合出完整卡片。
- 雷达图：六边形极坐标，5 个同心环 + 轴射线 + 半透明填充多边形 + 辉光描边 + 顶点圆点。
- 风格光谱条：每行两标签（左/右锚定到条形两端，永不溢出）+ 渐变矩形 + 菱形指示器，共 6 维双极维度。
- 头部/尾部：品牌名、玩家名、ELO 数值、段位徽章（按 Gold/Silver/Bronze/Platinum/Diamond 映射到不同色值）、平台标识、来源链接。
- 国际化：所有文案通过 t(lang, key) 从 i18n/*.json 读取，渲染时动态注入 SVG <text>。

### 4. 开发者应遵循的规则
- 新增颜色：在 render.rs 顶部常量区添加，不要散落硬编码十六进制字符串。
- 新增布局：复制现有 render_landscape/render_portrait 模板，保持 header/footer/section_label 调用一致；如需新尺寸，同步调整注释中的 viewBox 与间距计算。
- 新增光谱维度：在 metrics.rs 的 PlayerMetrics.spectrum 结构体中添加字段，在 render_*.rs 的 pairs 数组追加一行，并在 i18n/en.json、zh-CN.json、zh-TW.json 各补一个 key。
- 字体替换：只允许替换 assets/fonts/*.ttf，且需保证嵌入字体族名仍为 Noto Sans CJK SC；切勿用 .woff2 覆盖 .ttf。
- 字号与间距：横版与竖版的字体大小已在函数内集中声明，修改时应成对更新两处布局，避免两张卡片的视觉不一致。
- SVG 安全：用户可控文本一律经 svg_escape 转义后再传入 svg_text，禁止直接拼接原始字符串。