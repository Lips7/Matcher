"""Independent diagnostic toggles and budget trial."""
from report import panel
print('Baseline toggle vs same-binary ablations')
for test in ['aliases','witness','prefixes','mixture']:
 panel(test,'aa','off')
panel('prefixes','aa','on');panel('prefixes','aa','prefixoff')
print('Current c85ef090 vs lower candidate budget')
for test in ['western','ordinary','mixture','witness']:
 panel(test,'aa','pilot',True)
