"""Check matching city captures and summarize the draw-call reduction."""

import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("instanced", type=Path)
    parser.add_argument("individual", type=Path)
    args = parser.parse_args()
    instanced = json.loads(args.instanced.read_text(encoding="utf-8"))
    individual = json.loads(args.individual.read_text(encoding="utf-8"))
    for key in ("scene", "provider", "binding_version", "native_version", "os",
                "architecture", "profile", "frames", "warmup_frames", "buildings",
                "assets", "submitted_instances", "triangles"):
        if instanced[key] != individual[key]:
            parser.error(f"captures differ in {key}")
    if (instanced["mode"] != "instanced" or individual["mode"] != "individual"
            or not instanced["recovery_checks"] or not individual["recovery_checks"]
            or instanced["instanced_draw_calls"] <= 0 or individual["instanced_draw_calls"] != 0
            or instanced["draw_calls"] >= individual["draw_calls"]):
        parser.error("captures do not demonstrate successful instancing and recovery")
    for capture in (instanced, individual):
        if any(capture[key] <= 0 for key in ("average_cpu_submission_ms", "average_frame_ms")):
            parser.error("capture contains invalid timings")
    reduction = 100.0 * (1.0 - instanced["draw_calls"] / individual["draw_calls"])
    print(f"Draw submissions {individual['draw_calls']} to {instanced['draw_calls']} "
          f"({reduction:.2f}% fewer)")
    print(f"Mean CPU submission {individual['average_cpu_submission_ms']:.2f} ms to "
          f"{instanced['average_cpu_submission_ms']:.2f} ms")


if __name__ == "__main__":
    main()
