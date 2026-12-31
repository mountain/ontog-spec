//! Share the O3 declaration reader, finite spaces and substitution checker.
pub mod context;
pub mod domain;
pub mod program;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
pub type Result<T> = std::result::Result<T, String>;
pub const PROFILE: &str = include_str!("../profile/transformations.ontog");
