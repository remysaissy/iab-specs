#![cfg_attr(docsrs, feature(doc_auto_cfg))]

pub use iab_specs_core::{DefaultExt, Error, Extension, Result};

mod ads_txt_root;
mod ads_txt_system;
mod manager_domain;
mod seller_relation_type;

pub use ads_txt_root::*;
pub use ads_txt_system::*;
pub use manager_domain::*;
pub use seller_relation_type::*;
