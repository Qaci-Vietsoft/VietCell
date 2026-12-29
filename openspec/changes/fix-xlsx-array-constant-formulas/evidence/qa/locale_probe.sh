# usage: locale_probe.sh <cli> <outdir> ; authoring-locale round-trip probe (en-US save, reopen, type =SUM(1,2))
CLI=$1; O=$2; mkdir -p $O; export LOCALAPPDATA=$(pwd -W)/lad
printf 'data.setLocale locale=en-US\ncell.set cell=A1 text="=SUM(1,2)"\nfile.saveAs path=%s/en.xlsx\n' $O | $CLI script --json
printf 'file.open path=%s/en.xlsx\ncell.set cell=B1 text="=SUM(1,2)"\nfile.exportCsv path=%s/en.csv\n' $O $O | $CLI script --json
echo "CSV after reopen:"; cat $O/en.csv; echo
