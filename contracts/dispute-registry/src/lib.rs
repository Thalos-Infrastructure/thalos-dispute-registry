#![no_std]

mod contract;
mod error;
#[allow(dead_code)]
mod events {
    pub mod handler;
}
mod storage {
    pub mod types;
}

mod core {
    pub mod case;
}

#[cfg(test)]
mod tests;

pub use crate::contract::DisputeRegistryContract;
pub use crate::error::Error;
pub use crate::storage::types::{Case, Share, Status};
