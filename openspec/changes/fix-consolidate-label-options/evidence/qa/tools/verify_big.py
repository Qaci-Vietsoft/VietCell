"""Kiểm L1.csv (kết quả hợp nhất 10 000 + 10 000 dòng) và L1_hoantac.csv: python -I verify_big.py <thư mục>."""
import csv, os, sys
sys.stdout.reconfigure(encoding="utf-8")
d = sys.argv[1]
rows = list(csv.reader(open(os.path.join(d, "L1.csv"), encoding="utf-8-sig"), delimiter=";"))
res, order = {}, []
for r in rows:
    if len(r) > 6 and r[5]:
        res[r[5]] = float(r[6].replace(",", ".")); order.append(r[5])
exp = {}
for i in range(10000):
    exp[f"Phường {i:05d}"] = exp.get(f"Phường {i:05d}", 0) + i
    k = i + 5000; exp[f"Phường {k:05d}"] = exp.get(f"Phường {k:05d}", 0) + 2 * k
print("số nhãn kết quả", len(res), "mong đợi", len(exp), "nhãn lặp", len(order) - len(set(order)))
bad = [k for k in exp if res.get(k) != exp[k]]
print("số nhãn sai giá trị", len(bad), bad[:5])
u = list(csv.reader(open(os.path.join(d, "L1_hoantac.csv"), encoding="utf-8-sig"), delimiter=";"))
src = list(csv.reader(open(os.path.join(d, "big.csv"), encoding="utf-8"), delimiter=";"))
print("sau hoàn tác: số cột lớn nhất", max(len(r) for r in u), "; hàng có dữ liệu ở F:G", sum(1 for r in u if len(r) > 5 and any(r[5:])))
print("sau hoàn tác: A:D trùng nguồn", len(u) == len(src) and all(u[i][:4] == src[i] for i in range(len(src))))
