#!/usr/bin/env python3
"""一次性脚本：把 data/maps/*.jpg 压缩到 JPEG q82，长边 ≤1600px。

- 18 张 .jpg 实际是 PNG（透明通道无用）→ 转 RGB JPEG 体积降 10~20 倍
- 2 张真 JPEG 也重新编码一次（无害，体积略增或基本持平）
- 直接覆盖原文件（原地原子写：先写 .tmp 再 os.replace）
- 生成 docs/maps-compression-report.md 对比表

不依赖任何第三方包，仅 PIL（Pillow）。
"""
from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

# 路径以脚本所在仓库根为基准
ROOT = Path(__file__).resolve().parent.parent
MAPS_DIR = ROOT / "data" / "maps"
DOCS_REPORT = ROOT / "docs" / "maps-compression-report.md"
MAX_SIDE = 1600
QUALITY = 82


def compress_one(p: Path) -> tuple[int, int, int, int] | None:
    """压缩单张图，返回 (orig_w, orig_h, size_in, size_out)；失败返回 None。"""
    size_in = p.stat().st_size
    try:
        with Image.open(p) as im:
            orig_w, orig_h = im.size
            if im.mode != "RGB":
                im = im.convert("RGB")
            w, h = im.size
            if max(w, h) > MAX_SIDE:
                im.thumbnail((MAX_SIDE, MAX_SIDE), Image.LANCZOS)
            tmp = p.with_suffix(".jpg.tmp")
            im.save(
                tmp,
                "JPEG",
                quality=QUALITY,
                optimize=True,
                progressive=True,
            )
            tmp.replace(p)
    except Exception as e:
        # 清理可能残留的 .tmp；保留原文件不动
        tmp = p.with_suffix(".jpg.tmp")
        if tmp.exists():
            tmp.unlink()
        print(f"!! 跳过 {p.name}: {e}", file=sys.stderr)
        return None
    size_out = p.stat().st_size
    return orig_w, orig_h, size_in, size_out


def main() -> int:
    if not MAPS_DIR.is_dir():
        print(f"!! 找不到 {MAPS_DIR}", file=sys.stderr)
        return 1

    rows: list[tuple[str, int, int, int, int]] = []  # name, w, h, sin, sout
    skipped: list[tuple[str, str]] = []  # (name, error)
    total_in = total_out = 0
    for p in sorted(MAPS_DIR.glob("*.jpg")):
        result = compress_one(p)
        if result is None:
            skipped.append((p.name, "PIL 无法解码（文件损坏或非图像）"))
            continue
        orig_w, orig_h, sin, sout = result
        rows.append((p.name, orig_w, orig_h, sin, sout))
        total_in += sin
        total_out += sout
        ratio = (100 * sout // sin) if sin else 0
        print(f"{p.name}: {orig_w}x{orig_h}  {sin//1024} KB → {sout//1024} KB ({ratio}%)")

    DOCS_REPORT.parent.mkdir(parents=True, exist_ok=True)
    lines = [
        "# 地图图片压缩报告\n",
        f"由 `scripts/optimize_maps.py` 生成。规范：JPEG q82、长边 ≤{MAX_SIDE}px、RGB 模式、progressive + optimize。\n",
        "| 文件 | 尺寸 | 原大小 | 新大小 | 压缩后占比 |",
        "|---|---|---|---|---|",
    ]
    for name, w, h, sin, sout in rows:
        ratio = (100 * sout // sin) if sin else 0
        lines.append(f"| {name} | {w}×{h} | {sin//1024} KB | {sout//1024} KB | {ratio}% |")
    if total_in:
        overall = 100 * total_out // total_in
        lines.append("")
        lines.append(
            f"**总计**: {total_in//1024//1024} MB → {total_out//1024//1024} MB "
            f"(压缩后占原 {overall}%, 节省 {100 - overall}%)"
        )
    if skipped:
        lines.append("")
        lines.append("## 跳过的文件")
        for name, err in skipped:
            lines.append(f"- `{name}`: {err}")
        lines.append("\n> 跳过的文件**保持原状未修改**，需手动处理后再次运行脚本。")
    DOCS_REPORT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print()
    print(f"总计: {total_in//1024//1024} MB → {total_out//1024//1024} MB")
    if skipped:
        print(f"跳过 {len(skipped)} 张损坏文件（保持原状）: {', '.join(n for n, _ in skipped)}")
    print(f"报告: {DOCS_REPORT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())