import json, os, subprocess, sys, tempfile
from pathlib import Path
exe, scratch = sys.argv[1], Path(sys.argv[2])
for label, stock in [("no-env", None), ("control", "/Applications/KiCad/KiCad.app/Contents/SharedSupport")]:
    root = Path(tempfile.mkdtemp(prefix=label + "-", dir=scratch))
    env = {"PATH": "/usr/bin:/bin", "KELVIN_OFFLINE": "1"}
    for key, sub in [("HOME","home"),("TMPDIR","tmp"),("KELVIN_CONFIG_HOME","cfg"),("KICAD_CONFIG_HOME","kcfg"),("KICAD_CACHE_HOME","kcache"),("WORK","work")]:
        (root/sub).mkdir(); env[key] = str(root/sub)
    if stock: env["KICAD_STOCK_DATA_HOME"] = stock
    msgs = [{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"probe","version":"1"}}},
            {"jsonrpc":"2.0","method":"notifications/initialized"}]
    codes = ['return kelvin.lib.find("resistor", {kind:"symbol", limit:3})','return kelvin.lib.find("0603", {kind:"footprint", limit:2})','return kelvin.lib.libraries()']
    p = subprocess.Popen([exe,"mcp"], cwd=env["WORK"], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    def send(m):
        p.stdin.write(json.dumps(m)+"\n"); p.stdin.flush()
        if "id" in m:
            while True:
                r = json.loads(p.stdout.readline())
                if r.get("id") == m["id"]: return r
    for m in msgs: send(m)
    print("==", label)
    for i, code in enumerate(codes):
        args = {"code": code}
        if i == 0: args.update(path="ns.kicad_pro", create=True)
        r = send({"jsonrpc":"2.0","id":2+i,"method":"tools/call","params":{"name":"do","arguments":args}})
        print("\n".join(c.get("text","") for c in r.get("result",{}).get("content",[]))[:600] or json.dumps(r)[:400])
    p.stdin.close(); p.wait(30)
