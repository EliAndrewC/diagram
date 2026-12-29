# A held file handed to a program that writes it (S2797, 2026-12-29)

Asked of the installed guard (`develop`'s build) and of the guard built from this change, each event with the main checkout as its directory:

| program | installed | changed |
|---|---|---|
| `subprocess.run(['sed','-i','s/a/b/','.claude/settings.json'])` | passes | refused |
| `c=['cp','/tmp/x','Makefile']`, then `subprocess.run(c)` | passes | refused |
| `subprocess.run(['cp','Makefile','/tmp/x'])` | passes | passes |
| `open('Makefile','w')`, the control | refused | refused |
| `subprocess.run(['dd','if=/tmp/x','of=Makefile'])` | passes | refused |
| `sed -i` on `Makefile` behind `timeout -k 5 10`, `env -u X`, `ionice -c 3` | passes | refused |
| `bash -c`, `shell=True`, `os.system`, `rm -r scripts/make`, `cp -t scripts/make`, the tool held in a name (S2801) | passes | passes |

`replay.py` asks both guards about each distinct Python command of seven days' transcripts that runs a subprocess and spells a tool that
writes files: 93 commands, 86 passed by both, 7 refused by both, none judged otherwise by the change.
