//! `hw shift` arguments.

use clap::{Args, Subcommand};

use super::PageArgs;
use crate::dates::{DateArg, parse_date_arg};

/// Employee shifts (needs the «Смены» permission).
#[derive(Debug, Clone, Subcommand)]
pub enum ShiftCommand {
    /// Shifts of one business day or a period, with check-in/out times (paginated)
    List(ShiftListArgs),
}

/// `hw shift list`; `--date` or a `--from`/`--till` period.
#[derive(Debug, Clone, Args)]
pub struct ShiftListArgs {
    /// Business day: today (default), yesterday, tomorrow or YYYY-MM-DD; the CRM applies
    /// its night shift to relative days
    #[arg(long, value_name = "DATE", value_parser = parse_date_arg, conflicts_with_all = ["from", "till"])]
    pub date: Option<DateArg>,

    /// First business day of a period (with --till): today, yesterday, tomorrow or YYYY-MM-DD
    #[arg(long, value_name = "DATE", value_parser = parse_date_arg, requires = "till")]
    pub from: Option<DateArg>,

    /// Last business day of a period (included, with --from): today, yesterday, tomorrow or
    /// YYYY-MM-DD
    #[arg(long, value_name = "DATE", value_parser = parse_date_arg, requires = "from")]
    pub till: Option<DateArg>,

    /// Only shifts of this employee (ids: `hw ref employees`)
    #[arg(long, value_name = "ID")]
    pub employee: Option<u64>,

    #[command(flatten)]
    #[allow(missing_docs)]
    pub page: PageArgs,
}
