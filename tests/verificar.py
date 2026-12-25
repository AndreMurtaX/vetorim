"""Verifica a arquitetura e os conteúdos de recuperação, sem acessar a rede."""
import json
import re
import runpy
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
doc = (root / "docs/arquitetura.md").read_text(encoding="utf-8")
table = doc.split("| Pacote | Dependências internas diretas |")[1].split("###")[0]
expected = {}
for row in table.splitlines():
    names = re.findall(r"`(vetorim-[a-z]+)`", row)
    if names:
        expected[names[0]] = set(names[1:])
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"], cwd=root))
actual = {p["name"]: {d["name"] for d in p["dependencies"]
                      if d["kind"] is None and d["name"].startswith("vetorim-")}
          for p in metadata["packages"]}
assert actual == expected, (expected, actual)
assert len(actual) == 15
rag = runpy.run_path(str(root / "docs/rag/buscar.py"))
rows = (root / "docs/rag/vetorim-v1.jsonl").read_text(encoding="utf-8").splitlines()
assert [json.loads(row) for row in rows] == list(rag["records"]())
for term in ("movimento", "clique", "validar", "forma"):
    assert rag["search"](term)[0]["id"] == term
print(len(actual), "pacotes,", sum(map(len, actual.values())), "dependências,", len(rows), "trechos OK")
