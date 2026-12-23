"""Generate the small, self-contained GLB used by the Raylib capability spike."""

import argparse
import json
from pathlib import Path
import struct
import sys
import zlib


COLORS = [
    ("concrete", [0.72, 0.65, 0.50, 1.0]),
    ("trim", [0.21, 0.27, 0.30, 1.0]),
    ("glass", [0.12, 0.40, 0.56, 1.0]),
    ("door", [0.39, 0.22, 0.13, 1.0]),
    ("roof", [0.37, 0.41, 0.43, 1.0]),
]


def brick_png():
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xffffffff)

    rows = bytearray()
    for y in range(16):
        rows.append(0)
        for x in range(16):
            mortar = y % 4 == 0 or (x + (4 if (y // 4) % 2 else 0)) % 8 == 0
            rows.extend((235, 220, 199, 255) if mortar else (155, 105, 78, 255))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 16, 16, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(bytes(rows))) + chunk(b"IEND", b""))


def make_glb(textured=False):
    groups = [[] for _ in COLORS]

    def box(center, size, material):
        x, y, z = center
        a, b, c = (part / 2 for part in size)
        lo, hi = (x-a, y-b, z-c), (x+a, y+b, z+c)
        X, Y, Z = lo
        U, V, W = hi
        faces = [
            ((1, 0, 0), [(U,Y,Z),(U,V,Z),(U,V,W),(U,Y,W)]),
            ((-1, 0, 0), [(X,Y,W),(X,V,W),(X,V,Z),(X,Y,Z)]),
            ((0, 1, 0), [(X,V,Z),(X,V,W),(U,V,W),(U,V,Z)]),
            ((0, -1, 0), [(X,Y,W),(X,Y,Z),(U,Y,Z),(U,Y,W)]),
            ((0, 0, 1), [(X,Y,W),(U,Y,W),(U,V,W),(X,V,W)]),
            ((0, 0, -1), [(U,Y,Z),(X,Y,Z),(X,V,Z),(U,V,Z)]),
        ]
        groups[material].extend(faces)

    box((0, 2, 0), (4, 4, 4), 0)
    box((0, 0.15, 0), (4.4, 0.3, 4.4), 1)
    box((0, 4.02, 0), (4.5, 0.22, 4.5), 1)
    box((0, 4.22, 0), (4.2, 0.2, 4.2), 4)
    box((0.8, 4.48, -0.7), (1.1, 0.35, 0.85), 1)
    box((0, 1.1, 2.025), (0.9, 2.1, 0.08), 3)
    for x in (-1.45, 1.45):
        for y in (1.45, 3.0):
            box((x, y, 2.04), (1.0, 1.05, 0.12), 1)
            box((x, y, 2.12), (0.78, 0.82, 0.08), 2)
    for z in (-1.25, 0, 1.25):
        box((2.04, 2.65, z), (0.12, 1.4, 1.0), 1)
        box((2.12, 2.65, z), (0.08, 1.15, 0.78), 2)

    blob = bytearray()
    views, accessors, primitives = [], [], []

    def accessor(data, component, count, shape, target, bounds=None):
        while len(blob) % 4:
            blob.append(0)
        offset = len(blob)
        blob.extend(data)
        views.append({"buffer": 0, "byteOffset": offset, "byteLength": len(data), "target": target})
        entry = {"bufferView": len(views)-1, "componentType": component, "count": count, "type": shape}
        if bounds:
            entry.update({"min": bounds[0], "max": bounds[1]})
        accessors.append(entry)
        return len(accessors)-1

    for material, faces in enumerate(groups):
        positions, normals, uvs, indices = [], [], [], []
        for normal, corners in faces:
            first = len(positions)
            positions.extend(corners)
            normals.extend([normal] * 4)
            uvs.extend(((0, 1), (0, 0), (1, 0), (1, 1)))
            indices.extend(first+i for i in (0, 1, 2, 0, 2, 3))
        bounds = [[min(p[i] for p in positions) for i in range(3)],
                  [max(p[i] for p in positions) for i in range(3)]]
        position = accessor(b"".join(struct.pack("<3f", *p) for p in positions), 5126,
                            len(positions), "VEC3", 34962, bounds)
        normal = accessor(b"".join(struct.pack("<3f", *n) for n in normals), 5126,
                          len(normals), "VEC3", 34962)
        index = accessor(struct.pack("<" + "H" * len(indices), *indices), 5123,
                         len(indices), "SCALAR", 34963)
        attributes = {"POSITION": position, "NORMAL": normal}
        if textured:
            attributes["TEXCOORD_0"] = accessor(b"".join(struct.pack("<2f", *uv) for uv in uvs),
                                               5126, len(uvs), "VEC2", 34962)
        primitives.append({"attributes": attributes,
                           "indices": index, "material": material})

    document = {
        "asset": {"version": "2.0", "generator": "engine spike fixture"},
        "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}],
        "meshes": [{"primitives": primitives}],
        "materials": [{"name": name, "pbrMetallicRoughness": {
            "baseColorFactor": color, "metallicFactor": 0.0, "roughnessFactor": 0.8
        }} for name, color in COLORS],
        "buffers": [{"byteLength": len(blob)}], "bufferViews": views, "accessors": accessors,
    }
    if textured:
        while len(blob) % 4:
            blob.append(0)
        image = brick_png()
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(image)})
        blob.extend(image)
        document["images"] = [{"bufferView": len(views)-1, "mimeType": "image/png"}]
        document["textures"] = [{"source": 0}]
        document["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = {"index": 0}
        document["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = [1, 1, 1, 1]
        document["buffers"][0]["byteLength"] = len(blob)
    json_chunk = json.dumps(document, separators=(",", ":")).encode("utf-8")
    json_chunk += b" " * (-len(json_chunk) % 4)
    blob.extend(b"\0" * (-len(blob) % 4))
    total = 12 + 8 + len(json_chunk) + 8 + len(blob)
    return (struct.pack("<4sII", b"glTF", 2, total)
            + struct.pack("<I4s", len(json_chunk), b"JSON") + json_chunk
            + struct.pack("<I4s", len(blob), b"BIN\0") + blob)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    directory = Path(__file__).resolve().parents[1] / "providers/provider-render-raylib/assets"
    for name, data in (("spike_building.glb", make_glb()), ("city_building.glb", make_glb(textured=True))):
        path = directory / name
        if args.check:
            if not path.exists() or path.read_bytes() != data:
                print(f"Raylib fixture {name} is out of date.", file=sys.stderr)
                return 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    return 0


if __name__ == "__main__":
    sys.exit(main())
