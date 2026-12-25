"""Recuperação lexical local e exportação JSONL do guia de autoria."""
import argparse
import json
import re
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def tokens(text):
    normal = unicodedata.normalize("NFKD", text.casefold())
    words = re.findall(r"[a-z0-9_]+", normal.encode("ascii", "ignore").decode())
    return set(words) - set("a e o com como de do da um uma em para no na".split())


def records():
    source = "docs/rag/guia.md"
    for section in (ROOT / source).read_text(encoding="utf-8").split("\n## ")[1:]:
        title, text = section.split("\n", 1)
        key, heading = title.split(" | ")
        yield dict(id=key, version=1, source=source, title=heading, text=text.strip())
    for name in ("bola", "vazio"):
        source = f"examples/{name}.json"
        yield dict(id="exemplo-" + name, version=1, source=source,
                   title="Exemplo de projeto " + name, text=(ROOT / source).read_text(encoding="utf-8"))


def search(query):
    terms = tokens(query)
    def score(doc):
        return 3 * len(terms & tokens(doc["title"] + " " + doc["id"])) + len(terms & tokens(doc["text"]))
    return sorted((d for d in records() if score(d)), key=score, reverse=True)[:3]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("query", nargs="*")
    parser.add_argument("--jsonl", type=Path)
    args = parser.parse_args()
    if args.jsonl:
        with args.jsonl.open("w", encoding="utf-8") as out:
            for record in records():
                print(json.dumps(record, ensure_ascii=False), file=out)
    elif args.query:
        for doc in search(" ".join(args.query)):
            print(f"[{doc['id']}] {doc['source']} | {doc['title']}\n{doc['text']}\n")
    else:
        parser.print_help()
