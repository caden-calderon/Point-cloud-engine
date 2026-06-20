use thiserror::Error;

use crate::frame::{CoordinateSpace, FrameHeader};

pub type StablePointId = u64;

#[derive(Clone, Debug, PartialEq)]
pub struct PointCloudFrame {
    pub header: FrameHeader,
    positions: Vec<[f32; 3]>,
    colors: Vec<[u8; 4]>,
    ids: Vec<StablePointId>,
    count: usize,
}

impl PointCloudFrame {
    pub fn with_capacity(
        header: FrameHeader,
        coordinate_space: CoordinateSpace,
        capacity: usize,
    ) -> Self {
        Self {
            header: header.with_coordinate_space(coordinate_space),
            positions: vec![[0.0; 3]; capacity],
            colors: vec![[0, 0, 0, 0]; capacity],
            ids: vec![0; capacity],
            count: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.positions.len()
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn clear(&mut self) {
        self.count = 0;
    }

    pub fn push(
        &mut self,
        position: [f32; 3],
        color: [u8; 4],
        id: StablePointId,
    ) -> Result<(), PointCloudError> {
        if self.count == self.capacity() {
            return Err(PointCloudError::CapacityExceeded {
                capacity: self.capacity(),
            });
        }

        self.positions[self.count] = position;
        self.colors[self.count] = color;
        self.ids[self.count] = id;
        self.count += 1;
        Ok(())
    }

    pub fn active_positions(&self) -> &[[f32; 3]] {
        &self.positions[..self.count]
    }

    pub fn active_colors(&self) -> &[[u8; 4]] {
        &self.colors[..self.count]
    }

    pub fn active_ids(&self) -> &[StablePointId] {
        &self.ids[..self.count]
    }
}

#[derive(Debug, Error)]
pub enum PointCloudError {
    #[error("point cloud capacity exceeded: {capacity}")]
    CapacityExceeded { capacity: usize },
}

#[cfg(test)]
mod tests {
    use crate::frame::{CoordinateSpace, FrameId, FrameTimestamp};

    use super::*;

    #[test]
    fn active_count_is_separate_from_capacity() {
        let header = FrameHeader::new(
            "test",
            FrameId(7),
            FrameTimestamp::ZERO,
            CoordinateSpace::GeneratedDepthCameraMeters,
        );
        let mut points = PointCloudFrame::with_capacity(header, CoordinateSpace::EngineWorld, 4);

        points.push([1.0, 2.0, 3.0], [255, 0, 0, 255], 9).unwrap();

        assert_eq!(points.capacity(), 4);
        assert_eq!(points.count(), 1);
        assert_eq!(points.active_positions(), &[[1.0, 2.0, 3.0]]);
        assert_eq!(points.active_ids(), &[9]);
    }
}
