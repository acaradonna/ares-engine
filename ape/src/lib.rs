use std::marker::PhantomData;
use thiserror::Error;

pub use ape_sys as sys;

#[derive(Debug, Error)]
pub enum ApeError {
    #[error("null handle")] NullHandle,
}

#[repr(transparent)]
pub struct World(*mut sys::ape_world);

impl World {
    pub fn new() -> Result<Self, ApeError> {
        let w = unsafe { sys::ape_world_create() };
        if w.is_null() { return Err(ApeError::NullHandle); }
        Ok(Self(w))
    }
    pub fn version() -> (u32, u32, u32) {
        unsafe { (
            sys::ape_version_major(),
            sys::ape_version_minor(),
            sys::ape_version_patch(),
        ) }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        unsafe { sys::ape_world_destroy(self.0) }
    }
}
