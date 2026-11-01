// @spec NC-ZOO-ABI-006
//! `nc-zoo`: the murmuration simulation (`docs/intent/zoo/zoo-design.md`).
pub mod consts;
pub mod encode;
pub mod gen;
pub mod layout;
pub mod rules;
pub mod sim;

#[cfg(feature = "native")]
pub mod run;

#[cfg(target_arch = "wasm32")]
pub mod wasm;
