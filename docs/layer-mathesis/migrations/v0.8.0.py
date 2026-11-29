"""External tbook migration ABI bridge; all policy and effects are native Rust."""
import json
from pathlib import Path
import subprocess
import tempfile


def migrate(root):
    launcher = Path(__file__).resolve().parents[1] / "mathesis"
    with tempfile.TemporaryDirectory(prefix="mathesis-migration-abi-") as tmp:
        notes = Path(tmp) / "notes.json"
        subprocess.run(["bash", str(launcher), "--root", str(root), "migrate", "--version", "0.8.0",
                        "--notes-output", str(notes)], check=True)
        return json.loads(notes.read_text(encoding="utf-8"))
