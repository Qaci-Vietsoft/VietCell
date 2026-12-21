"""Xuất docs/huong-dan-su-dung/README.md thành PDF cho người dùng cuối.

Cần: Python 3, `pip install markdown pymdown-extensions`, Google Chrome hoặc Microsoft Edge.
Chạy từ gốc repo:  python docs/huong-dan-su-dung/xuat-pdf.py
Kết quả: docs/huong-dan-su-dung/HuongDanSuDung-VietCell.pdf
"""

import datetime
import html
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

import markdown

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
SOURCE = HERE / "README.md"
OUTPUT = HERE / "HuongDanSuDung-VietCell.pdf"
FONTS = ROOT / "assets" / "fonts"

BROWSERS = [
    os.environ.get("CHROME", ""),
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    "google-chrome",
    "chromium",
    "msedge",
]

# Sơ đồ Mermaid không hiển thị được khi in; thay bằng sơ đồ HTML tương đương.
FLOW = """
<div class="flow">
  <span>Tải ZIP từ Releases</span><b>→</b><span>Giải nén toàn bộ</span><b>→</b>
  <span>Mở vietcell.exe</span><b>→</b>
  <span>Có tệp sẵn? <em>Có:</em> Tệp → Mở tệp<br><em>Chưa:</em> Tệp → Tạo sổ tính / Tạo từ mẫu</span>
  <b>→</b><span>Nhập, tính toán, định dạng</span><b>→</b><span>Ctrl+S lưu XLSX</span>
</div>
"""

CSS = """
@font-face { font-family: "Be Vietnam Pro"; src: url("FONTDIR/BeVietnamPro-Regular.ttf"); font-weight: 400; }
@font-face { font-family: "Be Vietnam Pro"; src: url("FONTDIR/BeVietnamPro-SemiBold.ttf"); font-weight: 600 700; }
@page { size: A4; margin: 18mm 16mm 18mm 16mm;
  @bottom-center { content: "Hướng dẫn sử dụng VietCell  ·  Trang " counter(page) " / " counter(pages);
                   font: 8.5pt "Be Vietnam Pro", sans-serif; color: #667; } }
@page :first { @bottom-center { content: none; } }
html { font: 10.5pt/1.55 "Be Vietnam Pro", "Segoe UI", sans-serif; color: #1d2430; }
body { margin: 0; }
h1, h2, h3 { font-weight: 600; color: #0f5132; line-height: 1.25; break-after: avoid; }
h1 { font-size: 22pt; margin: 0 0 8pt; }
h2 { font-size: 15pt; margin: 0 0 8pt; padding-bottom: 4pt; border-bottom: 2px solid #1e7a4a;
     break-before: page; }
h3 { font-size: 12pt; margin: 14pt 0 6pt; }
p, li { orphans: 3; widows: 3; }
a { color: #1a5fb4; text-decoration: none; }
code { font-family: Consolas, "Cascadia Mono", monospace; font-size: 9pt; background: #f1f4f2;
       padding: 0 3px; border-radius: 3px; }
pre { background: #f1f4f2; border: 1px solid #d6dfd9; border-radius: 6px; padding: 7pt 9pt;
      white-space: pre-wrap; break-inside: avoid; }
pre code { background: none; padding: 0; }
table { border-collapse: collapse; width: 100%; margin: 6pt 0 10pt; font-size: 9.5pt; }
th, td { border: 1px solid #cfd8d3; padding: 4pt 6pt; vertical-align: top; text-align: left; }
th { background: #e6f2ea; font-weight: 600; }
tr { break-inside: avoid; }
img { max-width: 100%; border: 1px solid #cfd8d3; border-radius: 4px; display: block;
      margin: 6pt auto 10pt; break-inside: avoid; }
blockquote { margin: 8pt 0; padding: 6pt 10pt; border-left: 4px solid #1e7a4a;
             background: #f2f8f4; border-radius: 0 6px 6px 0; break-inside: avoid; }
blockquote.warn { border-left-color: #c77700; background: #fff6e6; }
blockquote p { margin: 3pt 0; }
hr { display: none; }
.flow { display: flex; flex-wrap: wrap; align-items: center; gap: 4pt; margin: 8pt 0 12pt; }
.flow span { border: 1px solid #1e7a4a; border-radius: 6px; padding: 4pt 7pt; background: #f2f8f4;
             font-size: 9pt; }
.flow b { color: #1e7a4a; }
.cover { height: 250mm; display: flex; flex-direction: column; justify-content: center;
         break-after: page; }
.cover h1 { font-size: 30pt; margin-bottom: 4pt; }
.cover .sub { font-size: 13pt; color: #445; margin-bottom: 18pt; }
.cover .meta { font-size: 9.5pt; color: #667; margin-top: 14pt; }
.toc h2 { break-before: avoid; }
.toc ol { font-size: 11pt; line-height: 1.9; }
"""


def slug(text: str) -> str:
    """Tạo id giống GitHub để các liên kết `#...` trong README vẫn đúng."""
    text = re.sub(r"<[^>]+>", "", text).strip().lower()
    return re.sub(r"[^\w\- ]", "", text).replace(" ", "-")


def find_browser() -> str:
    for candidate in BROWSERS:
        if candidate and (os.path.isfile(candidate) or shutil.which(candidate)):
            return candidate
    sys.exit("Không tìm thấy Chrome/Edge; đặt biến môi trường CHROME trỏ tới trình duyệt.")


def build_html() -> str:
    text = SOURCE.read_text(encoding="utf-8")
    # Bỏ khung giới thiệu bản PDF: chỉ có nghĩa khi đọc trên GitHub.
    text = re.sub(r"> 📄 \*\*Bản PDF.*?\n\n", "", text, count=1, flags=re.S)
    # GitHub hiểu danh sách ngay sau một dòng chữ trong khung trích dẫn; Python-Markdown cần
    # một dòng trống trước danh sách.
    lines = []
    for line in text.split("\n"):
        prev = lines[-1] if lines else ""
        if (line.startswith("> - ") and prev.startswith("> ")
                and not prev.startswith("> - ") and not prev.startswith(">   ")):
            lines.append(">")
        lines.append(line)
    text = "\n".join(lines)
    text = re.sub(r"```mermaid\n.*?```\n", "<!--FLOW-->\n", text, flags=re.S)
    # Liên kết tới tệp khác trong repo không mở được từ PDF: giữ chữ, bỏ liên kết.
    text = re.sub(r"\[([^\]]+)\]\((?!#|https?:|images/)[^)]+\)", r"\1", text)
    title, _, rest = text.partition("\n")
    # Bỏ mục lục gốc (dạng liên kết); bản PDF có mục lục riêng và bookmark.
    rest = re.sub(r"## Mục lục\n.*?\n---\n", "", rest, count=1, flags=re.S)
    body = markdown.markdown(
        rest,
        extensions=["tables", "pymdownx.superfences", "toc", "sane_lists"],
        extension_configs={"toc": {"slugify": lambda value, sep: slug(value)}},
    )
    body = body.replace("<p><!--FLOW--></p>", FLOW).replace("<!--FLOW-->", FLOW)
    body = re.sub(r"<blockquote>(\s*<p>(?:<strong>)?⚠️)", r'<blockquote class="warn">\1', body)
    body = body.replace('src="images/', f'src="{(HERE / "images").as_uri()}/')
    headings = re.findall(r'<h2 id="([^"]+)">(.*?)</h2>', body)
    toc = "".join(f'<li><a href="#{i}">{re.sub(r"^\d+\. ", "", t)}</a></li>' for i, t in headings)
    today = datetime.date.today().strftime("%d/%m/%Y")
    cover = f"""
<section class="cover">
  <h1>{html.escape(title.lstrip('# '))}</h1>
  <div class="sub">Bảng tính tiếng Việt cho giáo viên, kế toán và nhân viên văn phòng</div>
  <img src="{(HERE / 'images' / 'man-hinh-chinh.png').as_uri()}" alt="Màn hình chính VietCell">
  <div class="meta">Bản PDF xuất ngày {today} từ docs/huong-dan-su-dung/README.md.<br>
  Ảnh chụp từ app thật; dữ liệu trong ảnh là tên giả.</div>
</section>
<section class="toc"><h2>Mục lục</h2><ol>{toc}</ol></section>
"""
    css = CSS.replace("FONTDIR", FONTS.as_uri())
    return (f'<!DOCTYPE html><html lang="vi"><head><meta charset="utf-8">'
            f"<title>Hướng dẫn sử dụng VietCell</title><style>{css}</style></head>"
            f"<body>{cover}{body}</body></html>")


def main() -> None:
    browser = find_browser()
    with tempfile.TemporaryDirectory() as tmp:
        page = pathlib.Path(tmp) / "huong-dan.html"
        page.write_text(build_html(), encoding="utf-8")
        subprocess.run(
            [browser, "--headless=new", "--disable-gpu", "--no-pdf-header-footer",
             "--generate-pdf-document-outline", "--allow-file-access-from-files",
             f"--user-data-dir={pathlib.Path(tmp) / 'profile'}",
             f"--print-to-pdf={OUTPUT}", page.as_uri()],
            check=True, capture_output=True, timeout=180,
        )
    print(f"Đã xuất {OUTPUT.relative_to(ROOT)} ({OUTPUT.stat().st_size // 1024} KB)")


if __name__ == "__main__":
    main()
