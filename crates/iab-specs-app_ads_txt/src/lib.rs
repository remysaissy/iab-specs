#![cfg_attr(docsrs, feature(doc_auto_cfg))]

pub use iab_specs_ads_txt::{AdsTxtSystem, SellerRelationType};
pub use iab_specs_core::{DefaultExt, Error, Extension, Result};

mod app_ads_txt_root;

pub use app_ads_txt_root::*;
