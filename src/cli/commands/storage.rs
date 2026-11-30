//! `hw storage` — storages, stock balances (paginated) and daily purchases.

use jiff::Timestamp;

use super::{Outcome, fetch, fetch_paged};
use crate::cli::args::{ApiName, PurchasesArgs, StockArgs, StorageCommand, join_api_names};
use crate::client::{Api, Query};
use crate::dates::DateResolver;

/// Runs `hw storage <command>`; `now` resolves relative dates.
pub fn run(command: &StorageCommand, api: &dyn Api, now: Timestamp) -> anyhow::Result<Outcome> {
    match command {
        StorageCommand::List => fetch(api, "/api/storages", &Query::new()),
        StorageCommand::Stock(args) => stock(args, api),
        StorageCommand::Purchases(args) => purchases(args, api, now),
    }
}

fn stock(args: &StockArgs, api: &dyn Api) -> anyhow::Result<Outcome> {
    let mut query = Query::new();
    query
        .push_opt("search", args.search.as_deref())
        .push_opt("category_id", args.category)
        .push_opt("type", args.kind.map(|kind| kind.api_name()))
        .push_opt("with_zero", args.with_zero.then_some("1"));
    let path = format!("/api/storage/{}/stock", args.id);
    fetch_paged(api, &path, query, &args.page)
}

fn purchases(args: &PurchasesArgs, api: &dyn Api, now: Timestamp) -> anyhow::Result<Outcome> {
    let dates = DateResolver::new(api, now);
    let mut query = Query::new();
    query
        .push("date", dates.resolve(args.date)?)
        .push_opt("storage_id", args.storage)
        .push_opt("expand", join_api_names(&args.expand, ","));
    fetch(api, "/api/purchases", &query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::args::{PageArgs, PurchaseExpand, StockType};
    use crate::cli::commands::pairs;
    use crate::client::Pagination;
    use crate::dates::DateArg;
    use crate::test_util::FakeApi;
    use jiff::civil::date;
    use serde_json::json;

    #[test]
    fn list_hits_storages() {
        let api = FakeApi::new().with_json("/api/storages", json!([]));
        run(&StorageCommand::List, &api, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(api.requests(), vec![("/api/storages".to_owned(), vec![])]);
    }

    fn stock_args(id: u64) -> StockArgs {
        StockArgs {
            id,
            search: None,
            category: None,
            kind: None,
            with_zero: false,
            page: PageArgs::default(),
        }
    }

    #[test]
    fn stock_maps_every_filter() {
        let api = FakeApi::new().with_json("/api/storage/3/stock", json!([]));
        let args = StockArgs {
            search: Some("табак".into()),
            category: Some(24),
            kind: Some(StockType::Ingredient),
            with_zero: true,
            page: PageArgs {
                page: Some(2),
                per_page: Some(10),
                all: false,
            },
            ..stock_args(3)
        };
        run(&StorageCommand::Stock(args), &api, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(
            api.requests(),
            vec![(
                "/api/storage/3/stock".to_owned(),
                pairs(&[
                    ("search", "табак"),
                    ("category_id", "24"),
                    ("type", "ingredient"),
                    ("with_zero", "1"),
                    ("page", "2"),
                    ("per-page", "10"),
                ])
            )]
        );
    }

    #[test]
    fn stock_without_filters_omits_with_zero() {
        let api = FakeApi::new().with_json("/api/storage/1/stock", json!([]));
        run(
            &StorageCommand::Stock(stock_args(1)),
            &api,
            Timestamp::UNIX_EPOCH,
        )
        .unwrap();
        assert_eq!(
            api.requests(),
            vec![("/api/storage/1/stock".to_owned(), vec![])]
        );
    }

    #[test]
    fn stock_all_walks_pages_with_per_page_100() {
        let page = |current| Pagination {
            total_count: 2,
            page_count: 2,
            current_page: current,
            per_page: 100,
        };
        let api = FakeApi::new()
            .with_page("/api/storage/3/stock", json!([{"id": 1}]), page(1))
            .with_page("/api/storage/3/stock", json!([{"id": 2}]), page(2));
        let args = StockArgs {
            with_zero: true,
            page: PageArgs {
                page: None,
                per_page: None,
                all: true,
            },
            ..stock_args(3)
        };
        let outcome = run(&StorageCommand::Stock(args), &api, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(outcome.json_value(), Some(&json!([{"id": 1}, {"id": 2}])));
        assert_eq!(
            api.requests()[1],
            (
                "/api/storage/3/stock".to_owned(),
                pairs(&[("with_zero", "1"), ("page", "2"), ("per-page", "100")])
            )
        );
    }

    #[test]
    fn purchases_with_absolute_date_skips_settings() {
        let api = FakeApi::new().with_json("/api/purchases", json!([]));
        let args = PurchasesArgs {
            date: DateArg::On(date(2026, 9, 30)),
            storage: Some(1),
            expand: vec![PurchaseExpand::Product, PurchaseExpand::Storage],
        };
        run(
            &StorageCommand::Purchases(args),
            &api,
            Timestamp::UNIX_EPOCH,
        )
        .unwrap();
        assert_eq!(
            api.requests(),
            vec![(
                "/api/purchases".to_owned(),
                pairs(&[
                    ("date", "2026-09-30"),
                    ("storage_id", "1"),
                    ("expand", "product,storage")
                ])
            )]
        );
    }

    #[test]
    fn purchases_resolves_relative_date_via_settings() {
        let api = FakeApi::new()
            .with_json(
                "/api/settings",
                json!({"midnight": "6", "timezone": "Asia/Yekaterinburg"}),
            )
            .with_json("/api/purchases", json!([]));
        let now: Timestamp = "2026-10-02T22:00:00Z".parse().unwrap();
        let args = PurchasesArgs {
            date: DateArg::Today,
            storage: None,
            expand: vec![],
        };
        run(&StorageCommand::Purchases(args), &api, now).unwrap();
        assert_eq!(
            api.requests(),
            vec![
                ("/api/settings".to_owned(), vec![]),
                (
                    "/api/purchases".to_owned(),
                    pairs(&[("date", "2026-10-02")])
                ),
            ]
        );
    }
}
