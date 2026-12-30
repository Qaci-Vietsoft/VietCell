"""Sinh big.csv 10 000 dòng cho L1_vung_lon: python -I gen_big.py <đường dẫn big.csv>."""
import sys
with open(sys.argv[1], "w", encoding="utf-8", newline="\n") as f:
    for i in range(10000):
        f.write(f"Phường {i:05d};{i};Phường {i+5000:05d};{2*(i+5000)}\n")
