S=/c/Users/VUHUY/AppData/Local/Temp/claude/s/079701148534/scratchpad/qa-calc/R0
cd $S
for f in r01_entry.txt r02_manual_calcsheet.txt r03_manual_save.txt r04_reopen.txt r05_manual_variants.txt r06_eval_whatif.txt r07_edit_paths.txt r08_solver_datatable.txt r09_1904.txt; do
  echo "## $f truoc: $(date '+%F %T %Z') / $(date -u '+%F %T UTC')"
  bash /c/Users/VUHUY/AppData/Local/Temp/claude/s/079701148534/scratchpad/qa-calc/R/run.sh $f R0
  echo "## $f sau:   $(date '+%F %T %Z') / $(date -u '+%F %T UTC')"
done
