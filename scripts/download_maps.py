"""下载叶子猪 CDN 上的梦幻西游地图图片。运行一次即可。"""
import os
import urllib.request

CDN_BASE = "http://w1.cdn.yzz.cn/xyq/special/tools/img/maps/"
HEADERS = {"Referer": "http://xyq.yzz.cn/"}

MAP_FILES = {
    "jianye.jpg": "og_jianye_new.jpg",
    "aolai.jpg": "og_aolaiguo_new.jpg",
    "nvercun.jpg": "og_nvercun.png",
    "jiangnan.jpg": "og_jiangnanyewai.png",
    "putuoshan.jpg": "og_putuoshan.png",
    "wuzhuangguan.jpg": "og_wuzhuangguan.png",
    "xiliang.jpg": "og_xiliangnvguo.png",
    "baoxiang.jpg": "og_baoxiangguo.png",
    "zhuzi.jpg": "og_zhuziguo.png",
    "datang.jpg": "og_datangjingwai.png",
    "changshou.jpg": "og_changshoucun.png",
    "diyu3.jpg": "og_diyumigongsanceng.png",
    "nuwa.jpg": "og_nvwashenji.png",
    "huaguo.jpg": "og_huaguoshan.png",
    "haidi.jpg": "og_haidimigong.png",
    "qilin.jpg": "og_qilinshan.png",
    "beiju.jpg": "og_beijuluzhou.png",
    "wanzi.jpg": "og_wanzishan.png",
    "boyue.jpg": "og_boyuedong.png",
    "tiangong.jpg": "og_tiangong.png",
}

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "data", "maps")
os.makedirs(OUT_DIR, exist_ok=True)

for local_name, cdn_name in MAP_FILES.items():
    url = CDN_BASE + cdn_name
    out_path = os.path.join(OUT_DIR, local_name)
    if os.path.exists(out_path):
        print(f"  SKIP {local_name} (exists)")
        continue
    print(f"  downloading {local_name} ...", end=" ", flush=True)
    req = urllib.request.Request(url, headers=HEADERS)
    try:
        with urllib.request.urlopen(req, timeout=15) as resp:
            data = resp.read()
            with open(out_path, "wb") as f:
                f.write(data)
            print(f"OK ({len(data)} bytes)")
    except Exception as e:
        print(f"FAIL: {e}")

print("Done.")
