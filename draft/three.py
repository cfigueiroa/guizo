# Three cases of the comparison, for a program that is known to be wrong. A run that hangs is ended after five seconds.
import sys
from pathlib import Path

sys.path.insert(0, sys.argv[1] + "/guizo/tools")
from guizo_tools import same_limits as it  # noqa: E402

it.HANGS = 5
for case in it.cases(Path("/tmp")):
    if case.name in ("ends at once with 1", "is over the limit", "ignores SIGTERM"):
        print(f"  {case.name}:", it.differences(case, it.run(it.with_timeout(case)), it.run(it.with_guizo(sys.argv[2], case))))
