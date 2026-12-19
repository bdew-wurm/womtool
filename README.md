# womtool

Command-line tool for inspecting and modifying WOM model files.

## Usage

```
womtool <COMMAND>
```

### `info`

Print information about a WOM model file: meshes, vertices, materials, skinning, and the joint hierarchy.

```
womtool info <filename>
```

### `add-joint`

Add a new joint to a WOM model file. Existing geometry, skinning, and joints are left unchanged.

```
womtool add-joint [OPTIONS] <filename> <jointname>
```

| Option | Description |
| --- | --- |
| `--out <filename>` | Output file path. Defaults to `<filename>` with `.wom` replaced by `-modified.wom` (`Horse_main.wom` → `Horse_main-modified.wom`). |
| `--parent <parentname>` | Parent joint name. Defaults to adding the joint as a new root joint. |
| `--offset <x,y,z>` | Offset from the parent, in the parent's local space. Defaults to `0,0,0`. |

Translation matrix is derived from the `--offset` values for the joint relative to its parent.

A child inherits `is_child_of_blend` from its parent.

Examples:

```
womtool add-joint Wolf_main_bp.wom NullMount0 --parent SpineTop --out test-data/wolf-mount.wom --offset 0,0.1,-0.1
```

## Binary Format Documentation

See [wom-format.md](wom-format.md) for WOM binary format specification (work in progress).

## License

MIT — see [LICENSE.md](LICENSE.md).
