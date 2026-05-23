//! Malayalam text analysis plugin for INFINI Pizza.
//!
//! Provides a dedicated `"malayalam"` analyzer with:
//!
//! ```text
//! StandardTokenizer → IndicNormalization → MalayalamNormalization → Lowercase
//!     → DecimalDigit → Stop
//! ```
//!
//! Note: No stemmer is available for Malayalam yet. The pipeline focuses on
//! normalization, stop word removal, and Indic script canonicalization.
//!
//! ## Components
//!
//! - **MalayalamNormalizationFilter** — Malayalam-specific normalizations:
//!   - Malayalam digit normalization (൦-൯ → 0-9)
//!   - Chillu letter normalization (atomic → sequence form)
//!   - Zero-width character removal
//! - **MalayalamStopFilter** — 90+ Malayalam stop words with O(1) lookup

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

mod normalize;
mod register;
mod stop;

pub use normalize::MalayalamNormalizationFilter;
pub use register::register_all;
pub use stop::MalayalamStopFilter;
