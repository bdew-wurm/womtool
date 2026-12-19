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

### `import`

Convert another format to a WOM model file.

```
womtool import [OPTIONS] <fromfile> <tofile>
```

| Option | Description |
| --- | --- |
| `-f`, `--format <format>` | Input format. Supported: `json`. If omitted, guessed from `<fromfile>`'s extension. |

Example:

```
womtool import Horse_main.json Horse_main.wom
```

### `export`

Convert a WOM model file to another format. JSON output is pretty printed.

```
womtool export [OPTIONS] <fromfile> <tofile>
```

| Option | Description |
| --- | --- |
| `-f`, `--format <format>` | Output format. Supported: `json`. If omitted, guessed from `<tofile>`'s extension. |

Example:

```
womtool export Horse_main.wom Horse_main.json
```

## Binary Format Documentation

See [wom-format.md](wom-format.md) for WOM binary format specification (work in progress).

## License

Distributed under the MIT License. See [LICENSE.md](LICENSE.md) for more information.
