#!/bin/bash

# OCRmyPDF-rs 测试演示脚本

set -e

echo "========================================="
echo "  OCRmyPDF-rs 测试演示"
echo "========================================="
echo ""

# 检查二进制文件
if [ ! -f "./target/release/ocrmypdf" ]; then
    echo "❌ 错误: 未找到编译后的二进制文件"
    echo "请先运行: cargo build --release"
    exit 1
fi

echo "✅ 二进制文件存在"
echo ""

# 显示版本信息
echo "1. 版本信息"
echo "-----------------------------------------"
./target/release/ocrmypdf --version
echo ""

# 显示帮助信息
echo "2. 帮助信息（前20行）"
echo "-----------------------------------------"
./target/release/ocrmypdf --help | head -20
echo ""

# 创建测试 PDF
echo "3. 创建测试 PDF 文件"
echo "-----------------------------------------"
cat > /tmp/test_ocr_page.ps << 'EOFPS'
%!PS
/Helvetica findfont 24 scalefont setfont
72 700 moveto
(OCR Test Document) show
/Helvetica findfont 16 scalefont setfont
72 650 moveto
(This is a test page for OCR processing.) show
72 620 moveto
(It contains multiple lines of text.) show
72 590 moveto
(The purpose is to test OCRmyPDF-rs.) show
showpage
EOFPS

ps2pdf /tmp/test_ocr_page.ps /tmp/test_input.pdf
echo "✅ 测试 PDF 已创建: /tmp/test_input.pdf"
ls -lh /tmp/test_input.pdf
echo ""

# 测试文件不存在错误
echo "4. 测试错误处理 - 文件不存在"
echo "-----------------------------------------"
if ./target/release/ocrmypdf /tmp/nonexistent.pdf /tmp/output.pdf 2>&1; then
    echo "❌ 应该报错但没有"
else
    echo "✅ 正确处理了文件不存在的错误"
fi
echo ""

# 检查依赖
echo "5. 检查外部依赖"
echo "-----------------------------------------"
echo -n "Ghostscript: "
if command -v gs &> /dev/null; then
    echo "✅ 已安装 (版本: $(gs --version))"
else
    echo "❌ 未安装"
fi

echo -n "Tesseract: "
if command -v tesseract &> /dev/null; then
    echo "✅ 已安装 (版本: $(tesseract --version | head -1))"
else
    echo "❌ 未安装（需要安装才能进行完整测试）"
fi
echo ""

# 尝试运行（可能会因为缺少 Tesseract 而失败）
echo "6. 尝试运行 OCR 处理"
echo "-----------------------------------------"
if command -v tesseract &> /dev/null; then
    echo "开始处理..."
    if ./target/release/ocrmypdf \
        -l eng \
        --dpi 300 \
        --output-type pdf \
        /tmp/test_input.pdf \
        /tmp/test_output.pdf 2>&1; then
        echo ""
        echo "✅ OCR 处理成功！"
        echo ""
        echo "输出文件:"
        ls -lh /tmp/test_output.pdf
        echo ""
        echo "可以使用以下命令查看结果:"
        echo "  pdftotext /tmp/test_output.pdf -"
    else
        echo "❌ OCR 处理失败"
    fi
else
    echo "⚠️  跳过实际 OCR 处理（Tesseract 未安装）"
    echo ""
    echo "要完成测试，请安装 Tesseract:"
    echo "  Ubuntu/Debian: sudo apt-get install tesseract-ocr tesseract-ocr-eng"
    echo "  macOS: brew install tesseract"
    echo ""
    echo "然后重新运行此脚本。"
fi
echo ""

# 显示项目结构
echo "7. 项目结构"
echo "-----------------------------------------"
tree -L 2 -I 'target|Cargo.lock' --dirsfirst || find . -type f -name "*.rs" | head -15
echo ""

# 编译信息
echo "8. 编译信息"
echo "-----------------------------------------"
echo "二进制文件大小:"
ls -lh target/release/ocrmypdf | awk '{print $5}'
echo ""
echo "编译模式: Release (优化)"
echo ""

echo "========================================="
echo "  测试演示完成"
echo "========================================="
echo ""
echo "下一步建议:"
echo "1. 安装 Tesseract OCR"
echo "2. 准备真实的扫描 PDF 文件"
echo "3. 运行完整的 OCR 处理测试"
echo "4. 验证输出 PDF 的可搜索性"
echo ""
