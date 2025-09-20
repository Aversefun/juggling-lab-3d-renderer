//! 3D scene to juggling lab siteswap notation
#![warn(
    missing_docs,
    clippy::missing_docs_in_private_items,
    clippy::pedantic,
    clippy::all,
    clippy::ignore_without_reason
)]
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
#![feature(auto_traits, negative_impls)] // i don't care anymore

pub mod siteswap;
pub mod scene;
pub mod obj;
mod vec3;

pub use vec3::Vec3;

/// A trait for serializing items.
pub trait Serialize {
    /// Serializes the item into a string.
    ///
    /// # Errors
    /// If there is an error with the serialization, it should be returned.
    /// This function should NEVER panic.
    fn serialize(&self) -> anyhow::Result<String>;
}

#[cfg(test)]
mod test;