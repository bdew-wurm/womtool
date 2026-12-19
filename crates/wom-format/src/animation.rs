use std::io::{Read, Write};

use crate::error::WomError;
use crate::matrix::Matrix4;
use crate::reader::Reader;
use crate::writer::Writer;

/// A WOM animation: per-joint keyframe matrices over time.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WomAnimation {
    pub joints: Vec<AnimationJoint>,
}

/// Keyframes for a single joint.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimationJoint {
    pub name: String,
    pub keyframes: Vec<KeyFrame>,
}

/// A single keyframe: a transform matrix at a point in time.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeyFrame {
    pub matrix: Matrix4,
    pub time: f32,
}

impl WomAnimation {
    /// Parses an animation from a complete byte slice. Trailing bytes are rejected.
    pub fn read(data: &[u8]) -> Result<Self, WomError> {
        let mut reader = Reader::new(data);
        let animation = Self::read_from(&mut reader)?;
        reader.finish()?;
        Ok(animation)
    }

    /// Reads an animation from any [`Read`] source.
    pub fn from_reader(mut reader: impl Read) -> Result<Self, WomError> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        Self::read(&data)
    }

    fn read_from(reader: &mut Reader<'_>) -> Result<Self, WomError> {
        let joint_count = reader.read_count(8)?;
        let mut joints = Vec::with_capacity(joint_count);
        for _ in 0..joint_count {
            let name = reader.read_string()?;
            let keyframe_count = reader.read_count(68)?;
            let mut keyframes = Vec::with_capacity(keyframe_count);
            for _ in 0..keyframe_count {
                keyframes.push(KeyFrame {
                    matrix: reader.read_matrix()?,
                    time: reader.read_f32()?,
                });
            }
            joints.push(AnimationJoint { name, keyframes });
        }
        Ok(Self { joints })
    }

    /// Serializes the animation to a new byte vector.
    pub fn to_bytes(&self) -> Result<Vec<u8>, WomError> {
        let mut writer = Writer::new();
        self.write_to_writer(&mut writer)?;
        Ok(writer.into_bytes())
    }

    /// Writes the animation to any [`Write`] sink.
    pub fn write(&self, writer: &mut impl Write) -> Result<(), WomError> {
        let bytes = self.to_bytes()?;
        writer.write_all(&bytes)?;
        Ok(())
    }

    fn write_to_writer(&self, writer: &mut Writer) -> Result<(), WomError> {
        writer.write_count(self.joints.len())?;
        for joint in &self.joints {
            writer.write_string(&joint.name)?;
            writer.write_count(joint.keyframes.len())?;
            for keyframe in &joint.keyframes {
                writer.write_matrix(&keyframe.matrix);
                writer.write_f32(keyframe.time);
            }
        }
        Ok(())
    }
}
