//! Reader and writer for WOM binary files.
//!
//! WOM is a binary 3D model format, closely related to Collada/DAE. 
//! This crate provides full read/write support for both model 
//! files ([`WomModel`]) and animation files ([`WomAnimation`]).

mod animation;
mod error;
mod matrix;
mod model;
mod reader;
mod writer;

pub use animation::{AnimationJoint, KeyFrame, WomAnimation};
pub use error::WomError;
pub use matrix::Matrix4;
pub use model::{
    Influence, Joint, Material, MaterialProperties, Mesh, MeshSkinning, SkinningEntry, Vertex,
    WomModel,
};
