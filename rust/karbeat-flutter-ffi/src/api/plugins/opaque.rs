use flutter_rust_bridge::frb;
use karbeat_plugin_api::types::{BufferDataType, SharedBuffer};

use crate::api::plugins::BufferDataTypeDto;

#[frb(opaque)]
#[derive(Clone)]
pub struct ZeroCopyHandle {
    buffer: SharedBuffer,
}

impl ZeroCopyHandle {
    /// Tells Dart what kind of TypedList to create
    #[frb(sync)]
    pub fn data_type(&self) -> BufferDataTypeDto {
        let data_type_want = match &self.buffer {
            SharedBuffer::Float32(_) => BufferDataType::Float32,
            SharedBuffer::Uint8(_) => BufferDataType::Uint8,
            SharedBuffer::Int32(_) => BufferDataType::Int32,
            SharedBuffer::Int8(_) => BufferDataType::Int8,
        };
        data_type_want.into()
    }
    /// Gets the raw memory address
    #[frb(sync)]
    pub fn memory_address(&self) -> usize {
        match &self.buffer {
            SharedBuffer::Float32(b) => b.as_ptr() as usize,
            SharedBuffer::Uint8(b) => b.as_ptr() as usize,
            SharedBuffer::Int32(b) => b.as_ptr() as usize,
            SharedBuffer::Int8(b) => b.as_ptr() as usize,
        }
    }
    /// Gets the number of elements
    #[frb(sync)]
    pub fn length_elements(&self) -> usize {
        match &self.buffer {
            SharedBuffer::Float32(b) => b.len(),
            SharedBuffer::Uint8(b) => b.len(),
            SharedBuffer::Int32(b) => b.len(),
            SharedBuffer::Int8(b) => b.len(),
        }
    }

    /// Rust-side constructor; Dart only ever receives handles from the engine.
    #[frb(ignore)]
    pub fn new(buffer: SharedBuffer) -> Self {
        Self { buffer }
    }
}
