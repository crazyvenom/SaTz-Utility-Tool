from pathlib import Path
import re
root=Path(__file__).resolve().parents[1]
commands=(root/'src/actions.rs').read_text(encoding='utf8').split('fn pick(')[0]
expected=['PC test','Profile apps','Reset app rule','Storage treemap','Overhead test','Game readiness','Save trial','Driver candidates','Offline advice','Network rates','App launch test','App dependencies','Crash patterns','Privacy presets','Scanner exclusions','Scan startup','Startup files','Review crash dumps','Review temp logs','Memory growth','Quick actions','Scanner readiness','Private trials','Trial results','Clear history','Compare sessions','Recording mode','Memory mode','Storage map','Maintenance','Quarantine','Restore item','Profile settings','Network activity','Driver backup','Repair Windows','Scan PID','Review cleanup','Restore cleanup','Recovery log','Startup review','Exclude update','Update exclusions','Allow update','Scan days','Sensor days','Diagnostic days','Optimization days']
missing=[n for n in expected if '"'+n+'"' not in commands]
assert not missing,missing
assert 'actions/upload-artifact' not in (root/'.github/workflows/windows.yml').read_text()
assert len(re.findall(r'^\| \d\d \|',(root/'REQUIREMENTS.md').read_text(encoding='utf8'),re.M))==70
print("Release integration checks passed")
