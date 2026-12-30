# usage: rowins_probe.sh <cli> <outdir> ; unqualified vs sheet-qualified defined name under row.insert
CLI=$1; O=$2; mkdir -p $O
printf 'cell.set cell=A1 text=1\nformula.defineName name=Ten definition="=$A$1"\nformula.defineName name=Gia definition="='"'"'Trang 1'"'"'!$A$1"\ncell.set cell=C1 text="=SUM(Ten)+SUM(Gia)*10"\nrow.insert at=1\nfile.saveAs path=%s/rowins.xlsx\n' $O | LOCALAPPDATA=$(pwd -W)/lad $CLI script --json
python -c "
import openpyxl,sys;p=sys.argv[1]+'/rowins.xlsx';w=openpyxl.load_workbook(p);print('names',{n:d.attr_text for n,d in w.defined_names.items()});print('C2 value (expect 11)',openpyxl.load_workbook(p,data_only=True).active['C2'].value)" $O
