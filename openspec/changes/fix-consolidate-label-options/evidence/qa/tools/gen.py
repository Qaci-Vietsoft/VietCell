"""Sinh các kịch bản .vcs cho QA hộp đen data.consolidate."""
import sys; sys.stdout.reconfigure(encoding="utf-8")
import os, sys, unicodedata
out = sys.argv[1]
os.makedirs(out, exist_ok=True)
S = {}

def cs(cell, text):
    t = str(text).replace('"', '""')
    return f'cell.set cell={cell} text="{t}"'

def grid(top_left_col, top_row, rows):
    lines = []
    for r, row in enumerate(rows):
        for c, v in enumerate(row):
            if v is None:
                continue
            col = chr(ord(top_left_col) + c)
            lines.append(cs(f"{col}{top_row + r}", v))
    return lines

def probes(cells, start_row=40):
    """Ô thăm dò: ISNUMBER/ISTEXT/ISFORMULA/FORMULATEXT ở cột A..E từ start_row."""
    lines = ["formula.recalculate"]
    for i, c in enumerate(cells):
        r = start_row + i
        lines += [cs(f"A{r}", f"'{c}"), cs(f"B{r}", f"=ISNUMBER({c})"),
                  cs(f"C{r}", f"=ISTEXT({c})"), cs(f"D{r}", f"=ISFORMULA({c})"),
                  cs(f"E{r}", f"=IFERROR(FORMULATEXT({c});0)")]
    lines.append("formula.recalculate")
    return lines

R26 = grid("A", 1, [["Hà Nội", 100], ["Huế", 50]]) + grid("D", 1, [["Cần Thơ", 9], ["Huế", 1]])

# ---- Scenario trong delta ----
S["S1a_khac_thu_tu_ca_hai_canh"] = grid("A", 1, [[None, "Doanh thu", "Chi phí"], ["Hà Nội", 10, 1], ["Đà Nẵng", 20, 2], ["Cần Thơ", 30, 3]]) + \
    grid("E", 1, [[None, "Chi phí", "Doanh thu"], ["Cần Thơ", 4, 300], ["Hà Nội", 5, 100], ["Đà Nẵng", 6, 200]]) + \
    ['data.consolidate sources="A1:C4;E1:G4" destination=I1 function=sum byLabels=true topRow=true leftColumn=true'] + \
    probes(["J2", "K2", "J3", "K3", "J4", "K4"]) + ["file.exportCsv path=S1a.csv"]
S["S1b_khac_thu_tu_cot_trai"] = grid("A", 1, [["Hà Nội", 1], ["Huế", 2], ["Cần Thơ", 3]]) + grid("D", 1, [["Cần Thơ", 30], ["Hà Nội", 10], ["Huế", 20]]) + \
    ['data.consolidate sources="A1:B3;D1:E3" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + \
    probes(["H1", "H2", "H3"]) + ["file.exportCsv path=S1b.csv"]
S["S2_nhan_thieu_ba_nguon"] = grid("A", 1, [["Hà Nội", 1], ["Huế", 2]]) + grid("D", 1, [["Hà Nội", 3], ["Cần Thơ", 9], ["Huế", 4]]) + grid("G", 1, [["Huế", 1], ["Hà Nội", 5]]) + \
    ['data.consolidate sources="A1:B2;D1:E3;G1:H2" destination=J1 function=sum byLabels=true topRow=false leftColumn=true'] + \
    probes(["K1", "K2", "K3"]) + ["file.exportCsv path=S2.csv"]
S["S3_lien_ket_cap_nhat"] = grid("A", 1, [["Hà Nội", 10], ["Huế", 20]]) + grid("D", 1, [["Huế", 5], ["Hà Nội", 20]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true topRow=false leftColumn=true createLinks=true'] + \
    probes(["H1", "H2"]) + ["file.exportCsv path=S3_truoc.csv", cs("B1", 15), cs("E1", 7), "formula.recalculate"] + probes(["H1", "H2"]) + ["file.exportCsv path=S3_sau.csv"]
S["S4a_o_chu_average"] = grid("A", 1, [["Hà Nội", 3], ["Huế", "abc"]]) + grid("D", 1, [["Hà Nội", 4], ["Huế", 2]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=average byLabels=true topRow=false leftColumn=true'] + \
    probes(["H1", "H2"]) + ["file.exportCsv path=S4a.csv"]
S["S4b_o_chu_theo_vi_tri"] = grid("A", 1, [[5, 6], ["x", 8]]) + grid("D", 1, [[1, "y"], [3, 4]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum'] + \
    probes(["G1", "H1", "G2", "H2"]) + ["file.exportCsv path=S4b.csv"]
S["S4c_o_chu_trang_khac"] = ['sheet.add name="Dữ liệu 2"', 'sheet.activate sheet="Dữ liệu 2"'] + grid("A", 1, [["Hà Nội", 3], ["Huế", "abc"]]) + \
    ['sheet.activate sheet="Trang 1"'] + grid("D", 1, [["Hà Nội", 4], ["Huế", 2]]) + \
    ["data.consolidate sources=\"'Dữ liệu 2'!A1:B2;D1:E2\" destination=G1 function=sum byLabels=true topRow=false leftColumn=true"] + \
    probes(["H1", "H2"]) + ["file.exportCsv path=S4c.csv"]
S["S5_cot_trai_R26_tham_do"] = R26 + ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true leftColumn=true topRow=false'] + \
    probes(["G1", "H1", "H2", "H3", "I1"]) + ["file.exportCsv path=S5.csv"]

# ---- Tái hiện gốc ----
with open(os.path.join(os.path.dirname(__file__), "R25.vcs"), encoding="utf-8") as f:
    S["R25_goc"] = [l.rstrip("\n") for l in f if l.strip()]

# ---- Ngoài spec: tổ hợp cờ ----
S["F1_bylabels_mot_minh"] = grid("A", 1, [[None, "Q1", "Q2"], ["Hà Nội", 1, 2], ["Huế", 3, 4]]) + grid("E", 1, [[None, "Q2", "Q1"], ["Huế", 40, 30], ["Hà Nội", 20, 10]]) + \
    ['data.consolidate sources="A1:C3;E1:G3" destination=I1 function=sum byLabels=true'] + probes(["J2", "K2"]) + ["file.exportCsv path=F1.csv"]
S["F2_chi_hang_dau"] = grid("A", 1, [["Q1", "Q2"], [1, 2], [3, 4]]) + grid("D", 1, [["Q2", "Q1"], [20, 10], [40, 30]]) + \
    ['data.consolidate sources="A1:B3;D1:E3" destination=G1 function=sum byLabels=true topRow=true leftColumn=false'] + probes(["G1", "G2", "H2"]) + ["file.exportCsv path=F2.csv"]
S["F3_bylabels_ca_hai_false"] = R26 + ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true topRow=false leftColumn=false'] + probes(["G1", "H1", "G2"]) + ["file.exportCsv path=F3.csv"]
S["F4_khong_bylabels_cot_trai"] = R26 + ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum leftColumn=true'] + probes(["G1", "H1"]) + ["file.exportCsv path=F4.csv"]
S["F5_cot_trai_khong_neu_toprow"] = R26 + ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true leftColumn=true'] + probes(["G1", "H1", "H2", "H3"]) + ["file.exportCsv path=F5.csv"]
S["F6_hang_dau_khong_neu_leftcol"] = grid("A", 1, [["Q1", "Q2"], [1, 2], [3, 4]]) + grid("D", 1, [["Q2", "Q1"], [20, 10], [40, 30]]) + \
    ['data.consolidate sources="A1:B3;D1:E3" destination=G1 function=sum byLabels=true topRow=true'] + probes(["G1", "G2", "H2"]) + ["file.exportCsv path=F6.csv"]
S["F7_khong_bylabels_toprow_true"] = grid("A", 1, [["Q1", "Q2"], [1, 2], [3, 4]]) + grid("D", 1, [["Q2", "Q1"], [20, 10], [40, 30]]) + \
    ['data.consolidate sources="A1:B3;D1:E3" destination=G1 function=sum byLabels=false topRow=true'] + probes(["G1", "G2", "H2"]) + ["file.exportCsv path=F7.csv"]

# ---- Ngoài spec: nhãn ----
nfd = unicodedata.normalize("NFD", "Huế")
S["N1_nfc_nfd"] = grid("A", 1, [["Hà Nội", 100], ["Huế", 50]]) + grid("D", 1, [[unicodedata.normalize("NFD", "Hà Nội"), 9], [nfd, 1]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + probes(["H1", "H2", "H3", "H4"]) + ["file.exportCsv path=N1.csv"]
S["N2_hoa_thuong_khoang_trang"] = grid("A", 1, [["Hà Nội", 100], ["Huế", 50]]) + grid("D", 1, [["HÀ NỘI", 9], ["huế", 1], ["Huế ", 2]]) + \
    ['data.consolidate sources="A1:B2;D1:E3" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + ["file.exportCsv path=N2.csv"]
S["N3_trung_nhan_trong_mot_nguon"] = grid("A", 1, [["Huế", 1], ["Huế", 2], ["Hà Nội", 5]]) + grid("D", 1, [["Huế", 3]]) + \
    ['data.consolidate sources="A1:B3;D1:E1" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + ["file.exportCsv path=N3.csv"]

# ---- Ngoài spec: ô trống, ô lỗi, chữ dạng số ----
S["V1_o_trong_average"] = grid("A", 1, [["Hà Nội", 10], ["Huế", None]]) + grid("D", 1, [["Hà Nội", 20], ["Huế", 4]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=average byLabels=true topRow=false leftColumn=true'] + probes(["H1", "H2"]) + ["file.exportCsv path=V1.csv"]
S["V2_o_loi"] = grid("A", 1, [["Hà Nội", "=1/0"], ["Huế", 5]]) + grid("D", 1, [["Hà Nội", 20], ["Huế", 4]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + probes(["H1", "H2"]) + ["file.exportCsv path=V2.csv"]
S["V3_chu_dang_so"] = grid("A", 1, [["Hà Nội", "'7"], ["Huế", 5]]) + grid("D", 1, [["Hà Nội", 20], ["Huế", 4]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + probes(["H1", "H2"]) + ["file.exportCsv path=V3.csv"]
S["V4_nhan_trong_co_gia_tri"] = grid("A", 1, [["Hà Nội", 10], [None, 7]]) + grid("D", 1, [["Hà Nội", 20], ["Huế", 4]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + ["file.exportCsv path=V4.csv"]
S["V5_count_co_chu"] = grid("A", 1, [["Hà Nội", 3], ["Huế", "abc"]]) + grid("D", 1, [["Hà Nội", 4], ["Huế", 2]]) + \
    ['data.consolidate sources="A1:B2;D1:E2" destination=G1 function=count byLabels=true topRow=false leftColumn=true'] + ["file.exportCsv path=V5.csv"]

# ---- Ngoài spec: cắt danh sách ở 20 ----
rows1 = [[f"Tỉnh {i:02d}", f"chữ{i}"] for i in range(1, 26)]
S["T1_25_o_chu"] = grid("A", 1, rows1) + grid("D", 1, [[f"Tỉnh {i:02d}", i] for i in range(1, 26)]) + \
    ['data.consolidate sources="A1:B25;D1:E25" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + ["file.exportCsv path=T1.csv"]
S["T2_25_nhan_thieu"] = grid("A", 1, [[f"Xã A{i:02d}", i] for i in range(1, 26)]) + grid("D", 1, [[f"Xã B{i:02d}", i] for i in range(1, 26)]) + \
    ['data.consolidate sources="A1:B25;D1:E25" destination=G1 function=sum byLabels=true topRow=false leftColumn=true'] + ["file.exportCsv path=T2.csv"]

# ---- Hoàn tác / làm lại ----
S["U1_hoan_tac_lam_lai"] = R26 + ["file.exportCsv path=U1_0_truoc.csv",
    'data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true leftColumn=true topRow=false',
    "file.exportCsv path=U1_1_sau.csv", "history.undo", "file.exportCsv path=U1_2_hoantac.csv", "history.redo", "file.exportCsv path=U1_3_lamlai.csv"]
S["U2_hoan_tac_lien_ket"] = R26 + [cs("G5", "giữ"), "file.exportCsv path=U2_0_truoc.csv",
    'data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true leftColumn=true topRow=false createLinks=true',
    "file.exportCsv path=U2_1_sau.csv", "history.undo", "file.exportCsv path=U2_2_hoantac.csv", "history.redo", cs("B2", 60), "formula.recalculate", "file.exportCsv path=U2_3_lamlai_doi_B2.csv"]
S["U3_hoan_tac_ghi_de"] = R26 + grid("G", 1, [["cũ1", "cũ2"], ["cũ3", "cũ4"], ["cũ5", "cũ6"]]) + ["file.exportCsv path=U3_0_truoc.csv",
    'data.consolidate sources="A1:B2;D1:E2" destination=G1 function=sum byLabels=true leftColumn=true topRow=false',
    "file.exportCsv path=U3_1_sau.csv", "history.undo", "file.exportCsv path=U3_2_hoantac.csv"]

for name, lines in S.items():
    with open(os.path.join(out, name + ".vcs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
print(len(S), "kịch bản")
