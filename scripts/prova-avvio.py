"""Prova di avvio: apre un disegno in WireCraft, chiede l'elenco dei fogli e salva una schermata.

Uso: python scripts/prova-avvio.py <programma> <disegno.dxf> <schermata.png>
"""
import json, os, socket, subprocess, sys, tempfile, threading, time

# una porta libera: così non si finisce mai su un altro WireCraft già aperto
with socket.socket() as s:
    s.bind(("127.0.0.1", 0))
    PORTA = str(s.getsockname()[1])
programma, disegno, foto = (os.path.abspath(a) for a in sys.argv[1:4])
env = dict(os.environ, WIRECRAFT_CONFIG_DIR=tempfile.mkdtemp())


def chiama(richieste):
    """Una corsa del server MCP collegato al programma; restituisce le risposte."""
    p = subprocess.Popen([programma, "mcp", "--collega", PORTA], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env, text=True, encoding="utf8")
    guardia = threading.Timer(40, p.kill)
    guardia.start()
    try:
        risposte = []
        for i, (nome, argomenti) in enumerate(richieste, 1):
            p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": "tools/call", "params": {"name": nome, "arguments": argomenti}}) + "\n")
            p.stdin.flush()
            riga = p.stdout.readline()
            if not riga:
                raise RuntimeError("il server MCP si è chiuso")
            r = json.loads(riga)
            if "error" in r or r["result"].get("isError"):
                raise RuntimeError(riga[:400])
            risposte.append(" ".join(c.get("text", "") for c in r["result"]["content"]))
        return risposte
    except OSError as e:
        raise RuntimeError(str(e)) from e
    finally:
        guardia.cancel()
        p.kill()
        p.wait()


app = subprocess.Popen([programma, "--controllo", PORTA, disegno], env=env)
try:
    for tentativo in range(8):
        time.sleep(5)
        if app.poll() is not None:
            sys.exit(f"WireCraft si è chiuso da solo: codice {app.returncode}")
        try:
            fogli = chiama([("execute", {"command": "elencofogli", "params": {}})])[0]
            if "Motore nastro" in fogli:
                break
            errore = "il disegno non è aperto: " + fogli[:300]
        except RuntimeError as e:
            errore = str(e)
        print(f"tentativo {tentativo + 1}: {errore}", flush=True)
    else:
        sys.exit("WireCraft non risponde")
    chiama([("execute", {"command": "cambiofoglio", "params": {"foglio": 2}}), ("execute", {"command": "zoom.extents", "params": {}})])
    time.sleep(3)
    chiama([("screenshot", {"path": foto})])
    for _ in range(10):
        if os.path.exists(foto) and os.path.getsize(foto) > 0:
            break
        time.sleep(1)
    else:
        sys.exit("schermata non salvata")
    print("avvio riuscito:", os.path.getsize(foto), "byte di schermata")
finally:
    app.kill()
    app.wait()
