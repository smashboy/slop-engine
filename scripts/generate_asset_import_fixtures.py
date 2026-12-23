"""Generate deterministic SLICE-008 fixtures from the renderer's city GLB."""

import argparse
import io
import json
import math
from pathlib import Path
import struct
import wave

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "providers/provider-asset-gltf/fixtures"


def encoded(document):
    return (json.dumps(document, indent=2, sort_keys=True) + "\n").encode()


def fixtures():
    glb = (ROOT / "providers/provider-render-raylib/assets/city_building.glb").read_bytes()
    json_length = struct.unpack_from("<I", glb, 12)[0]
    document = json.loads(glb[20:20 + json_length])
    bin_start = 28 + json_length
    binary = glb[bin_start:bin_start + document["buffers"][0]["byteLength"]]
    view = document["bufferViews"][document["images"][0]["bufferView"]]
    offset = view.get("byteOffset", 0)
    texture = binary[offset:offset + view["byteLength"]]
    document["buffers"][0]["uri"] = "city.bin"
    document["images"][0] = {"uri": "wall%20color.png"}
    document["materials"][0]["normalTexture"] = {"index": 0}

    rig = bytearray()
    views = []
    accessors = []

    def accessor(values, format_code, component, shape, count, **extra):
        while len(rig) % 4:
            rig.append(0)
        offset = len(rig)
        raw = struct.pack("<" + format_code * len(values), *values)
        rig.extend(raw)
        views.append({"buffer": 0, "byteOffset": offset, "byteLength": len(raw)})
        accessors.append({"bufferView": len(views) - 1, "componentType": component,
                          "type": shape, "count": count, **extra})
        return len(accessors) - 1

    positions = accessor([0, 0, 0, 1, 0, 0, 0, 1, 0], "f", 5126, "VEC3", 3,
                         min=[0, 0, 0], max=[1, 1, 0])
    indices = accessor([0, 1, 2], "H", 5123, "SCALAR", 3)
    joints = accessor([0, 0, 0, 0] * 3, "B", 5121, "VEC4", 3)
    weights = accessor([1, 0, 0, 0] * 3, "f", 5126, "VEC4", 3)
    times = accessor([0, 1.5], "f", 5126, "SCALAR", 2, min=[0], max=[1.5])
    translations = accessor([0, 0, 0, 0, 1, 0], "f", 5126, "VEC3", 2)
    inverse = accessor([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1],
                       "f", 5126, "MAT4", 1)
    rig_doc = {
        "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0, 1]}],
        "nodes": [{"mesh": 0, "skin": 0, "translation": [2, 0, 0]}, {"name": "joint"}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": positions, "JOINTS_0": joints,
                    "WEIGHTS_0": weights}, "indices": indices}]}],
        "skins": [{"name": "test rig", "joints": [1], "inverseBindMatrices": inverse}],
        "animations": [{"name": "lift", "samplers": [{"input": times, "output": translations,
                          "interpolation": "LINEAR"}],
                        "channels": [{"sampler": 0, "target": {"node": 1, "path": "translation"}}]}],
        "buffers": [{"byteLength": len(rig), "uri": "rig.bin"}],
        "bufferViews": views, "accessors": accessors,
    }
    sound = io.BytesIO()
    with wave.open(sound, "wb") as output:
        output.setparams((1, 2, 8000, 0, "NONE", "not compressed"))
        output.writeframes(b"".join(struct.pack("<h", round(1000 * math.sin(2 * math.pi * 440 * i / 8000)))
                                    for i in range(800)))
    return {"city.gltf": encoded(document), "city.bin": binary, "wall color.png": texture,
            "rig.gltf": encoded(rig_doc), "rig.bin": bytes(rig), "tone.wav": sound.getvalue()}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name, content in fixtures().items():
        path = OUT / name
        if args.check:
            if not path.exists() or path.read_bytes() != content:
                raise SystemExit(f"Fixture differs: {name}")
        else:
            OUT.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
    print("Asset import fixtures verified" if args.check else "Asset import fixtures generated")


if __name__ == "__main__":
    main()
