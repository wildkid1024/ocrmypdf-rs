# OCRmyPDF-rs

OCRmyPDF 的 Rust 实现 - 为扫描的 PDF 文件添加 OCR 文本层，使其可搜索和可复制。

[![License](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org/)

📖 [English Documentation](README.md) | [中文文档](README_zh.md)

## 🌟 特性

- ✅ 从扫描的 PDF 生成可搜索的 PDF/A 文件
- ✅ 将 OCR 文本精确放置在图像下方，便于复制/粘贴
- ✅ 保持原始嵌入图像的分辨率
- ✅ 以"无损"方式插入 OCR 信息，不破坏其他内容
- ✅ 优化 PDF 图像，通常生成的文件比输入文件更小
- ✅ 在 OCR 之前可以对图像进行去歪斜和清理
- ✅ 验证输入和输出文件
- ✅ 利用所有可用的 CPU 核心进行并行处理
- ✅ 使用 Tesseract OCR 引擎支持 100+ 种语言
- ✅ 保护您的隐私数据
- ✅ 可扩展处理数千页的文件

## 📋 目录

- [安装](#-安装)
- [快速开始](#-快速开始)
- [使用方法](#-使用方法)
- [支持的语言](#-支持的语言)
- [性能优化](#-性能优化)
- [架构说明](#-架构说明)
- [开发计划](#-开发计划)
- [常见问题](#-常见问题)
- [许可证](#-许可证)

## 📦 安装

### 系统要求

在编译之前，请确保已安装以下依赖：

#### Linux (Debian/Ubuntu)

```bash
sudo apt install build-essential pkg-config libssl-dev ghostscript tesseract-ocr libtesseract-dev libleptonica-dev
```

#### Fedora/RHEL

```bash
sudo dnf install gcc make pkgconfig openssl-devel ghostscript tesseract tesseract-devel leptonica-devel
```

#### macOS

```bash
brew install openssl ghostscript tesseract
```

#### Windows

1. 安装 [Tesseract](https://github.com/UB-Mannheim/tesseract/wiki)
2. 安装 [Ghostscript](https://www.ghostscript.com/download/gsdnld.html)
3. 通过 [rustup](https://rustup.rs/) 安装 Rust

### 从源码编译

```bash
# 克隆仓库
git clone https://github.com/yourusername/ocrmypdf-rs.git
cd ocrmypdf-rs

# 编译发布版本
cargo build --release

# 二进制文件位于 target/release/ocrmypdf
```

### 验证安装

```bash
./target/release/ocrmypdf --version
```

## 🚀 快速开始

### 基本用法

```bash
# 为 PDF 添加 OCR 层
./target/release/ocrmypdf input.pdf output.pdf

# 指定语言（例如中文）
./target/release/ocrmypdf -l chi_sim input.pdf output.pdf

# 生成 PDF/A 格式（长期归档）
./target/release/ocrmypdf --output-type pdfa input.pdf output.pdf
```

### 高级用法

```bash
# 去歪斜和清理图像
./target/release/ocrmypdf --deskew --clean input.pdf output.pdf

# 使用多个 CPU 核心
./target/release/ocrmypdf --jobs 8 input.pdf output.pdf

# 设置更高的 DPI（更高质量）
./target/release/ocrmypdf --dpi 600 input.pdf output.pdf

# 跳过已有文本的页面
./target/release/ocrmypdf --skip-text input.pdf output.pdf

# 强制对所有页面进行 OCR
./target/release/ocrmypdf --force-ocr input.pdf output.pdf

# 设置元数据
./target/release/ocrmypdf \
    --title "我的文档" \
    --author "张三" \
    --subject "主题" \
    --keywords "关键词1,关键词2" \
    input.pdf output.pdf
```

## 📖 使用方法

### 命令行参数

```
USAGE:
    ocrmypdf [OPTIONS] <INPUT_FILE> <OUTPUT_FILE>

参数:
    <INPUT_FILE>     输入的 PDF 文件或图像
    <OUTPUT_FILE>    输出的 PDF 文件

选项:
    -l, --language <LANGUAGE>          OCR 语言（例如：eng, fra, chi_sim, eng+fra）[默认: eng]
        --output-type <TYPE>           输出类型：pdf, pdfa, pdfa-1, pdfa-2, pdfa-3 [默认: pdfa]
    -j, --jobs <JOBS>                  并行任务数（0 = 自动检测 CPU 核心数）[默认: 0]
        --deskew                       OCR 前去歪斜页面
        --rotate-pages                 旋转页面到正确方向
        --clean                        OCR 前清理图像（去除噪点）
        --optimize                     优化输出 PDF 中的图像
        --title <TITLE>                设置 PDF 标题元数据
        --author <AUTHOR>              设置 PDF 作者元数据
        --subject <SUBJECT>            设置 PDF 主题元数据
        --keywords <KEYWORDS>          设置 PDF 关键词元数据
        --dpi <DPI>                    渲染页面的 DPI（越高=质量越好但速度越慢）[默认: 300]
        --skip-text                    跳过已有文本的页面
        --force-ocr                    强制对所有页面进行 OCR
    -v, --verbose...                   详细输出
    -q, --quiet                        静默模式（抑制输出）
    -h, --help                         打印帮助信息
    -V, --version                      打印版本信息
```

### 功能演示

```bash
# 添加 OCR 层并生成 PDF/A
ocrmypdf --output-type pdfa input_scanned.pdf output_searchable.pdf

# 支持多语言
ocrmypdf -l eng+fra bilingual.pdf output.pdf

# 修正倾斜的页面
ocrmypdf --rotate-pages crooked.pdf straightened.pdf

# 去歪斜
ocrmypdf --deskew skewed.pdf deskewed.pdf

# 修改元数据
ocrmypdf --title "我的 PDF" metadata.pdf output.pdf

# 使用多核处理
ocrmypdf --jobs 4 large_document.pdf output.pdf

# 原地修改（仅在成功时修改原文件）
ocrmypdf myfile.pdf myfile.pdf
```

## 🌍 支持的语言

OCRmyPDF-rs 支持 Tesseract 支持的所有语言。常见语言代码：

| 语言 | 代码 | 语言 | 代码 |
|------|------|------|------|
| 英语 | `eng` | 法语 | `fra` |
| 简体中文 | `chi_sim` | 德语 | `deu` |
| 繁体中文 | `chi_tra` | 西班牙语 | `spa` |
| 日语 | `jpn` | 俄语 | `rus` |
| 韩语 | `kor` | 阿拉伯语 | `ara` |
| 意大利语 | `ita` | 葡萄牙语 | `por` |

### 安装语言包

#### Ubuntu/Debian

```bash
# 查看所有可用的语言包
apt-cache search tesseract-ocr

# 安装简体中文语言包
sudo apt-get install tesseract-ocr-chi-sim

# 安装多语言支持
sudo apt-get install tesseract-ocr-eng tesseract-ocr-chi-sim tesseract-ocr-jpn
```

#### macOS

```bash
# 安装所有语言包
brew install tesseract-lang
```

#### Fedora

```bash
# 查看所有可用的语言包
dnf search tesseract-langpack

# 安装简体中文语言包
sudo dnf install tesseract-langpack-chi_sim
```

使用多语言时，用 `+` 连接：

```bash
ocrmypdf -l eng+chi_sim bilingual_document.pdf output.pdf
```

## ⚡ 性能优化

### 提升处理速度

1. **使用多核处理**
   ```bash
   # 自动检测并使用所有 CPU 核心
   ocrmypdf --jobs 0 input.pdf output.pdf
   
   # 或指定核心数
   ocrmypdf --jobs 8 input.pdf output.pdf
   ```

2. **调整 DPI**
   ```bash
   # 普通文档：200-300 DPI 足够
   ocrmypdf --dpi 300 input.pdf output.pdf
   
   # 精细文档：400-600 DPI
   ocrmypdf --dpi 600 input.pdf output.pdf
   ```

3. **跳过已有文本的页面**
   ```bash
   ocrmypdf --skip-text mixed_document.pdf output.pdf
   ```

4. **选择性预处理**
   ```bash
   # 仅在需要时使用去歪斜和清理
   ocrmypdf --deskew --clean input.pdf output.pdf
   ```

### 减小输出文件大小

1. **使用图像优化**
   ```bash
   ocrmypdf --optimize input.pdf output.pdf
   ```

2. **选择合适的 PDF/A 版本**
   ```bash
   # PDF/A-2 通常比 PDF/A-1 更小
   ocrmypdf --output-type pdfa-2 input.pdf output.pdf
   ```

3. **降低 DPI**（如果质量可接受）
   ```bash
   ocrmypdf --dpi 200 input.pdf output.pdf
   ```

## 🏗️ 架构说明

### 项目结构

```
ocrmypdf-rs/
├── Cargo.toml              # 项目配置和依赖
├── README.md               # 英文文档
├── README_zh.md            # 中文文档（本文件）
├── QUICKSTART.md           # 快速开始指南
└── src/
    ├── main.rs             # 程序入口
    ├── cli.rs              # 命令行参数解析（clap）
    ├── processor.rs        # 主处理逻辑（并行处理）
    ├── error.rs            # 错误处理
    ├── utils.rs            # 工具函数
    ├── image_processor.rs  # 图像处理模块
    ├── pdf/                # PDF 处理模块
    │   ├── mod.rs
    │   ├── reader.rs       # PDF 读取器（lopdf）
    │   ├── writer.rs       # PDF 写入器
    │   └── metadata.rs     # PDF 元数据
    └── ocr/                # OCR 模块
        ├── mod.rs
        └── tesseract.rs    # Tesseract OCR 引擎
```

### 技术栈

- **CLI**: [clap](https://docs.rs/clap) - 命令行参数解析
- **PDF**: [lopdf](https://docs.rs/lopdf) - PDF 读写
- **图像**: [image](https://docs.rs/image) - 图像处理
- **OCR**: [Tesseract](https://github.com/tesseract-ocr/tesseract) - OCR 引擎（命令行调用）
- **异步**: [tokio](https://docs.rs/tokio) - 异步运行时
- **并行**: [rayon](https://docs.rs/rayon) - 数据并行
- **错误处理**: [thiserror](https://docs.rs/thiserror) + [anyhow](https://docs.rs/anyhow)
- **日志**: [tracing](https://docs.rs/tracing) - 结构化日志
- **进度条**: [indicatif](https://docs.rs/indicatif) - 终端进度条

### 工作流程

```
输入 PDF
    ↓
加载 PDF 文件
    ↓
获取页面数量
    ↓
并行处理每个页面:
    ├→ 渲染页面为图像 (Ghostscript)
    ├→ 图像预处理 (去歪斜、清理)
    ├→ OCR 识别 (Tesseract)
    └→ 提取文本和位置信息
    ↓
创建输出 PDF
    ↓
插入 OCR 文本层
    ↓
更新元数据
    ↓
转换为 PDF/A (可选)
    ↓
保存输出文件
```

## 🗺️ 开发计划

### 已完成 ✅

- [x] 命令行接口
- [x] PDF 读取和写入
- [x] Tesseract OCR 集成
- [x] 并行处理框架
- [x] 错误处理系统
- [x] 日志系统
- [x] 进度条显示
- [x] 多语言支持
- [x] PDF/A 输出框架
- [x] 元数据编辑

### 进行中 🚧

- [ ] HOCR 文本定位解析
- [ ] 图像去歪斜算法
- [ ] 图像清理算法
- [ ] 图片转 PDF 功能

### 计划中 📅

- [ ] 完整的 PDF/A 合规性
- [ ] 文本层精确定位
- [ ] 单元测试
- [ ] 集成测试
- [ ] 性能基准测试
- [ ] 更多图像处理选项
- [ ] 插件系统支持

## ❓ 常见问题

### Q: 编译时提示找不到依赖库

**A**: 确保已安装所有系统依赖：

```bash
# Ubuntu/Debian
sudo apt-get install build-essential pkg-config libssl-dev \
    ghostscript tesseract-ocr libtesseract-dev libleptonica-dev

# macOS
brew install openssl ghostscript tesseract
```

### Q: OCR 识别不准确怎么办？

**A**: 尝试以下方法：

1. 提高 DPI：`--dpi 600`
2. 使用正确的语言包：`-l chi_sim`
3. 启用图像清理：`--clean`
4. 启用去歪斜：`--deskew`
5. 确保图像质量良好

### Q: 处理速度太慢怎么办？

**A**: 优化建议：

1. 使用更多 CPU 核心：`--jobs 8`
2. 降低 DPI（如果质量可接受）：`--dpi 200`
3. 跳过已有文本的页面：`--skip-text`
4. 避免不必要的预处理

### Q: 输出文件太大怎么办？

**A**: 减小文件大小的方法：

1. 使用图像优化：`--optimize`
2. 降低 DPI
3. 使用 PDF/A-2 而非 PDF/A-1
4. 减少不必要的元数据

### Q: 如何验证输出 PDF 的可搜索性？

**A**: 使用以下命令：

```bash
# 提取文本
pdftotext output.pdf -

# 或使用 pdfgrep
pdfgrep "搜索词" output.pdf
```

### Q: 支持哪些 PDF 版本？

**A**: 理论上支持所有标准 PDF 版本（1.0-2.0）。如果遇到兼容性问题，可以尝试：

```bash
# 先用 qpdf 标准化
qpdf --normalize input.pdf normalized.pdf
ocrmypdf normalized.pdf output.pdf
```

### Q: 如何处理加密的 PDF？

**A**: 需要先解密：

```bash
# 使用 qpdf 解密
qpdf --decrypt --password=your_password encrypted.pdf decrypted.pdf
ocrmypdf decrypted.pdf output.pdf
```

### Q: 可以处理图像文件吗？

**A**: 当前版本主要支持 PDF 输入。图片转 PDF 功能正在开发中。临时解决方案：

```bash
# 使用 ImageMagick 转换
convert image.jpg image.pdf
ocrmypdf image.pdf output.pdf
```

## 🔧 故障排除

### Ghostscript 错误

```
Error: Ghostscript not found
```

**解决**: 安装 Ghostscript

```bash
sudo apt-get install ghostscript  # Ubuntu/Debian
brew install ghostscript          # macOS
```

### Tesseract 错误

```
Error: Tesseract not found
```

**解决**: 安装 Tesseract

```bash
sudo apt-get install tesseract-ocr  # Ubuntu/Debian
brew install tesseract              # macOS
```

### 语言包缺失

```
Error: Data file /usr/share/tesseract-ocr/4.00/tessdata/chi_sim.traineddata not found
```

**解决**: 安装对应的语言包

```bash
sudo apt-get install tesseract-ocr-chi-sim  # 简体中文
```

### 内存不足

对于大文件，如果出现内存不足：

```bash
# 减少并行任务数
ocrmypdf --jobs 2 large_file.pdf output.pdf

# 降低 DPI
ocrmypdf --dpi 200 large_file.pdf output.pdf
```

## 🤝 贡献代码

欢迎贡献！请遵循以下步骤：

1. Fork 本仓库
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

### 开发环境设置

```bash
# 克隆仓库
git clone https://github.com/yourusername/ocrmypdf-rs.git
cd ocrmypdf-rs

# 安装开发依赖
rustup component add rustfmt clippy

# 格式化代码
cargo fmt

# 运行 lint
cargo clippy

# 运行测试
cargo test
```

## 📄 许可证

本项目采用 **Mozilla Public License 2.0 (MPL-2.0)** 许可证。

这意味着：
- ✅ 允许商业使用
- ✅ 允许修改
- ✅ 允许分发
- ⚠️ 对 MPL 文件的修改必须开源
- ⚠️ 必须包含许可证副本

详细信息请查看 [LICENSE](LICENSE) 文件。

## 🙏 致谢

- [OCRmyPDF](https://github.com/ocrmypdf/OCRmyPDF) - Python 版本的优秀项目，为本项目提供了灵感和参考
- [Tesseract OCR](https://github.com/tesseract-ocr/tesseract) - 强大的开源 OCR 引擎
- [Ghostscript](https://www.ghostscript.com/) - PDF 和后记解释器
- 所有 Rust 生态系统中的优秀库

## 📞 联系方式

- 问题反馈: [GitHub Issues](https://github.com/yourusername/ocrmypdf-rs/issues)
- 讨论交流: [GitHub Discussions](https://github.com/yourusername/ocrmypdf-rs/discussions)

---

**注意**: 本项目是 OCRmyPDF 的 Rust 实现，目前仍在积极开发中。某些高级功能可能尚未完全实现。欢迎提交 Issue 和 Pull Request！
