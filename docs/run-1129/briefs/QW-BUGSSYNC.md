id / size / lane type: QW-BUGSSYNC / S / quick    deps: none    (home repo; docs only)
repo(s) and base: plugins-home, main (commit with [skip ci])
goal: docs/BUGS.md says which rows run-1129 fixed, so later triage starts from the truth
design: none
owns: docs/BUGS.md
reads: docs/run-1129/BUGS-SYNC.md; docs/RUN-1129.md landing log rows 1-34; `git log origin/plugins` of kit
  c96d3b9 and ec 7b7776ea4
tests: none (docs); every row you change names the commit and was checked by grep in the code, not by commit title
packages: none
done when: HLP-1, ST-5..ST-18, SDK-*, CLI-*, EA-*, RP-*, EG-*, T-* rows read FIXED, PARTIAL or OPEN as the code
  stands (ST-5, ST-6, ST-10, RT-3 stay OPEN until their QW units land), with a header date and heads
not in scope: ROADMAP, STATUS, the board, any code
