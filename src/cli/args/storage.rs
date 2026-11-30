//! `hw storage` arguments.

use clap::{Args, Subcommand, ValueEnum};

use super::{ApiName, PageArgs};
use crate::dates::{DateArg, parse_date_arg};

/// Storages, stock and purchases (needs the «Склад» permission).
#[derive(Debug, Clone, Subcommand)]
pub enum StorageCommand {
    /// Storages, in interface order
    List,
    /// Stock balances on one storage, non-zero only by default (paginated)
    Stock(StockArgs),
    /// Purchases of one business day, earliest first
    Purchases(PurchasesArgs),
}

/// `hw storage stock`.
#[derive(Debug, Clone, Args)]
pub struct StockArgs {
    /// Storage id (ids: `hw storage list`)
    #[arg(value_name = "ID")]
    pub id: u64,

    /// Only items whose name contains TEXT
    #[arg(long, value_name = "TEXT")]
    pub search: Option<String>,

    /// Only items of this category (ids: `hw product categories`)
    #[arg(long, value_name = "ID")]
    pub category: Option<u64>,

    /// Only items of this type
    #[arg(long = "type", value_name = "TYPE")]
    pub kind: Option<StockType>,

    /// Include items with a zero balance
    #[arg(long)]
    pub with_zero: bool,

    #[command(flatten)]
    #[allow(missing_docs)]
    pub page: PageArgs,
}

/// `--type` values of `hw storage stock`: the only kinds a storage holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StockType {
    /// Goods sold as they are
    Product,
    /// Ingredients of dishes
    Ingredient,
}

impl ApiName for StockType {
    fn api_name(&self) -> &'static str {
        match self {
            StockType::Product => "product",
            StockType::Ingredient => "ingredient",
        }
    }
}

/// `hw storage purchases`.
#[derive(Debug, Clone, Args)]
pub struct PurchasesArgs {
    /// Business day: today, yesterday, tomorrow or YYYY-MM-DD
    #[arg(long, value_name = "DATE", value_parser = parse_date_arg)]
    pub date: DateArg,

    /// Only purchases into this storage (ids: `hw storage list`)
    #[arg(long, value_name = "ID")]
    pub storage: Option<u64>,

    /// Nested data to include (comma-separated or repeated)
    #[arg(long, value_name = "FIELD", value_delimiter = ',')]
    pub expand: Vec<PurchaseExpand>,
}

/// `--expand` values of `hw storage purchases`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum PurchaseExpand {
    /// The purchased product
    Product,
    /// The receiving storage
    Storage,
}

impl ApiName for PurchaseExpand {
    fn api_name(&self) -> &'static str {
        match self {
            PurchaseExpand::Product => "product",
            PurchaseExpand::Storage => "storage",
        }
    }
}
