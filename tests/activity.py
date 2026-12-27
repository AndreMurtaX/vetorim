"""One live worker lock and a small, replaceable report per local task."""
from contextlib import contextmanager
from datetime import datetime
import errno
import json
import os
import re
from pathlib import Path
import sys
import tempfile
import time

TARGET = Path(__file__).resolve().parents[1] / "target"
TASKS = {"validation": "Workspace checks", "source-kit": "Source ZIP", "preview-kit": "Authoring kit", "native": "Native checks", "ubuntu-ssh": "Ubuntu and optional Mac checks"}


TASKS["browser-pair"] = "Chrome and Edge checks"


def lock_file(stream, reader=False):
    stream.seek(0)
    if sys.platform == "win32":
        import msvcrt
        msvcrt.locking(stream.fileno(), msvcrt.LK_NBRLCK if reader else msvcrt.LK_NBLCK, 1)
    else:
        import fcntl
        mode = fcntl.LOCK_SH if reader else fcntl.LOCK_EX
        fcntl.flock(stream, mode | fcntl.LOCK_NB)


def busy(path):
    try:
        with path.open("rb") as lock:
            try:
                lock_file(lock, reader=True)
            except OSError as exc:
                return exc.errno in (errno.EACCES, errno.EAGAIN)
    except OSError:
        return False
    return False


def publish(path, data):
    # Only fixed task labels and times belong in the report, never command arguments.
    with tempfile.NamedTemporaryFile(mode="w", dir=path.parent, delete=False, encoding="utf-8") as stream:
        temp = Path(stream.name)
        json.dump(data, stream)
    try:
        for attempt in range(5):
            try:
                temp.replace(path)
                return
            except PermissionError:
                if attempt == 4:
                    raise
                time.sleep(0.02)
    finally:
        temp.unlink(missing_ok=True)


@contextmanager
def activity(task, target=TARGET):
    label = TASKS[task]
    target.mkdir(parents=True, exist_ok=True)
    report = target / f"{task}.json"
    with report.with_suffix(".lock").open("a+b") as lock:
        try:
            lock_file(lock)
        except OSError as exc:
            raise RuntimeError(f"Cannot acquire worker lock for {label}") from exc
        start = time.monotonic()
        current = "Starting"

        def record(state):
            publish(report, dict(pid=os.getpid(), state=state, step=current,
                                 elapsed=round(time.monotonic() - start, 1)))

        def progress(step):
            nonlocal current
            if not re.fullmatch(r"[A-Za-z0-9 ]{1,64}", step):
                raise ValueError("Invalid progress label")
            current = step
            record("running")

        progress(current)
        try:
            yield progress
        except KeyboardInterrupt:
            record("interrupted")
            raise
        except BaseException:
            record("failed")
            raise
        else:
            record("passed")


def status_line(task, target=TARGET):
    label = TASKS[task]
    path = target / f"{task}.json"
    try:
        with path.open("rb") as report:
            data = json.loads(report.read(1024))
            modified = os.fstat(report.fileno()).st_mtime
        state = data["state"]
        step = data["step"]
        if not isinstance(step, str) or not re.fullmatch(r"[A-Za-z0-9 ]{1,64}", step):
            raise ValueError("Invalid progress label")
        if state == "running":
            state = "RUNNING LOCALLY" if busy(path.with_suffix(".lock")) else "no confirmed active worker"
        elif state not in ("passed", "failed", "interrupted", "interrupted or failed"):
            raise ValueError("Unknown state")
        stamp = datetime.fromtimestamp(modified).strftime("%Y-%m-%d %H:%M:%S")
        return f"{label} | {state} | {step} | {stamp}"
    except FileNotFoundError:
        return f"{label} | no recorded run"
    except (OSError, ValueError, KeyError, TypeError):
        return f"{label} | report unavailable"
