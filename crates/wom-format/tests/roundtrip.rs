use wom_format::{
    AnimationJoint, Influence, Joint, KeyFrame, Material, MaterialProperties, Matrix4, Mesh,
    MeshSkinning, SkinningEntry, Vertex, WomAnimation, WomError, WomModel,
};

fn sample_vertex() -> Vertex {
    Vertex {
        position: [1.0, 2.0, 3.0],
        normal: [0.0, 1.0, 0.0],
        uv: [0.25, 0.75],
        color: None,
        tangent: None,
        binormal: None,
    }
}

fn sample_model() -> WomModel {
    let mut full_vertex = sample_vertex();
    full_vertex.color = Some([0.1, 0.2, 0.3]);
    full_vertex.tangent = Some([1.0, 0.0, 0.0]);
    full_vertex.binormal = Some([0.0, 0.0, 1.0]);

    let mut second_vertex = sample_vertex();
    second_vertex.color = Some([0.4, 0.5, 0.6]);
    second_vertex.tangent = Some([0.0, 1.0, 0.0]);
    second_vertex.binormal = Some([0.0, 1.0, 0.0]);

    let mesh = Mesh {
        name: "MeshA".into(),
        has_tangents: true,
        has_binormal: true,
        has_vertex_color: true,
        vertices: vec![full_vertex, second_vertex],
        indices: vec![0, 1, 0],
        materials: vec![
            Material {
                texture_name: "tex.dds".into(),
                name: "mat".into(),
                properties: Some(MaterialProperties {
                    emissive: Some([0.1, 0.2, 0.3, 1.0]),
                    shininess: Some(4.5),
                    specular: Some([0.5, 0.5, 0.5, 1.0]),
                    transparency_color: Some([1.0, 1.0, 1.0, 0.5]),
                }),
            },
            Material {
                texture_name: "plain.dds".into(),
                name: "plain".into(),
                properties: None,
            },
        ],
        skinning: Some(MeshSkinning {
            entries: vec![SkinningEntry {
                joint_name: "Root".into(),
                bind_matrix: Matrix4::identity(),
                bind_matrix_inverse: Matrix4::identity(),
                influences: vec![
                    Influence {
                        vertex_id: 0,
                        weight: 0.75,
                    },
                    Influence {
                        vertex_id: 1,
                        weight: 0.25,
                    },
                ],
            }],
        }),
    };

    let mut plain_mesh = Mesh {
        name: "MeshB".into(),
        ..Mesh::default()
    };
    plain_mesh.vertices.push(sample_vertex());
    plain_mesh.indices = vec![0, 0, 0];

    let mut bind = Matrix4::identity();
    bind.set(0, 3, 1.5);

    WomModel {
        meshes: vec![mesh, plain_mesh],
        joints: vec![
            Joint {
                name: "Root".into(),
                parent_name: String::new(),
                is_child_of_blend: false,
                bind_matrix: bind,
                bind_offset: Matrix4::identity(),
            },
            Joint {
                name: "Child".into(),
                parent_name: "Root".into(),
                is_child_of_blend: true,
                bind_matrix: Matrix4::identity(),
                bind_offset: Matrix4::identity(),
            },
        ],
    }
}

#[test]
fn model_roundtrip() {
    let model = sample_model();
    let bytes = model.to_bytes().unwrap();
    let parsed = WomModel::read(&bytes).unwrap();
    assert_eq!(model, parsed);
}

#[test]
fn model_roundtrip_via_io() {
    let model = sample_model();
    let mut buf = Vec::new();
    model.write(&mut buf).unwrap();
    let parsed = WomModel::from_reader(buf.as_slice()).unwrap();
    assert_eq!(model, parsed);
}

#[test]
fn model_json_roundtrip() {
    let model = sample_model();
    let json = serde_json::to_string_pretty(&model).unwrap();
    let parsed: WomModel = serde_json::from_str(&json).unwrap();
    assert_eq!(model, parsed);
    assert_eq!(model.to_bytes().unwrap(), parsed.to_bytes().unwrap());
}

#[test]
fn empty_model_json_roundtrip() {
    let model = WomModel::default();
    let json = serde_json::to_string_pretty(&model).unwrap();
    let parsed: WomModel = serde_json::from_str(&json).unwrap();
    assert_eq!(model, parsed);
}

#[test]
fn json_missing_fields_use_defaults() {
    let parsed: WomModel = serde_json::from_str("{}").unwrap();
    assert_eq!(parsed, WomModel::default());
}

#[test]
fn empty_model_roundtrip() {
    let model = WomModel::default();
    let bytes = model.to_bytes().unwrap();
    assert_eq!(WomModel::read(&bytes).unwrap(), model);
}

#[test]
fn animation_roundtrip() {
    let animation = WomAnimation {
        joints: vec![
            AnimationJoint {
                name: "Root".into(),
                keyframes: vec![
                    KeyFrame {
                        matrix: Matrix4::identity(),
                        time: 0.0,
                    },
                    KeyFrame {
                        matrix: Matrix4::identity(),
                        time: 1.0,
                    },
                ],
            },
            AnimationJoint {
                name: "Child".into(),
                keyframes: vec![KeyFrame {
                    matrix: Matrix4::identity(),
                    time: 0.5,
                }],
            },
        ],
    };
    let bytes = animation.to_bytes().unwrap();
    assert_eq!(WomAnimation::read(&bytes).unwrap(), animation);
}

#[test]
fn truncated_input_is_rejected() {
    let bytes = sample_model().to_bytes().unwrap();
    for len in 0..bytes.len() {
        assert!(
            WomModel::read(&bytes[..len]).is_err(),
            "prefix of length {len} should fail"
        );
    }
}

#[test]
fn trailing_data_is_rejected() {
    let mut bytes = sample_model().to_bytes().unwrap();
    bytes.push(0);
    assert!(matches!(
        WomModel::read(&bytes),
        Err(WomError::TrailingData(1))
    ));
}

#[test]
fn invalid_utf8_is_rejected() {
    // mesh count = 1, flags = 0,0,0, name length = 1, invalid byte, padding
    let mut bytes = vec![1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0xFF];
    bytes.extend_from_slice(&[0u8; 32]);
    assert!(matches!(
        WomModel::read(&bytes),
        Err(WomError::InvalidUtf8 { .. })
    ));
}

#[test]
fn string_too_long_is_rejected_on_read() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&1i32.to_le_bytes());
    bytes.extend_from_slice(&[0, 0, 0]);
    bytes.extend_from_slice(&70000i32.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 32]);
    assert!(matches!(
        WomModel::read(&bytes),
        Err(WomError::StringTooLong(70000))
    ));
}

#[test]
fn string_too_long_is_rejected_on_write() {
    let model = WomModel {
        meshes: vec![Mesh {
            name: "x".repeat(70000),
            ..Mesh::default()
        }],
        joints: Vec::new(),
    };
    assert!(matches!(
        model.to_bytes(),
        Err(WomError::StringTooLong(70000))
    ));
}

#[test]
fn negative_index_is_rejected() {
    let mut mesh = Mesh {
        name: "m".into(),
        ..Mesh::default()
    };
    mesh.indices = vec![-1];
    let model = WomModel {
        meshes: vec![mesh],
        joints: Vec::new(),
    };
    assert!(matches!(
        model.to_bytes(),
        Err(WomError::InvalidIndex { value: -1, .. })
    ));
}

#[test]
fn vertex_attribute_mismatch_is_rejected() {
    let mut vertex = sample_vertex();
    vertex.color = Some([1.0, 1.0, 1.0]);
    let model = WomModel {
        meshes: vec![Mesh {
            name: "m".into(),
            has_vertex_color: false,
            vertices: vec![vertex],
            ..Mesh::default()
        }],
        joints: Vec::new(),
    };
    assert!(matches!(
        model.to_bytes(),
        Err(WomError::VertexAttributeMismatch {
            attribute: "color",
            ..
        })
    ));
}

#[test]
fn negative_count_is_rejected() {
    let bytes = (-1i32).to_le_bytes();
    assert!(matches!(
        WomModel::read(&bytes),
        Err(WomError::NegativeLength { value: -1, .. })
    ));
}
