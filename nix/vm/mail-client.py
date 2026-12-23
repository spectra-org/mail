#!/usr/bin/env python3
# Speaks the service's JSON-lines socket like the CLI does: mail-client <message json> [<message json>...]
# sends each (after the hello) and prints every reply line until a `done`/`completions` for its seq.
import json, os, socket, sys

s = socket.socket(socket.AF_UNIX)
s.connect(os.environ["XDG_RUNTIME_DIR"] + "/spectra-mail.sock")
f = s.makefile("rw")


def send(m):
    f.write(json.dumps(m) + "\n")
    f.flush()


send({"type": "hello", "client": "spectra-mail", "role": "cli"})
for raw in sys.argv[1:]:
    m = json.loads(raw)
    send(m)
    for line in f:
        r = json.loads(line)
        if r.get("seq") == m.get("seq"):
            print(json.dumps(r))
            break
