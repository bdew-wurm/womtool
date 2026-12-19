# WOM Binary Format

WOM is a binary 3D model format. It is closely related to Collada/DAE and stores meshes, materials, a joint skeleton, skinning data, and (separately) animation keyframes.

All multi-byte values are **little-endian**. There is no file header, magic number, or version field: a file is simply a sequence of fields as described below.

## Primitive types

| Type | Size | Description |
| --- | --- | --- |
| `u8` | 1 byte | Unsigned byte. Booleans are stored as `u8`: `0` = false, non-zero = true. |
| `i16` | 2 bytes | Signed 16-bit integer. Used for mesh indices. |
| `i32` | 4 bytes | Signed 32-bit integer. Used for counts and string lengths. |
| `f32` | 4 bytes | IEEE 754 single-precision float. |
| `string` | variable | `i32` byte length followed by that many UTF-8 bytes. Maximum length is 65535 bytes. |
| `Matrix4` | 64 bytes | 16 `f32` values in row-major order: `m00 m01 m02 m03 m10 m11 m12 m13 m20 m21 m22 m23 m30 m31 m32 m33`. |

Counts and lengths are non-negative. A negative count or length is invalid.

## Model file

A model file consists of, in order:

1. Mesh list
2. Joint list
3. Per-mesh skinning data

### 1. Mesh list

```
i32 mesh_count
Mesh[mesh_count]
```

Each `Mesh` is:

```
u8      has_tangents
u8      has_binormal
u8      has_vertex_color
string  name
i32     vertex_count
Vertex[vertex_count]
i32     index_count
i16     indices[index_count]
i32     material_count
Material[material_count]
```

#### Vertex

Each vertex always contains position, normal, and UV coordinates, followed by optional attributes controlled by the mesh flags:

```
f32 position[3]          // x, y, z
f32 normal[3]            // x, y, z
f32 uv[2]                // u, v
f32 color[3]             // only if has_vertex_color != 0
f32 tangent[3]           // only if has_tangents != 0
f32 binormal[3]          // only if has_binormal != 0
```

The optional attributes are present for **every** vertex of the mesh when the corresponding flag is set, and absent for every vertex when it is not.

#### Indices

`index_count` signed 16-bit indices into the mesh's vertex array. Indices are non-negative and form triangles (three indices per triangle).

#### Material

```
string  texture_name
string  material_name
u8      has_properties
MaterialProperties  properties   // only if has_properties != 0
```

`MaterialProperties` is a sequence of optional fields, each preceded by a `u8` presence flag:

```
u8   has_emissive
f32  emissive[4]            // RGBA, if has_emissive != 0
u8   has_shininess
f32  shininess              // if has_shininess != 0
u8   has_specular
f32  specular[4]            // RGBA, if has_specular != 0
u8   has_transparency_color
f32  transparency_color[4]  // RGBA, if has_transparency_color != 0
```

### 2. Joint list

```
i32 joint_count
Joint[joint_count]
```

Each `Joint` is:

```
string   parent_name          // empty string for a root joint
string   name
u8       is_child_of_blend
Matrix4  bind_matrix
Matrix4  bind_offset
```

Joints form a hierarchy via `parent_name`, which refers to another joint's `name`. A joint whose `parent_name` is empty (or does not match any joint) is treated as a root.

#### Joint matrix semantics

- `bind_matrix` is the joint's world-space bind transform. `bind_offset` is the joint's local transform relative to its parent.
- For a child joint, `bind_matrix = parent.bind_matrix * bind_offset`. For a root joint, `bind_matrix = bind_offset`.
- Matrices are row-major; translation is stored in the last column (`m03`, `m13`, `m23`).
- The game loader resolves `parent_name` against joints already added, so a parent must appear before its children in the joint list.
- `is_child_of_blend` marks joints affected by the torso blend rotation; children of a blend joint inherit the flag.
- At load time, a mesh's skinning entry for a joint overwrites that joint's `bind_matrix` and `bind_offset`-derived bind data with the skinning entry's matrices. A joint with no skinning entry does not affect existing skinning.
- During forward kinematics, a root joint's total transform is its `bind_matrix` (or animation matrix); a child's total transform is `parent_total * animation_matrix` when animated, otherwise `parent_total * bind_offset` when present, otherwise `parent_total`.

### 3. Skinning data

After the joint list, there is one skinning block per mesh, in mesh order:

```
for each mesh:
    u8 has_skinning
    MeshSkinning skinning   // only if has_skinning != 0
```

`MeshSkinning` is:

```
i32 skinning_entry_count
SkinningEntry[skinning_entry_count]
```

Each `SkinningEntry` is:

```
string   joint_name
Matrix4  bind_matrix
Matrix4  bind_matrix_inverse
i32      influence_count
Influence[influence_count]
```

Each `Influence` is:

```
i32  vertex_id   // index into the mesh's vertex array
f32  weight
```

## Animation file

Animation files are a separate binary format (loaded independently of model files). They contain per-joint keyframe transforms:

```
i32 joint_count
AnimationJoint[joint_count]
```

Each `AnimationJoint` is:

```
string  name
i32     keyframe_count
KeyFrame[keyframe_count]
```

Each `KeyFrame` is:

```
Matrix4  matrix
f32      time
```

## Notes and quirks

- The game's Java loader overwrites the last keyframe matrix with the first keyframe matrix at load time. This crate preserves the raw data as stored in the file.
- The Java loader discards the blue component of vertex colors and the alpha component of transparency colors. This crate stores and round-trips all components.
- The Java loader reads indices with `ByteBuffer.getShort()`, which sign-extends them. This crate stores indices as `i16` and rejects negative values.
- Strings are limited to 65535 bytes, matching the Java loader's limit.
- Trailing bytes after the last field are rejected when parsing.
