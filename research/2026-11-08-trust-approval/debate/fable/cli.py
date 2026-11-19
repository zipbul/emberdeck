import importlib.util, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v14", HERE / "research/2026-11-08-trust-approval/sim/v14.py")
v = importlib.util.module_from_spec(spec); spec.loader.exec_module(v)
if sys.argv[1] == "confirm":
    v.confirm(".", sys.argv[2], "openai/gpt-5.5", affected=[])
else:
    r = v.evaluate(".")[sys.argv[2]]
    print("tool:", "confirmed" if r["confirmed"][0] else f"not confirmed {r['confirmed'][1]}")
