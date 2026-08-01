# 地图图片压缩报告

由 `scripts/optimize_maps.py` 生成。规范：JPEG q82、长边 ≤1600px、RGB 模式、progressive + optimize。

| 文件 | 尺寸 | 原大小 | 新大小 | 压缩后占比 |
|---|---|---|---|---|
| aolai.jpg | 1600×1080 | 419 KB | 419 KB | 99% |
| baoxiang.jpg | 866×650 | 171 KB | 170 KB | 99% |
| beiju.jpg | 1056×781 | 142 KB | 142 KB | 99% |
| changshou.jpg | 427×554 | 76 KB | 75 KB | 99% |
| datang.jpg | 854×160 | 47 KB | 47 KB | 99% |
| diyu3.jpg | 589×441 | 53 KB | 53 KB | 99% |
| haidi.jpg | 581×439 | 54 KB | 54 KB | 98% |
| huaguo.jpg | 781×589 | 105 KB | 105 KB | 99% |
| jiangnan.jpg | 1600×1200 | 405 KB | 405 KB | 99% |
| jianye.jpg | 1600×800 | 385 KB | 384 KB | 99% |
| nuwa.jpg | 866×581 | 105 KB | 105 KB | 99% |
| nvercun.jpg | 864×972 | 271 KB | 270 KB | 99% |
| putuoshan.jpg | 845×631 | 142 KB | 142 KB | 99% |
| qilin.jpg | 1002×685 | 124 KB | 124 KB | 99% |
| tiangong.jpg | 1175×781 | 184 KB | 184 KB | 99% |
| wanzi.jpg | 272×537 | 47 KB | 46 KB | 99% |
| wuzhuangguan.jpg | 1002×741 | 133 KB | 133 KB | 100% |
| xiliang.jpg | 585×452 | 70 KB | 70 KB | 99% |
| zhuzi.jpg | 691×441 | 94 KB | 93 KB | 99% |

**总计**: 2 MB → 2 MB (压缩后占原 99%, 节省 1%)

## 跳过的文件
- `boyue.jpg`: PIL 无法解码（文件损坏或非图像）

> 跳过的文件**保持原状未修改**，需手动处理后再次运行脚本。
