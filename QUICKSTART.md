# 快速开始指南

## 项目概述

这是一个用 Rust 编写的 OCRmyPDF 实现，可以为扫描的 PDF 文件添加 OCR 文本层，使其可搜索。

## 项目结构

```
ocrmypdf-rs/
├── Cargo.toml              # 项目配置和依赖
├── README.md               # 项目说明文档
├── QUICKSTART.md           # 快速开始指南
└── src/
    ├── main.rs             # 程序入口
    ├── cli.rs              # 命令行参数解析
    ├── processor.rs        # 主处理逻辑
    ├── error.rs            # 错误处理
    ├── utils.rs            # 工具函数
    ├── image_processor.rs  # 图像处理模块
    ├── pdf/                # PDF 处理模块
    │   ├── mod.rs
    │   ├── reader.rs       # PDF 读取器
    │   ├── writer.rs       # PDF 写入器
    │   └── metadata.rs     # PDF 元数据
    └── ocr/                # OCR 模块
        ├── mod.rs
        └── tesseract.rs    # Tesseract OCR 引擎
```

## 系统要求

### 必需的外部依赖

在编译和运行之前，需要安装以下外部工具：

#### Linux (Debian/Ubuntu)
```bash
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    pkg-config \
    ghostscript \
    tesseract-ocr \
    libtesseract-dev \
    libleptonica-dev
```

#### macOS
```bash
brew install ghostscript tesseract
```

### Rust 工具链

确保已安装 Rust（推荐最新稳定版）：
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## 编译项目

### 开发模式（快速编译）
```bash
cargo build
```

### 发布模式（优化性能）
```bash
cargo build --release
```

编译后的二进制文件位于 `target/release/ocrmypdf`

## 基本使用

### 1. 为 PDF 添加 OCR

```bash
# 基本用法
./target/release/ocrmypdf input.pdf output.pdf

# 指定语言（例如中文）
./target/release/ocrmypdf -l chi_sim input.pdf output.pdf

# 多语言支持
./target/release/ocrmypdf -l eng+chi_sim input.pdf output.pdf
```

### 2. 高级选项

```bash
# 生成 PDF/A 格式（长期归档）
./target/release/ocrmypdf --output-type pdfa input.pdf output.pdf

# 去歪斜和清理图像
./target/release/ocrmypdf --deskew --clean input.pdf output.pdf

# 使用多个 CPU 核心
./target/release/ocrmypdf --jobs 4 input.pdf output.pdf

# 设置 DPI（更高质量）
./target/release/ocrmypdf --dpi 600 input.pdf output.pdf

# 跳过已有文本的页面
./target/release/ocrmypdf --skip-text input.pdf output.pdf

# 强制对所有页面进行 OCR
./target/release/ocrmypdf --force-ocr input.pdf output.pdf
```

### 3. 设置元数据

```bash
./target/release/ocrmypdf \
    --title "我的文档" \
    --author "张三" \
    --subject "主题" \
    --keywords "关键词1,关键词2" \
    input.pdf output.pdf
```

### 4. 查看帮助

```bash
./target/release/ocrmypdf --help
```

## 支持的语言

OCRmyPDF-rs 支持 Tesseract 支持的所有语言。常见语言代码：

- `eng` - 英语
- `chi_sim` - 简体中文
- `chi_tra` - 繁体中文
- `jpn` - 日语
- `kor` - 韩语
- `fra` - 法语
- `deu` - 德语
- `spa` - 西班牙语
- `rus` - 俄语
- `ara` - 阿拉伯语

要使用特定语言，需要安装相应的语言包。

### 安装中文语言包

#### Ubuntu/Debian
```bash
sudo apt-get install tesseract-ocr-chi-sim
```

#### macOS
```bash
brew install tesseract-lang
```

## 性能优化建议

1. **使用多核处理**：`--jobs 0` 自动检测并使用所有 CPU 核心
2. **调整 DPI**：
   - 200-300 DPI：速度快，适合普通文档
   - 400-600 DPI：质量高，适合精细文档
3. **跳过已有文本的页面**：使用 `--skip-text` 避免重复 OCR
4. **选择性预处理**：只在需要时使用 `--deskew` 和 `--clean`

## 常见问题

### Q: 编译时提示找不到 tesseract 或 ghostscript
A: 请确保已安装这些外部依赖，并且它们在 PATH 中可用。

### Q: OCR 识别不准确
A: 尝试：
- 提高 DPI（`--dpi 600`）
- 使用正确的语言包
- 启用图像清理（`--clean`）
- 启用去歪斜（`--deskew`）

### Q: 处理速度慢
A: 尝试：
- 使用更多 CPU 核心（`--jobs 8`）
- 降低 DPI（如果质量可接受）
- 使用 `--skip-text` 跳过已有文本的页面

### Q: 输出文件太大
A: 尝试：
- 使用 `--optimize` 选项
- 降低 DPI
- 使用 PDF/A-2 而非 PDF/A-1

## 当前限制

这是初始版本，以下功能尚未完全实现：

1. **图像转 PDF**：暂不支持直接将图片转换为 PDF
2. **精确文字定位**：OCR 文本层的定位是简化的
3. **完整的 PDF/A 支持**：PDF/A 转换是基础实现
4. **高级图像处理**：去歪斜和清理算法是占位符实现

这些功能将在后续版本中完善。

## 开发计划

- [ ] 实现 HOCR 解析以精确定位文本
- [ ] 完善图像去歪斜算法
- [ ] 添加图像压缩和优化
- [ ] 支持图片输入（JPG, PNG 等）
- [ ] 完整的 PDF/A 合规性
- [ ] 添加单元测试
- [ ] 性能基准测试
- [ ] 更多图像处理选项

## 贡献代码

欢迎提交 Issue 和 Pull Request！

## 许可证

Mozilla Public License 2.0 (MPL-2.0)

## 致谢

本项目灵感来源于优秀的 [OCRmyPDF](https://github.com/ocrmypdf/OCRmyPDF) Python 项目。
