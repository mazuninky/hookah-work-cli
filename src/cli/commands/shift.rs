//! `hw shift` — employee shifts of a business day or a period (paginated).
//!
//! `--date` goes out literally (the endpoint applies the night shift itself); the ends of a
//! `--from`/`--till` period are resolved to `YYYY-MM-DD` on the client.

use jiff::Timestamp;

use super::{Outcome, fetch_paged};
use crate::cli::args::{ShiftCommand, ShiftListArgs};
use crate::client::{Api, Query};
use crate::dates::DateResolver;

/// Runs `hw shift <command>`; `now` resolves relative period ends.
pub fn run(command: &ShiftCommand, api: &dyn Api, now: Timestamp) -> anyhow::Result<Outcome> {
    match command {
        ShiftCommand::List(args) => list(args, api, now),
    }
}

fn list(args: &ShiftListArgs, api: &dyn Api, now: Timestamp) -> anyhow::Result<Outcome> {
    let dates = DateResolver::new(api, now);
    let mut query = Query::new();
    query.push_opt("date", args.date.map(|d| d.literal()));
    if let (Some(from), Some(till)) = (args.from, args.till) {
        query
            .push("from", dates.resolve(from)?)
            .push("till", dates.resolve(till)?);
    }
    query.push_opt("employee_id", args.employee);
    fetch_paged(api, "/api/shifts", query, &args.page)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::args::PageArgs;
    use crate::cli::commands::pairs;
    use crate::client::Pagination;
    use crate::dates::DateArg;
    use crate::test_util::FakeApi;
    use jiff::civil::date;
    use serde_json::json;

    fn args(date: Option<DateArg>, from: Option<DateArg>, till: Option<DateArg>) -> ShiftListArgs {
        ShiftListArgs {
            date,
            from,
            till,
            employee: None,
            page: PageArgs::default(),
        }
    }

    #[test]
    fn list_sends_relative_date_literally_with_employee_and_page() {
        let api = FakeApi::new().with_json("/api/shifts", json!([]));
        let mut list = args(Some(DateArg::Yesterday), None, None);
        list.employee = Some(7);
        list.page = PageArgs {
            page: Some(2),
            per_page: Some(50),
            all: false,
        };
        run(&ShiftCommand::List(list), &api, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(
            api.requests(),
            vec![(
                "/api/shifts".to_owned(),
                pairs(&[
                    ("date", "yesterday"),
                    ("employee_id", "7"),
                    ("page", "2"),
                    ("per-page", "50"),
                ])
            )]
        );
    }

    #[test]
    fn list_without_filters_sends_no_query() {
        let api = FakeApi::new().with_json("/api/shifts", json!([]));
        run(
            &ShiftCommand::List(args(None, None, None)),
            &api,
            Timestamp::UNIX_EPOCH,
        )
        .unwrap();
        assert_eq!(api.requests(), vec![("/api/shifts".to_owned(), vec![])]);
    }

    #[test]
    fn list_resolves_relative_period_end_via_settings() {
        let api = FakeApi::new()
            .with_json(
                "/api/settings",
                json!({"midnight": "6", "timezone": "Asia/Yekaterinburg"}),
            )
            .with_json("/api/shifts", json!([]));
        let now: Timestamp = "2026-10-03T02:00:00Z".parse().unwrap();
        let list = args(
            None,
            Some(DateArg::On(date(2026, 9, 1))),
            Some(DateArg::Today),
        );
        run(&ShiftCommand::List(list), &api, now).unwrap();
        assert_eq!(
            api.requests(),
            vec![
                ("/api/settings".to_owned(), vec![]),
                (
                    "/api/shifts".to_owned(),
                    pairs(&[("from", "2026-09-01"), ("till", "2026-10-03")])
                ),
            ]
        );
    }

    #[test]
    fn list_resolves_two_relative_period_ends_with_one_settings_request() {
        let api = FakeApi::new()
            .with_json(
                "/api/settings",
                json!({"midnight": "6", "timezone": "Asia/Yekaterinburg"}),
            )
            .with_json("/api/shifts", json!([]));
        let now: Timestamp = "2026-10-03T02:00:00Z".parse().unwrap();
        let list = args(None, Some(DateArg::Yesterday), Some(DateArg::Today));
        run(&ShiftCommand::List(list), &api, now).unwrap();
        assert_eq!(
            api.requests(),
            vec![
                ("/api/settings".to_owned(), vec![]),
                (
                    "/api/shifts".to_owned(),
                    pairs(&[("from", "2026-10-02"), ("till", "2026-10-03")])
                ),
            ]
        );
    }

    #[test]
    fn list_all_walks_pages_with_per_page_100() {
        let page = |current| Pagination {
            total_count: 2,
            page_count: 2,
            current_page: current,
            per_page: 100,
        };
        let api = FakeApi::new()
            .with_page("/api/shifts", json!([{"id": 1}]), page(1))
            .with_page("/api/shifts", json!([{"id": 2}]), page(2));
        let mut list = args(Some(DateArg::Today), None, None);
        list.page.all = true;
        let outcome = run(&ShiftCommand::List(list), &api, Timestamp::UNIX_EPOCH).unwrap();
        assert_eq!(outcome.json_value(), Some(&json!([{"id": 1}, {"id": 2}])));
        assert_eq!(
            api.requests()[1],
            (
                "/api/shifts".to_owned(),
                pairs(&[("date", "today"), ("page", "2"), ("per-page", "100")])
            )
        );
    }
}
