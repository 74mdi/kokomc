#!/usr/bin/env python3
"""Every file a workflow names must exist, and every job that runs one must check the tree out.

0.1.103's run-summary job called scripts/run-summary-macos.sh from a job with no checkout step, so
the step died with exit 127 after every build had already passed. A fixture suite cannot catch that:
the logic was proved and the wiring was never proved at all. This catches the class, not the
instance - it reads the workflows, not a list someone remembered to update.
"""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
os.chdir(ROOT)

REF = re.compile(r"(?<![\w./-])((?:scripts|packaging)/[A-Za-z0-9._/-]+\.(?:sh|py|yml|yaml))")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")

bad = 0
seen = set()
for wf in sorted(glob.glob(".github/workflows/*.yml")):
    text = open(wf, encoding="utf-8").read()
    for ref in sorted(set(REF.findall(text))):
        seen.add(ref)
        if not os.path.exists(ref):
            print("MISSING: %s is named by %s but is not in the tree" % (ref, wf))
            bad = 1

    # A job whose run steps name a repository file has to check the repository out first.
    jobs, current, buf = [], None, []
    for line in text.splitlines():
        m = JOB.match(line)
        if m:
            if current:
                jobs.append((current, "\n".join(buf)))
            current, buf = m.group(1), []
        elif current:
            buf.append(line)
    if current:
        jobs.append((current, "\n".join(buf)))
    for name, body in jobs:
        if not re.search(r"(?:^|\s)(?:bash\s+)?(?:scripts|packaging)/", body):
            continue
        if "actions/checkout" not in body:
            print("NO CHECKOUT: job %r in %s runs a file from the tree but never checks it out" % (name, wf))
            bad = 1

if bad == 0:
    print("check-workflow-refs: %d referenced files all present, every job that runs one checks the tree out" % len(seen))
sys.exit(bad)
