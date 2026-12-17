"""Run the KiCad oracle (xtask journey-oracle, private settings) on saved project folders. python3 -I -B oracle_dirs.py DIR:STEM ..."""
import json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import kicad_check  # noqa: E402
from harness import isolated_env  # noqa: E402

for item in sys.argv[1:]:
    folder, stem = item.rsplit(":", 1)
    env = isolated_env(Path(folder).parent / "oracle-home")
    print(json.dumps(dict(folder=folder, **kicad_check(env, folder, stem))), flush=True)
