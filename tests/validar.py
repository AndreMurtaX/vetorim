"""Valida o workspace e sinaliza atividade real ao painel de acompanhamento."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
REPORT = ROOT / "target/validacao.json"


def record(state, step, start):
    tmp = REPORT.with_suffix(".tmp")
    tmp.write_text(json.dumps(dict(pid=os.getpid(), state=state, step=step,
                                   elapsed=round(time.monotonic() - start, 1))), encoding="utf-8")
    tmp.replace(REPORT)


def main():
    start = time.monotonic()
    REPORT.parent.mkdir(exist_ok=True)
    os.environ["CARGO_INCREMENTAL"] = "0"
    checks = [
        ("Formatação", ["cargo", "fmt", "--all", "--check"]),
        ("Clippy", ["cargo", "clippy", "--offline", "--locked", "--workspace", "--all-targets", "-q", "--", "-D", "warnings"]),
        ("Compilação", ["cargo", "build", "--locked", "--offline", "--workspace", "-q"]),
        ("Testes", ["cargo", "test", "--locked", "--offline", "--workspace", "--lib", "--bins", "--tests", "-q"]),
        ("Arquitetura e RAG", [sys.executable, "-B", "tests/verificar.py"]),
    ]
    for step, args in checks:
        record("executando", step, start)
        try:
            subprocess.run(args, cwd=ROOT, check=True, timeout=90)
        except (subprocess.SubprocessError, OSError, KeyboardInterrupt):
            record("interrompida ou reprovada", step, start)
            raise
    record("aprovada", "5 verificações técnicas", start)


if __name__ == "__main__":
    REPORT.parent.mkdir(exist_ok=True,parents=True)
    if sys.platform=="win32":
        import msvcrt
        with (REPORT.parent/"validacao.lock").open("a+b") as lock:
            lock.seek(0)
            msvcrt.locking(lock.fileno(),msvcrt.LK_NBLCK,1)
            main()
    else:
        main()
