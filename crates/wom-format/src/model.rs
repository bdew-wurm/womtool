use std::io::{Read, Write};

use serde::{Deserialize, Serialize};

use crate::error::WomError;
use crate::matrix::Matrix4;
use crate::reader::Reader;
use crate::writer::Writer;

/// A complete WOM model: a list of meshes and a skeleton of joints.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WomModel {
    pub meshes: Vec<Mesh>,
    pub joints: Vec<Joint>,
}

/// A single mesh with its geometry, materials and optional skinning data.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mesh {
    pub name: String,
    pub has_tangents: bool,
    pub has_binormal: bool,
    pub has_vertex_color: bool,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<i16>,
    pub materials: Vec<Material>,
    pub skinning: Option<MeshSkinning>,
}

/// A vertex with position, normal, texture coordinates and optional attributes.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: Option<[f32; 3]>,
    pub tangent: Option<[f32; 3]>,
    pub binormal: Option<[f32; 3]>,
}

/// A material referencing a texture, with optional shading properties.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Material {
    pub texture_name: String,
    pub name: String,
    pub properties: Option<MaterialProperties>,
}

/// Optional material properties. Each field is present only if its flag was set.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MaterialProperties {
    pub emissive: Option<[f32; 4]>,
    pub shininess: Option<f32>,
    pub specular: Option<[f32; 4]>,
    pub transparency_color: Option<[f32; 4]>,
}

/// A skeleton joint with its parent reference and bind matrices.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Joint {
    pub name: String,
    pub parent_name: String,
    pub is_child_of_blend: bool,
    pub bind_matrix: Matrix4,
    pub bind_offset: Matrix4,
}

/// Skinning data attached to a mesh.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MeshSkinning {
    pub entries: Vec<SkinningEntry>,
}

/// Skinning data for one joint: bind matrices and per-vertex influences.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SkinningEntry {
    pub joint_name: String,
    pub bind_matrix: Matrix4,
    pub bind_matrix_inverse: Matrix4,
    pub influences: Vec<Influence>,
}

/// A single vertex influence of a joint.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Influence {
    pub vertex_id: i32,
    pub weight: f32,
}

impl WomModel {
    /// Parses a model from a complete byte slice. Trailing bytes are rejected.
    pub fn read(data: &[u8]) -> Result<Self, WomError> {
        let mut reader = Reader::new(data);
        let model = Self::read_from(&mut reader)?;
        reader.finish()?;
        Ok(model)
    }

    /// Reads a model from any [`Read`] source.
    pub fn from_reader(mut reader: impl Read) -> Result<Self, WomError> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        Self::read(&data)
    }

    fn read_from(reader: &mut Reader<'_>) -> Result<Self, WomError> {
        let mesh_count = reader.read_count(19)?;
        let mut meshes = Vec::with_capacity(mesh_count);
        for _ in 0..mesh_count {
            meshes.push(Mesh::read_from(reader)?);
        }

        let joint_count = reader.read_count(137)?;
        let mut joints = Vec::with_capacity(joint_count);
        for _ in 0..joint_count {
            joints.push(Joint::read_from(reader)?);
        }

        for mesh in &mut meshes {
            if reader.read_bool()? {
                mesh.skinning = Some(MeshSkinning::read_from(reader)?);
            }
        }

        Ok(Self { meshes, joints })
    }

    /// Serializes the model to a new byte vector.
    pub fn to_bytes(&self) -> Result<Vec<u8>, WomError> {
        let mut writer = Writer::new();
        self.write_to_writer(&mut writer)?;
        Ok(writer.into_bytes())
    }

    /// Writes the model to any [`Write`] sink.
    pub fn write(&self, writer: &mut impl Write) -> Result<(), WomError> {
        let bytes = self.to_bytes()?;
        writer.write_all(&bytes)?;
        Ok(())
    }

    fn write_to_writer(&self, writer: &mut Writer) -> Result<(), WomError> {
        writer.write_count(self.meshes.len())?;
        for mesh in &self.meshes {
            mesh.write_to(writer)?;
        }

        writer.write_count(self.joints.len())?;
        for joint in &self.joints {
            joint.write_to(writer)?;
        }

        for mesh in &self.meshes {
            match &mesh.skinning {
                Some(skinning) => {
                    writer.write_bool(true);
                    skinning.write_to(writer)?;
                }
                None => writer.write_bool(false),
            }
        }

        Ok(())
    }
}

impl Mesh {
    fn read_from(reader: &mut Reader<'_>) -> Result<Self, WomError> {
        let has_tangents = reader.read_bool()?;
        let has_binormal = reader.read_bool()?;
        let has_vertex_color = reader.read_bool()?;
        let name = reader.read_string()?;

        let vertex_count = reader.read_count(32)?;
        let mut vertices = Vec::with_capacity(vertex_count);
        for _ in 0..vertex_count {
            vertices.push(Vertex::read_from(
                reader,
                has_tangents,
                has_binormal,
                has_vertex_color,
            )?);
        }

        let index_count = reader.read_count(2)?;
        let mut indices = Vec::with_capacity(index_count);
        for _ in 0..index_count {
            let offset = reader.position();
            let index = reader.read_i16()?;
            if index < 0 {
                return Err(WomError::InvalidIndex {
                    value: index,
                    offset,
                });
            }
            indices.push(index);
        }

        let material_count = reader.read_count(9)?;
        let mut materials = Vec::with_capacity(material_count);
        for _ in 0..material_count {
            materials.push(Material::read_from(reader)?);
        }

        Ok(Self {
            name,
            has_tangents,
            has_binormal,
            has_vertex_color,
            vertices,
            indices,
            materials,
            skinning: None,
        })
    }

    fn write_to(&self, writer: &mut Writer) -> Result<(), WomError> {
        writer.write_bool(self.has_tangents);
        writer.write_bool(self.has_binormal);
        writer.write_bool(self.has_vertex_color);
        writer.write_string(&self.name)?;

        writer.write_count(self.vertices.len())?;
        for (index, vertex) in self.vertices.iter().enumerate() {
            vertex.validate(self, index)?;
            vertex.write_to(writer);
        }

        writer.write_count(self.indices.len())?;
        for &index in &self.indices {
            if index < 0 {
                return Err(WomError::InvalidIndex {
                    value: index,
                    offset: writer.len(),
                });
            }
            writer.write_i16(index);
        }

        writer.write_count(self.materials.len())?;
        for material in &self.materials {
            material.write_to(writer)?;
        }

        Ok(())
    }
}

impl Vertex {
    fn read_from(
        reader: &mut Reader<'_>,
        has_tangents: bool,
        has_binormal: bool,
        has_vertex_color: bool,
    ) -> Result<Self, WomError> {
        let position = reader.read_f32_array::<3>()?;
        let normal = reader.read_f32_array::<3>()?;
        let uv = reader.read_f32_array::<2>()?;
        let color = if has_vertex_color {
            Some(reader.read_f32_array::<3>()?)
        } else {
            None
        };
        let tangent = if has_tangents {
            Some(reader.read_f32_array::<3>()?)
        } else {
            None
        };
        let binormal = if has_binormal {
            Some(reader.read_f32_array::<3>()?)
        } else {
            None
        };
        Ok(Self {
            position,
            normal,
            uv,
            color,
            tangent,
            binormal,
        })
    }

    fn validate(&self, mesh: &Mesh, vertex_index: usize) -> Result<(), WomError> {
        let checks = [
            ("color", self.color.is_some(), mesh.has_vertex_color),
            ("tangent", self.tangent.is_some(), mesh.has_tangents),
            ("binormal", self.binormal.is_some(), mesh.has_binormal),
        ];
        for (attribute, present, expected) in checks {
            if present != expected {
                return Err(WomError::VertexAttributeMismatch {
                    mesh: mesh.name.clone(),
                    vertex: vertex_index,
                    attribute,
                    present,
                    expected,
                });
            }
        }
        Ok(())
    }

    fn write_to(&self, writer: &mut Writer) {
        writer.write_f32_array(&self.position);
        writer.write_f32_array(&self.normal);
        writer.write_f32_array(&self.uv);
        if let Some(color) = &self.color {
            writer.write_f32_array(color);
        }
        if let Some(tangent) = &self.tangent {
            writer.write_f32_array(tangent);
        }
        if let Some(binormal) = &self.binormal {
            writer.write_f32_array(binormal);
        }
    }
}

impl Material {
    fn read_from(reader: &mut Reader<'_>) -> Result<Self, WomError> {
        let texture_name = reader.read_string()?;
        let name = reader.read_string()?;
        let properties = if reader.read_bool()? {
            Some(MaterialProperties::read_from(reader)?)
        } else {
            None
        };
        Ok(Self {
            texture_name,
            name,
            properties,
        })
    }

    fn write_to(&self, writer: &mut Writer) -> Result<(), WomError> {
        writer.write_string(&self.texture_name)?;
        writer.write_string(&self.name)?;
        match &self.properties {
            Some(properties) => {
                writer.write_bool(true);
                properties.write_to(writer);
            }
            None => writer.write_bool(false),
        }
        Ok(())
    }
}

impl MaterialProperties {
    fn read_from(reader: &mut Reader<'_>) -> Result<Self, WomError> {
        let emissive = if reader.read_bool()? {
            Some(reader.read_f32_array::<4>()?)
        } else {
            None
        };
        let shininess = if reader.read_bool()? {
            Some(reader.read_f32()?)
        } else {
            None
        };
        let specular = if reader.read_bool()? {
            Some(reader.read_f32_array::<4>()?)
        } else {
            None
        };
        let transparency_color = if reader.read_bool()? {
            Some(reader.read_f32_array::<4>()?)
        } else {
            None
        };
        Ok(Self {
            emissive,
            shininess,
            specular,
            transparency_color,
        })
    }

    fn write_to(&self, writer: &mut Writer) {
        match &self.emissive {
            Some(value) => {
                writer.write_bool(true);
                writer.write_f32_array(value);
            }
            None => writer.write_bool(false),
        }
        match &self.shininess {
            Some(value) => {
                writer.write_bool(true);
                writer.write_f32(*value);
            }
            None => writer.write_bool(false),
        }
        match &self.specular {
            Some(value) => {
                writer.write_bool(true);
                writer.write_f32_array(value);
            }
            None => writer.write_bool(false),
        }
        match &self.transparency_color {
            Some(value) => {
                writer.write_bool(true);
                writer.write_f32_array(value);
            }
            None => writer.write_bool(false),
        }
    }
}

impl Joint {
    fn read_from(reader: &mut Reader<'_>) -> Result<Self, WomError> {
        let parent_name = reader.read_string()?;
        let name = reader.read_string()?;
        let is_child_of_blend = reader.read_bool()?;
        let bind_matrix = reader.read_matrix()?;
        let bind_offset = reader.read_matrix()?;
        Ok(Self {
            name,
            parent_name,
            is_child_of_blend,
            bind_matrix,
            bind_offset,
        })
    }

    fn write_to(&self, writer: &mut Writer) -> Result<(), WomError> {
        writer.write_string(&self.parent_name)?;
        writer.write_string(&self.name)?;
        writer.write_bool(self.is_child_of_blend);
        writer.write_matrix(&self.bind_matrix);
        writer.write_matrix(&self.bind_offset);
        Ok(())
    }
}

impl MeshSkinning {
    fn read_from(reader: &mut Reader<'_>) -> Result<Self, WomError> {
        let entry_count = reader.read_count(136)?;
        let mut entries = Vec::with_capacity(entry_count);
        for _ in 0..entry_count {
            entries.push(SkinningEntry::read_from(reader)?);
        }
        Ok(Self { entries })
    }

    fn write_to(&self, writer: &mut Writer) -> Result<(), WomError> {
        writer.write_count(self.entries.len())?;
        for entry in &self.entries {
            entry.write_to(writer)?;
        }
        Ok(())
    }
}

impl SkinningEntry {
    fn read_from(reader: &mut Reader<'_>) -> Result<Self, WomError> {
        let joint_name = reader.read_string()?;
        let bind_matrix = reader.read_matrix()?;
        let bind_matrix_inverse = reader.read_matrix()?;
        let influence_count = reader.read_count(8)?;
        let mut influences = Vec::with_capacity(influence_count);
        for _ in 0..influence_count {
            influences.push(Influence {
                vertex_id: reader.read_i32()?,
                weight: reader.read_f32()?,
            });
        }
        Ok(Self {
            joint_name,
            bind_matrix,
            bind_matrix_inverse,
            influences,
        })
    }

    fn write_to(&self, writer: &mut Writer) -> Result<(), WomError> {
        writer.write_string(&self.joint_name)?;
        writer.write_matrix(&self.bind_matrix);
        writer.write_matrix(&self.bind_matrix_inverse);
        writer.write_count(self.influences.len())?;
        for influence in &self.influences {
            writer.write_i32(influence.vertex_id);
            writer.write_f32(influence.weight);
        }
        Ok(())
    }
}
