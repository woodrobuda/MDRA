# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Build web/mdra.template.html from the published dashboard."""

from pathlib import Path

root = Path(__file__).resolve().parents[1]
source = (root / "legacy/mdra-dashboard.html").read_text()

old_compute = """  function computeRisk() {
    const map = {'Low':0,'Moderate':1,'High':2};
    const c = map[document.getElementById('confImpact').value];
    const i = map[document.getElementById('integImpact').value];
    const a = map[document.getElementById('availImpact').value];
    const vals = [c,i,a].filter(v => v !== undefined);
    const el = document.getElementById('computedRisk');
    document.querySelectorAll('.matrix-cell').forEach(m => m.classList.remove('computed'));
    if (!vals.length) { el.textContent='—'; el.className='badge badge-blue'; return; }
    const maxImpact = Math.max(...vals); // 0..2
    // likelihood proxy: count of checked risk flags (cl-flags)
    const flags = document.querySelectorAll('#cl-flags input:checked').length;
    const likelihood = flags >= 6 ? 4 : flags >= 4 ? 3 : flags >= 2 ? 2 : flags >= 1 ? 1 : 0;
    // map impact 0..2 → matrix impact col scaled; row index = 4 - (impactScaled)
    const impactCol = maxImpact === 2 ? 4 : maxImpact === 1 ? 2 : 1;
    const impactRowVal = maxImpact === 2 ? 4 : maxImpact === 1 ? 2 : 1;
    const row = 4 - impactRowVal;
    const cls = riskDefs[row][likelihood];
    el.textContent = riskLabel[cls]; el.className = 'badge ' + badgeMap[cls];
    const cell = document.querySelector(`.matrix-cell[data-row="${row}"][data-col="${likelihood}"]`);
    if (cell) cell.classList.add('computed');
  }"""

new_compute = """  function computeRisk() {
    const flags = document.querySelectorAll('#cl-flags input:checked').length;
    const result = JSON.parse(mdra.compute_risk_json(
      document.getElementById('confImpact').value,
      document.getElementById('integImpact').value,
      document.getElementById('availImpact').value,
      flags
    ));
    const el = document.getElementById('computedRisk');
    el.textContent = result.label;
    el.className = result.className;
    document.querySelectorAll('.matrix-cell').forEach(m => m.classList.remove('computed'));
    if (result.row === null || result.row === undefined) return;
    const cell = document.querySelector(`.matrix-cell[data-row="${result.row}"][data-col="${result.col}"]`);
    if (cell) cell.classList.add('computed');
  }"""

old_progress = """  function updateProgress() {
    const req = ['deviceName','manufacturer','facility','connectivity','dataSensitivity','qRequestDate','qStatus','authType','authStatus'];
    const filled = req.filter(id => { const el = document.getElementById(id); return el && el.value && el.value.trim() !== ''; }).length;
    const completed = Object.values(phaseComplete).filter(Boolean).length;
    const pct = Math.min(100, Math.round((filled/req.length)*40 + (completed/totalPhases)*60));
    document.getElementById('progressFill').style.width = pct + '%';
    document.getElementById('progressPct').textContent = pct + '%';
    const s = document.getElementById('overallStatus');
    if (pct === 100) { s.textContent='COMPLETE'; s.className='badge badge-green'; }
    else if (pct > 0) { s.textContent='IN PROGRESS'; s.className='badge badge-amber'; }
    else { s.textContent='NOT STARTED'; s.className='badge badge-blue'; }
    for (let i=1;i<=totalPhases;i++){ const el=document.getElementById('pdp-'+i); if(el) el.className='pdp-dot'+(phaseComplete[i]?' done':''); }
  }"""

new_progress = """  function updateProgress() {
    const req = ['deviceName','manufacturer','facility','connectivity','dataSensitivity','qRequestDate','qStatus','authType','authStatus'];
    const values = req.map(id => { const el = document.getElementById(id); return el ? el.value : ''; });
    const completed = Object.values(phaseComplete).filter(Boolean).length;
    const result = JSON.parse(mdra.progress_json(JSON.stringify(values), completed));
    const pct = result.pct;
    document.getElementById('progressFill').style.width = pct + '%';
    document.getElementById('progressPct').textContent = pct + '%';
    const s = document.getElementById('overallStatus');
    s.textContent = result.status;
    s.className = result.className;
    for (let i=1;i<=totalPhases;i++){ const el=document.getElementById('pdp-'+i); if(el) el.className='pdp-dot'+(phaseComplete[i]?' done':''); }
  }"""

old_findings = """  function updateFindingSummary() {
    const rows = document.querySelectorAll('#findingRows .poam-row');
    let open=0,inp=0,closed=0,overdue=0;
    const today = new Date(); today.setHours(0,0,0,0);
    rows.forEach(r => {
      const status = r.querySelector('.f-status').value;
      const due = r.querySelector('.f-due').value;
      if (status==='open') open++; else if (status==='inprogress') inp++; else closed++;
      if (due && status!=='closed' && status!=='accepted' && new Date(due) < today) overdue++;
    });
    document.getElementById('findTotal').textContent = rows.length;
    document.getElementById('findOpen').textContent = open;
    document.getElementById('findInProgress').textContent = inp;
    document.getElementById('findClosed').textContent = closed;
    document.getElementById('findOverdue').textContent = overdue;
  }"""

new_findings = """  function updateFindingSummary() {
    const rows = document.querySelectorAll('#findingRows .poam-row');
    const findings = [...rows].map(r => ({
      due: r.querySelector('.f-due').value,
      status: r.querySelector('.f-status').value
    }));
    const today = new Date(); today.setHours(0,0,0,0);
    const result = JSON.parse(mdra.finding_summary_json(JSON.stringify(findings), today.getTime()));
    document.getElementById('findTotal').textContent = result.total;
    document.getElementById('findOpen').textContent = result.open;
    document.getElementById('findInProgress').textContent = result.inprogress;
    document.getElementById('findClosed').textContent = result.closed;
    document.getElementById('findOverdue').textContent = result.overdue;
  }"""

new_export = """  function exportReport() {
    const st = gatherState();
    const html = mdra.render_report_html(JSON.stringify(st), new Date().toLocaleString());
    const w = window.open('', '_blank');
    w.document.write(html); w.document.close();
    toast('Report generated — use browser Print to save as PDF');
  }

"""

start_demo = source.find("  function loadDemo() {")
end_demo = source.find("  // ── BOOT")
if start_demo < 0 or end_demo < 0:
    raise SystemExit("loadDemo bounds not found")
new_demo = """  function loadDemo() {
    const demo = JSON.parse(mdra.demo_json());
    applyState(demo);
    switchPhase(1);
    toast('Demo loaded: Alaris 8015 infusion pump — conditional authorization in review');
  }

"""

text = source
for label, old, new in [
    ("compute", old_compute, new_compute),
    ("progress", old_progress, new_progress),
    ("findings", old_findings, new_findings),
]:
    if old not in text:
        raise SystemExit(f"missing {label}")
    text = text.replace(old, new, 1)
start = text.find("  function exportReport() {")
end = text.find("  function resetAll(silent) {")
if start < 0 or end < 0:
    raise SystemExit("exportReport bounds not found")
text = text[:start] + new_export + text[end:]
# indexes shifted; recompute demo bounds
start_demo = text.find("  function loadDemo() {")
end_demo = text.find("  // ── BOOT")
text = text[:start_demo] + new_demo + text[end_demo:]
old_boot = "  window.onload = () => {"
new_boot = "  function bootMdra() {"
if old_boot not in text:
    raise SystemExit("onload missing")
text = text.replace(old_boot, new_boot, 1)
# the arrow function ends with `  };` before `</script>`. The boot function should end with `  }`.
text = text.replace("    updateProgress();\n  };\n</script>", "    updateProgress();\n  }\n</script>", 1)
header = "<!-- Copyright 2026 Roy Woods -->\n<!-- SPDX-License-Identifier: Apache-2.0 -->\n<!-- Educational decision-support. Not a regulatory determination. The rules run in WebAssembly. AI is a separate companion and is off unless that process is started. -->\n"
if not text.startswith("<!DOCTYPE html>"):
    raise SystemExit("doctype missing")
text = header + text
marker = "\n<!-- MDRA_WASM -->\n"
if "</body>" not in text:
    raise SystemExit("body missing")
text = text.replace("</body>", marker + "</body>", 1)
out = root / "web/mdra.template.html"
out.parent.mkdir(exist_ok=True)
out.write_text(text)
print(f"wrote {out} ({out.stat().st_size} bytes)")
