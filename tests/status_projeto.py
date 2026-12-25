"""Painel local somente leitura. Não inicia o desenvolvimento."""
from datetime import datetime
from pathlib import Path
import sys
import time
import os
import json


def validation():
    path = ROOT / "target/validacao.json"
    if not path.exists():
        return
    data = json.loads(path.read_text(encoding="utf-8"))
    state = data["state"]
    if state == "executando":
        state = "sem confirmação de processo ativo"
        if sys.platform == "win32" and time.time() - path.stat().st_mtime < 100:
            import msvcrt
            try:
                with path.with_suffix(".lock").open("rb") as lock:
                    try:
                        msvcrt.locking(lock.fileno(), msvcrt.LK_NBRLCK, 1)
                    except PermissionError:
                        state = "EM EXECUÇÃO LOCAL"
            except OSError:
                pass
    print(f"Validação {stamp(path.stat().st_mtime)} | {state} | {data['step']}")

ROOT = Path(__file__).resolve().parents[1]


def stamp(seconds):
    return datetime.fromtimestamp(seconds).strftime("%d/%m/%Y %H:%M:%S")


def show():
    validation()
    log = ROOT / "docs/continuidade.md"
    print("VETORIM    |    Consulta local    |   ", stamp(time.time()))
    print("\nÚltimo registro da equipe:", stamp(log.stat().st_mtime))
    age = max(0, int(time.time() - log.stat().st_mtime))
    print(f"Registro há {age // 60} min e {age % 60} s. " +
          ("Sem atualização recente." if age >= 300 else "Registro recente."))
    print(log.read_text(encoding="utf-8").split("## Protocolo")[0].strip())
    files = [p for d in ("apps", "crates", "tests", "docs", "examples")
             for p in (ROOT / d).rglob("*") if p.is_file() and "__pycache__" not in p.parts]
    print("\nÚltimas gravações locais (qualquer autor)")
    for p in sorted(files, key=lambda p: p.stat().st_mtime, reverse=True)[:5]:
        print(stamp(p.stat().st_mtime), p.relative_to(ROOT))
    print("\nÚltimo binário do Studio:", end=" ")
    exe = ROOT / "target/debug/vetorim-studio.exe"
    print(stamp(exe.stat().st_mtime) if exe.exists() else "ausente")
    print("Gravações e registros não comprovam execução atual de agentes.")
    print("Veja a conversa para atividade ao vivo. Atualização a cada 5 s. Ctrl+C sai.")


if __name__ == "__main__":
    try:
        while True:
            if "--watch" in sys.argv:
                os.system("cls")
            try:
                show()
            except OSError as exc:
                print(exc)
            if "--watch" not in sys.argv:
                break
            time.sleep(5)
    except KeyboardInterrupt:
        pass
