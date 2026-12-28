"""QA độc lập: bảo vệ sổ tính (review.protectWorkbook) và các phép thử phụ qua vietcell-cli."""
import json, subprocess, sys
CLI, WORK = sys.argv[1], sys.argv[2]
CASES = [
    ("sai_mat_khau", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=false password=sai"], "fail@2"),
    ("mat_khau_rong", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=false password="], "fail@2"),
    ("thieu_mat_khau", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=false"], "fail@2"),
    ("sai_hoa_thuong", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=false password=XYZ"], "fail@2"),
    ("van_chan_them_trang", ["review.protectWorkbook on=true password=xyz", "sheet.add name=Mới"], "fail@2"),
    ("dung_mat_khau", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=false password=xyz", "sheet.add name=Mới"], "ok"),
    ("khong_mat_khau", ["review.protectWorkbook on=true", "sheet.add name=X", ], "fail@2"),
    ("khong_mat_khau_tat", ["review.protectWorkbook on=true", "review.protectWorkbook on=false", "sheet.add name=Mới"], "ok"),
    ("khong_mat_khau_tat_kem_mk", ["review.protectWorkbook on=true", "review.protectWorkbook on=false password=bat_ky", "sheet.add name=Mới"], "observe"),
    ("bat_lai_doi_mk", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=true password=moi", "review.protectWorkbook on=false password=moi"], "observe"),
    ("bat_lai_khong_mk", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=true", "review.protectWorkbook on=false"], "observe"),
    ("bat_lai_cung_mk_van_tat_duoc", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=false password=xyz"], "observe"),
    ("khong_tham_so_on", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook"], "observe"),
    ("khong_tham_so_on_kem_mk", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook password=xyz", "sheet.add name=Mới"], "observe"),
    ("doi_ten_trang_bi_chan", ["review.protectWorkbook on=true password=xyz", "sheet.rename sheet=\"Trang 1\" name=Khac"], "fail@2"),
    ("xoa_trang_bi_chan", ["sheet.add name=B", "review.protectWorkbook on=true password=xyz", "sheet.delete sheet=B"], "fail@3"),
    ("mat_khau_co_dau_cach", ["review.protectWorkbook on=true \"password=a b\"", "review.protectWorkbook on=false \"password=a b\"", "sheet.add name=Mới"], "ok"),
    ("mat_khau_tieng_viet", ["review.protectWorkbook on=true password=mậtkhẩu", "review.protectWorkbook on=false password=matkhau"], "fail@2"),
    ("mat_khau_tieng_viet_dung", ["review.protectWorkbook on=true password=mậtkhẩu", "review.protectWorkbook on=false password=mậtkhẩu", "sheet.add name=Mới"], "ok"),
    ("luu_mo_lai", ["review.protectWorkbook on=true password=xyz", "file.saveAs path=wb.xlsx", "file.open path=wb.xlsx", "sheet.add name=Mới"], "observe"),
    ("hoan_tac_sau_tat", ["review.protectWorkbook on=true password=xyz", "review.protectWorkbook on=false password=xyz", "history.undo", "sheet.add name=Mới"], "observe"),
    # bảo vệ trang + phiên bản
    ("version_restore_giu_bao_ve", ["cell.set cell=A1 text=10", "history.versionSave label=v1", "cell.set cell=A1 text=99", "review.protectSheet", "history.versionRestore id=1", "cell.set cell=A1 text=5"], "observe"),
    ("undo_sau_bao_ve", ["cell.set cell=A1 text=10", "review.protectSheet", "history.undo", "cell.set cell=A1 text=5"], "observe"),
    ("pivot_dich_trong", ["cell.set cell=H1 text=Tên", "cell.set cell=I1 text=Số", "cell.set cell=H2 text=a", "cell.set cell=I2 text=1", "review.protectSheet", "pivot.create source=H1:I2 destination=F1 rows=Tên values=Số"], "observe"),
    ("manageRules_delete0", ["cell.set cell=A1 text=10", "selection.set cell=A1 range=A1", "home.conditionalFormat kind=greaterThan value=5 fill=FF0000 range=A1", "review.protectSheet", "home.manageRules action=delete index=0"], "observe"),
    ("importCsv_ghi_de_o_khoa", ["cell.set cell=A1 text=10", "review.protectSheet", "file.importCsv path=in.csv \"sheet=Trang 1\"", "file.exportCsv path=imp.csv"], "observe"),
    ("importCsv_mac_dinh", ["cell.set cell=A1 text=10", "review.protectSheet", "file.importCsv path=in.csv", "file.exportCsv path=imp2.csv"], "observe"),
    ("sparkline_o_khoa", ["cell.set cell=A1 text=1", "cell.set cell=B1 text=2", "cell.set cell=C1 text=3", "review.protectSheet", "sparkline.insert source=A1:C1 destination=F1", "file.exportCsv path=sp.csv"], "observe"),
    ("rowFormat_an_hang_khoa", ["cell.set cell=A1 text=10", "review.protectSheet", "row.format range=A1 visibility=hidden"], "observe"),
]
for name, lines, expect in CASES:
    script = "\n".join(lines) + "\n"
    r = subprocess.run([CLI, "script", "--json"], input=script.encode("utf-8"), capture_output=True, cwd=WORK)
    outs = [json.loads(l) for l in r.stdout.decode("utf-8").splitlines() if l.strip().startswith("{")]
    summary = " | ".join(f"{i+1}:{'OK' if o.get('success') else 'FAIL'} {o.get('text')}" for i, o in enumerate(outs))
    if expect == "ok":
        v = "ĐẠT" if len(outs) == len(lines) and all(o.get("success") for o in outs) else "LỖI"
    elif expect.startswith("fail@"):
        k = int(expect[5:])
        v = "ĐẠT" if len(outs) == k and not outs[-1].get("success") and all(o.get("success") for o in outs[:-1]) else "LỖI"
    else:
        v = "QUAN-SÁT"
    print(f"{v}\t{name}\t{summary}")
