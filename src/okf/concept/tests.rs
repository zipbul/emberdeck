use proptest::prelude::*;

use super::{
    ATTESTED_COMPUTATION, Attester, Computation, Concept, Definition, Executor, Generated,
    Parameter, Source, Status, TrustTier, Verification, Window,
};
use crate::finding::Check;
use crate::okf::{Instant, Link, Timestamp};

fn parse(path: &str, text: &str) -> (Option<Concept>, Vec<super::Problem>) {
    let decoded = super::parse(path, text);
    (decoded.concept, decoded.problems)
}

fn stamp(text: &str) -> Timestamp {
    Timestamp::parse(text).expect("a valid timestamp")
}

fn document(frontmatter: &str, body: &str) -> String {
    format!("---\n{frontmatter}---\n{body}")
}

fn found(text: &str) -> Vec<(usize, Check, String)> {
    parse("a.md", text)
        .1
        .into_iter()
        .map(|problem| (problem.line, problem.check, problem.message))
        .collect()
}

fn lines(text: &str) -> Vec<(usize, Check)> {
    found(text)
        .into_iter()
        .map(|(line, check, _)| (line, check))
        .collect()
}

fn one(text: &str) -> (usize, Check, String) {
    let mut problems = found(text);
    assert_eq!(problems.len(), 1, "{problems:?}");
    problems.remove(0)
}

fn problem(line: usize, check: Check, message: &str) -> (usize, Check, String) {
    (line, check, message.to_owned())
}

fn kept(text: &str) -> (Concept, Vec<String>) {
    let (concept, problems) = parse("a.md", text);
    assert!(
        problems.iter().all(super::Problem::is_strict),
        "{problems:?}"
    );
    (
        concept.expect("a concept"),
        problems
            .into_iter()
            .map(|problem| problem.message)
            .collect(),
    )
}

fn clean(path: &str, text: &str) -> Concept {
    let (concept, problems) = parse(path, text);
    assert_eq!(problems, [], "{text}");
    concept.expect("a concept")
}

fn frontmatter_and_body(text: &str) -> (String, String) {
    let rest = text.strip_prefix("---\n").expect("an opening line");
    let (frontmatter, body) = rest.split_once("\n---\n").expect("a closing line");
    (format!("{frontmatter}\n"), body.to_owned())
}

fn base(path: &str, text: &str, kind: &str) -> Concept {
    let (frontmatter, body) = frontmatter_and_body(text);
    Concept {
        id: path.strip_suffix(".md").expect("a .md path").to_owned(),
        body_line: frontmatter.lines().count().saturating_add(3),
        frontmatter,
        body,
        links: Vec::new(),
        kind: kind.to_owned(),
        title: None,
        description: None,
        resource: None,
        tags: Vec::new(),
        sources: Vec::new(),
        usage_window: None,
        generated: None,
        verified: Vec::new(),
        status: Status::Stable,
        stale_after: None,
        computation: None,
        timestamp: None,
    }
}

fn owned(value: &str) -> String {
    value.to_owned()
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| owned(value)).collect()
}

fn link(line: usize, destination: &str, text: &str, target: Option<&str>) -> Link {
    Link {
        line,
        destination: owned(destination),
        text: owned(text),
        target: target.map(owned),
    }
}

fn source(id: &str, resource: &str, title: &str) -> Source {
    Source {
        id: Some(owned(id)),
        resource: owned(resource),
        title: Some(owned(title)),
        author: None,
        usage_count: None,
        last_modified: None,
        usage_window: None,
    }
}

fn generated(by: &str, at: &str) -> Generated {
    Generated {
        by: owned(by),
        at: Some(stamp(at)),
    }
}

fn verification(by: &str, at: &str) -> Verification {
    Verification {
        by: owned(by),
        at: stamp(at),
    }
}

fn parameter(name: &str, kind: &str) -> Parameter {
    Parameter {
        name: owned(name),
        kind: owned(kind),
        required: true,
    }
}

fn instant(text: &str) -> Instant {
    Instant::parse(text).expect("an instant")
}

const COMPUTATION_HEAD: &str = "type: Attested Computation\nruntime: bigquery\n";

const SPEC_4_3: &str = "---
type: BigQuery Table
title: Customer Orders
description: One row per completed customer order across all channels.
resource: https://console.cloud.google.com/bigquery?p=acme&d=sales&t=orders
tags: [sales, orders, revenue]
generated: { by: reference_agent/gemini-2.5-pro, at: 2026-05-28T14:30:00Z }
---

# Schema

| Column        | Type      | Description                              |
|---------------|-----------|------------------------------------------|
| `order_id`    | STRING    | Globally unique order identifier.        |
| `customer_id` | STRING    | Foreign key into [customers](/tables/customers.md). |
| `total_usd`   | NUMERIC   | Order total in US dollars.               |
| `placed_at`   | TIMESTAMP | When the customer submitted the order.   |

# Joins

Joined with [customers](/tables/customers.md) on `customer_id`.
";

const SPEC_4_4: &str = "---
type: Playbook
title: \"Incident response: data freshness alert\"
description: Steps to triage a freshness alert on the orders pipeline.
tags: [oncall, incident]
generated: { by: human:ahormati, at: 2026-04-12T09:00:00Z }
---

# Trigger

A freshness alert fires when `orders` lags more than 30 minutes behind its
expected SLA. See the [orders table](/tables/orders.md).

# Steps

1. Check the [ingestion job dashboard](https://example.com/dash).
2. ...
";

const SPEC_10_2: &str = "---
type: Attested Computation
title: Revenue for fiscal year
description: Recognized revenue for a fiscal year, per Finance's definition.
status: stable
runtime: bigquery
parameters:
  - { name: year, type: integer, required: true }
executor:
  resource: references/skills/run-on-bq.md
  receipt: [job_id, executed_sql, result]
attester:
  resource: references/attesters/revenue.py
generated: { by: reference_agent/gemini-2.5-pro, at: 2026-06-20T22:53:05Z }
verified: { by: human:ahormati, at: 2026-06-25T09:00:00Z }
stale_after: 2026-09-23T00:00:00Z
sources:
  - id: rev-policy
    resource: https://wiki.acme/finance/revenue-recognition
    title: Revenue recognition policy
---

# Computation

    SELECT SUM(amount) AS revenue
    FROM finance.recognized_revenue
    WHERE fiscal_year = @year

The computation binds only the declared `parameters`, per the recognition
policy.[^rev-policy]

[^rev-policy]: Revenue recognition policy
";

const APPENDIX_V01: &str = "---
type: Metric
title: Income statement (fiscal year)
description: Headline income-statement figures for a fiscal year.
tags: [finance, income-statement]
timestamp: '2026-05-28T22:53:05+00:00'
---

# Definition
The income statement reports revenue and gross profit for a fiscal year.

# Revenue
Recognized revenue sums `amount` over rows booked to the fiscal year:

    SELECT SUM(amount) AS revenue
    FROM finance.recognized_revenue
    WHERE fiscal_year = <year>

# Gross profit
Gross profit by segment, per the cost-allocation standard:

    SELECT gross_profit FROM fct_income_statement
    WHERE fiscal_year = <year> AND segment = <segment>

# Citations
- https://wiki.acme/finance/fpa-handbook
- https://wiki.acme/finance/revenue-recognition
- https://wiki.acme/finance/cost-allocation
";

const APPENDIX_INCOME_STATEMENT: &str = "---
type: Metric
title: Income statement (fiscal year)
description: Headline income-statement figures for a fiscal year.
tags: [finance, income-statement]
status: stable
generated: { by: reference_agent/gemini-2.5-pro, at: 2026-06-20T22:53:05Z }
verified: { by: human:ahormati, at: 2026-06-25T09:00:00Z }
stale_after: 2026-12-31T00:00:00Z
sources:
  - id: fpa-handbook
    resource: https://wiki.acme/finance/fpa-handbook
    title: FP&A reporting handbook
---

# Definition
The income statement reports [revenue](../computations/revenue.md) and
[gross profit](../computations/profit.md) for a fiscal year, per the FP&A
reporting handbook.[^fpa-handbook] Each figure is produced by a sanctioned,
attestable computation; this concept only narrates them.

[^fpa-handbook]: FP&A reporting handbook
";

const APPENDIX_REVENUE: &str = "---
type: Attested Computation
title: Revenue for fiscal year
description: Recognized revenue for a fiscal year, per Finance's definition.
tags: [finance, revenue]
status: stable
runtime: bigquery
parameters:
  - { name: year, type: integer, required: true }
executor:
  resource: references/skills/run-on-bq.md
  receipt: [job_id, executed_sql, result]
attester:
  resource: references/attesters/sql-equality.py
generated: { by: reference_agent/gemini-2.5-pro, at: 2026-06-28T14:00:00Z }
verified: { by: human:ahormati, at: 2026-06-25T09:00:00Z }
stale_after: 2026-12-31T00:00:00Z
sources:
  - id: rev-policy
    resource: https://wiki.acme/finance/revenue-recognition
    title: Revenue recognition policy
    author: team:finance-fpa
    last_modified: 2026-04-02T00:00:00Z
  - id: exec-rev-dash
    resource: dashboards/exec-revenue
    title: Executive revenue dashboard
    author: team:finance-fpa
    usage_count: 5000
    last_modified: 2026-06-18T00:00:00Z
usage_window: { from: 2026-06-01T00:00:00Z, to: 2026-06-30T00:00:00Z }
---

# Computation

    SELECT SUM(amount) AS revenue
    FROM finance.recognized_revenue
    WHERE fiscal_year = @year

Recognized revenue per the recognition policy,[^rev-policy] corroborated by
the executive revenue dashboard.[^exec-rev-dash]

[^rev-policy]: Revenue recognition policy
[^exec-rev-dash]: Executive revenue dashboard
";

const APPENDIX_PROFIT: &str = "---
type: Attested Computation
title: Gross profit for fiscal year
description: Gross profit by segment for a fiscal year, per the cost-allocation standard.
tags: [finance, profit]
status: stable
runtime: dbt
parameters:
  - { name: year, type: integer, required: true }
  - { name: segment, type: string, required: true }
executor:
  resource: references/skills/run-dbt.md
  receipt: [run_id, compiled_sql, result]
attester:
  resource: references/attesters/dbt-binding.py
generated: { by: reference_agent/gemini-2.5-pro, at: 2026-06-14T14:00:00Z }
verified: { by: process:finance-nightly, at: 2026-06-12T08:00:00Z }
stale_after: 2026-06-15T00:00:00Z
sources:
  - id: cost-alloc
    resource: https://wiki.acme/finance/cost-allocation
    title: Cost allocation standard
---

# Computation

    SELECT gross_profit
    FROM {{ ref('fct_income_statement') }}
    WHERE fiscal_year = {{ var('year') }}
      AND segment = {{ var('segment') }}

Gross profit by segment per the cost-allocation standard.[^cost-alloc]

[^cost-alloc]: Cost allocation standard
";

#[test]
fn spec_4_3_a_concept_bound_to_a_resource() {
    let path = "tables/orders.md";
    assert_eq!(
        clean(path, SPEC_4_3),
        Concept {
            links: vec![
                link(
                    15,
                    "/tables/customers.md",
                    "customers",
                    Some("tables/customers.md")
                ),
                link(
                    21,
                    "/tables/customers.md",
                    "customers",
                    Some("tables/customers.md")
                ),
            ],
            title: Some(owned("Customer Orders")),
            description: Some(owned(
                "One row per completed customer order across all channels."
            )),
            resource: Some(owned(
                "https://console.cloud.google.com/bigquery?p=acme&d=sales&t=orders"
            )),
            tags: strings(&["sales", "orders", "revenue"]),
            generated: Some(generated(
                "reference_agent/gemini-2.5-pro",
                "2026-05-28T14:30:00Z"
            )),
            ..base(path, SPEC_4_3, "BigQuery Table")
        }
    );
}

#[test]
fn spec_4_4_a_concept_not_bound_to_a_resource() {
    let path = "playbooks/freshness.md";
    assert_eq!(
        clean(path, SPEC_4_4),
        Concept {
            links: vec![
                link(
                    12,
                    "/tables/orders.md",
                    "orders table",
                    Some("tables/orders.md")
                ),
                link(
                    16,
                    "https://example.com/dash",
                    "ingestion job dashboard",
                    None
                ),
            ],
            title: Some(owned("Incident response: data freshness alert")),
            description: Some(owned(
                "Steps to triage a freshness alert on the orders pipeline."
            )),
            tags: strings(&["oncall", "incident"]),
            generated: Some(generated("human:ahormati", "2026-04-12T09:00:00Z")),
            ..base(path, SPEC_4_4, "Playbook")
        }
    );
}

#[test]
fn spec_10_2_an_attested_computation() {
    let path = "computations/revenue.md";
    assert_eq!(
        clean(path, SPEC_10_2),
        Concept {
            title: Some(owned("Revenue for fiscal year")),
            description: Some(owned(
                "Recognized revenue for a fiscal year, per Finance's definition."
            )),
            sources: vec![source(
                "rev-policy",
                "https://wiki.acme/finance/revenue-recognition",
                "Revenue recognition policy"
            )],
            generated: Some(generated(
                "reference_agent/gemini-2.5-pro",
                "2026-06-20T22:53:05Z"
            )),
            verified: vec![verification("human:ahormati", "2026-06-25T09:00:00Z")],
            stale_after: Some(stamp("2026-09-23T00:00:00Z")),
            computation: Some(Computation {
                runtime: owned("bigquery"),
                parameters: vec![parameter("year", "integer")],
                definition: Definition::Inline(owned(
                    "SELECT SUM(amount) AS revenue\nFROM finance.recognized_revenue\nWHERE fiscal_year = @year\n"
                )),
                executor: Some(Executor {
                    resource: Some(owned("references/skills/run-on-bq.md")),
                    receipt: strings(&["job_id", "executed_sql", "result"]),
                }),
                attester: Some(Attester {
                    resource: Some(owned("references/attesters/revenue.py")),
                }),
            }),
            ..base(path, SPEC_10_2, ATTESTED_COMPUTATION)
        }
    );
}

#[test]
fn appendix_a_income_statement() {
    let path = "metrics/income-statement.md";
    assert_eq!(
        clean(path, APPENDIX_INCOME_STATEMENT),
        Concept {
            links: vec![
                link(
                    17,
                    "../computations/revenue.md",
                    "revenue",
                    Some("computations/revenue.md")
                ),
                link(
                    18,
                    "../computations/profit.md",
                    "gross profit",
                    Some("computations/profit.md")
                ),
            ],
            title: Some(owned("Income statement (fiscal year)")),
            description: Some(owned(
                "Headline income-statement figures for a fiscal year."
            )),
            tags: strings(&["finance", "income-statement"]),
            sources: vec![source(
                "fpa-handbook",
                "https://wiki.acme/finance/fpa-handbook",
                "FP&A reporting handbook"
            )],
            generated: Some(generated(
                "reference_agent/gemini-2.5-pro",
                "2026-06-20T22:53:05Z"
            )),
            verified: vec![verification("human:ahormati", "2026-06-25T09:00:00Z")],
            stale_after: Some(stamp("2026-12-31T00:00:00Z")),
            ..base(path, APPENDIX_INCOME_STATEMENT, "Metric")
        }
    );
}

#[test]
fn appendix_a_revenue_computation() {
    let path = "computations/revenue.md";
    assert_eq!(
        clean(path, APPENDIX_REVENUE),
        Concept {
            title: Some(owned("Revenue for fiscal year")),
            description: Some(owned(
                "Recognized revenue for a fiscal year, per Finance's definition."
            )),
            tags: strings(&["finance", "revenue"]),
            sources: vec![
                Source {
                    author: Some(owned("team:finance-fpa")),
                    last_modified: Some(stamp("2026-04-02T00:00:00Z")),
                    ..source(
                        "rev-policy",
                        "https://wiki.acme/finance/revenue-recognition",
                        "Revenue recognition policy"
                    )
                },
                Source {
                    author: Some(owned("team:finance-fpa")),
                    usage_count: Some(5000),
                    last_modified: Some(stamp("2026-06-18T00:00:00Z")),
                    ..source(
                        "exec-rev-dash",
                        "dashboards/exec-revenue",
                        "Executive revenue dashboard"
                    )
                },
            ],
            usage_window: Some(Window {
                from: stamp("2026-06-01T00:00:00Z"),
                to: stamp("2026-06-30T00:00:00Z"),
            }),
            generated: Some(generated(
                "reference_agent/gemini-2.5-pro",
                "2026-06-28T14:00:00Z"
            )),
            verified: vec![verification("human:ahormati", "2026-06-25T09:00:00Z")],
            stale_after: Some(stamp("2026-12-31T00:00:00Z")),
            computation: Some(Computation {
                runtime: owned("bigquery"),
                parameters: vec![parameter("year", "integer")],
                definition: Definition::Inline(owned(
                    "SELECT SUM(amount) AS revenue\nFROM finance.recognized_revenue\nWHERE fiscal_year = @year\n"
                )),
                executor: Some(Executor {
                    resource: Some(owned("references/skills/run-on-bq.md")),
                    receipt: strings(&["job_id", "executed_sql", "result"]),
                }),
                attester: Some(Attester {
                    resource: Some(owned("references/attesters/sql-equality.py")),
                }),
            }),
            ..base(path, APPENDIX_REVENUE, ATTESTED_COMPUTATION)
        }
    );
}

#[test]
fn appendix_a_profit_computation() {
    let path = "computations/profit.md";
    assert_eq!(
        clean(path, APPENDIX_PROFIT),
        Concept {
            title: Some(owned("Gross profit for fiscal year")),
            description: Some(owned(
                "Gross profit by segment for a fiscal year, per the cost-allocation standard."
            )),
            tags: strings(&["finance", "profit"]),
            sources: vec![source(
                "cost-alloc",
                "https://wiki.acme/finance/cost-allocation",
                "Cost allocation standard"
            )],
            generated: Some(generated(
                "reference_agent/gemini-2.5-pro",
                "2026-06-14T14:00:00Z"
            )),
            verified: vec![verification(
                "process:finance-nightly",
                "2026-06-12T08:00:00Z"
            )],
            stale_after: Some(stamp("2026-06-15T00:00:00Z")),
            computation: Some(Computation {
                runtime: owned("dbt"),
                parameters: vec![parameter("year", "integer"), parameter("segment", "string")],
                definition: Definition::Inline(owned(
                    "SELECT gross_profit\nFROM {{ ref('fct_income_statement') }}\nWHERE fiscal_year = {{ var('year') }}\n  AND segment = {{ var('segment') }}\n"
                )),
                executor: Some(Executor {
                    resource: Some(owned("references/skills/run-dbt.md")),
                    receipt: strings(&["run_id", "compiled_sql", "result"]),
                }),
                attester: Some(Attester {
                    resource: Some(owned("references/attesters/dbt-binding.py")),
                }),
            }),
            ..base(path, APPENDIX_PROFIT, ATTESTED_COMPUTATION)
        }
    );
}

#[test]
fn appendix_a_v0_1_form_gives_the_two_strict_legacy_findings_and_keeps_its_timestamp() {
    let (concept, problems) = parse("metrics/income-statement.md", APPENDIX_V01);
    assert_eq!(
        concept.as_ref().and_then(Concept::last_changed),
        Some("2026-05-28T22:53:05+00:00")
    );
    assert_eq!(
        problems
            .into_iter()
            .map(|problem| (problem.line, problem.check, problem.message))
            .collect::<Vec<_>>(),
        [
            problem(
                6,
                Check::OkfLegacy,
                "`timestamp` is the OKF v0.1 field that `generated.at` supersedes (emberdeck reads OKF §13.1 strictly)"
            ),
            problem(
                25,
                Check::OkfLegacy,
                "the `# Citations` list is the OKF v0.1 form that `sources` supersedes (emberdeck reads OKF §13.1 strictly)"
            ),
        ]
    );
}

#[test]
fn the_id_is_the_path_without_md() {
    assert_eq!(clean("a/b/c.md", &document("type: A\n", "")).id, "a/b/c");
}

#[test]
fn a_type_alone_is_a_conformant_concept() {
    let text = document("type: Anything New\n", "\nBody.\n");
    assert_eq!(clean("x.md", &text), base("x.md", &text, "Anything New"));
}

#[test]
fn unknown_keys_are_accepted_and_kept_in_the_frontmatter_text() {
    let concept = clean("a.md", &document("type: A\nowner: team\nscore: 3\n", ""));
    assert_eq!(concept.frontmatter, "type: A\nowner: team\nscore: 3\n");
}
#[test]
fn an_okf_problem_means_no_concept() {
    let (concept, problems) = parse("a.md", &document("type: A\nstatus: bogus\n", ""));
    assert_eq!(concept, None);
    assert_eq!(problems.len(), 1);
}

#[test]
fn a_strict_problem_keeps_the_concept_and_the_value_as_authored() {
    for (value, title) in [
        ("5", "5"),
        ("0.20", "0.20"),
        ("2026", "2026"),
        ("true", "true"),
    ] {
        let (concept, problems) = kept(&document(&format!("type: A\ntitle: {value}\n"), ""));
        assert_eq!(concept.title.as_deref(), Some(title), "{value}");
        assert_eq!(
            problems,
            ["`title` is not a string (emberdeck reads OKF §4.1 strictly)"]
        );
    }
}

#[test]
fn an_anchored_or_tagged_scalar_is_strict_and_kept_as_written() {
    for value in ["&a 9", "!!int 9"] {
        let (concept, problems) = kept(&document(
            &format!("type: A\nresource: {value}\nsources:\n  - resource: {value}\n"),
            "",
        ));
        assert_eq!(concept.resource.as_deref(), Some("9"), "{value}");
        assert_eq!(
            concept
                .sources
                .iter()
                .map(|source| source.resource.as_str())
                .collect::<Vec<_>>(),
            ["9"],
            "{value}"
        );
        assert_eq!(
            problems,
            [
                "`resource` is not a string (emberdeck reads OKF §4.1 strictly)",
                "`sources[0].resource` is not a string (emberdeck reads OKF §5.1 strictly)"
            ],
            "{value}"
        );
    }
}

#[test]
fn a_quoted_scalar_under_a_tag_is_the_string_the_loader_reads() {
    let concept = clean("a.md", &document("type: A\nresource: !!int \"7\"\n", ""));
    assert_eq!(concept.resource.as_deref(), Some("7"));
}

#[test]
fn a_collection_where_a_name_belongs_is_left_out() {
    let (concept, problems) = kept(&document("type: A\ntitle: [a, b]\n", ""));
    assert_eq!(concept.title, None);
    assert_eq!(
        problems,
        ["`title` is not a string (emberdeck reads OKF §4.1 strictly)"]
    );
}

#[test]
fn a_file_without_frontmatter() {
    assert_eq!(
        one("# Purpose\n"),
        problem(
            1,
            Check::OkfFrontmatter,
            "the file does not start with a YAML frontmatter block: a `---` line, the YAML, a closing `---` line (OKF §4)"
        )
    );
}

#[test]
fn a_byte_order_mark_before_the_frontmatter() {
    assert_eq!(
        one("\u{feff}---\ntype: A\n---\n"),
        problem(
            1,
            Check::OkfFrontmatter,
            "a byte order mark comes before the opening `---` line, so the file does not start with it (OKF §4)"
        )
    );
}

#[test]
fn unclosed_frontmatter() {
    assert_eq!(
        one("---\ntype: A\n"),
        problem(
            1,
            Check::OkfFrontmatter,
            "the frontmatter has no closing `---` line (OKF §4)"
        )
    );
}

#[test]
fn invalid_yaml_is_reported_on_its_line() {
    assert_eq!(
        one(&document("type: A\ntitle: [x\n", "")),
        problem(
            4,
            Check::OkfFrontmatter,
            "the frontmatter is not valid YAML: while parsing a flow sequence, expected ',' or ']' (OKF §4, §11)"
        )
    );
}

#[test]
fn a_frontmatter_that_is_not_a_mapping() {
    for yaml in ["- type\n", "just text\n"] {
        assert_eq!(
            one(&document(yaml, "")),
            problem(
                2,
                Check::OkfFrontmatter,
                "the frontmatter is not a YAML mapping (OKF §4.1)"
            ),
            "{yaml}"
        );
    }
}

#[test]
fn an_empty_frontmatter_has_no_type() {
    assert_eq!(
        one(&document("", "")),
        problem(
            1,
            Check::OkfType,
            "the frontmatter has no `type` field (OKF §4.1, §11)"
        )
    );
}

#[test]
fn a_missing_type() {
    assert_eq!(
        one(&document("title: A\n", "")),
        problem(
            1,
            Check::OkfType,
            "the frontmatter has no `type` field (OKF §4.1, §11)"
        )
    );
}

#[test]
fn an_empty_type() {
    for yaml in ["type:\n", "type: ''\n", "type: '  '\n"] {
        assert_eq!(
            one(&document(yaml, "")),
            problem(2, Check::OkfType, "`type` is empty (OKF §11)"),
            "{yaml}"
        );
    }
}

#[test]
fn a_type_that_is_not_a_string() {
    for yaml in ["type: 3\n", "type: [a]\n", "type: true\n"] {
        assert_eq!(
            one(&document(yaml, "")),
            problem(2, Check::OkfType, "`type` is not a string (OKF §4.1)"),
            "{yaml}"
        );
    }
}

#[test]
fn fields_are_still_checked_without_a_type() {
    assert_eq!(
        lines(&document(
            "title: 5\nstatus: bogus\nstale_after: tomorrow\ntimestamp: x\nsources:\n  - id: a\n    resource: r\n",
            "\nClaim.[^b]\n\n[^b]: B\n\n# Citations\n\n- x\n"
        )),
        [
            (1, Check::OkfType),
            (5, Check::OkfLegacy),
            (2, Check::OkfField),
            (3, Check::OkfLifecycle),
            (4, Check::OkfLifecycle),
            (11, Check::OkfSources),
            (15, Check::OkfLegacy),
        ]
    );
}

#[test]
fn title_description_and_resource_are_strings_by_a_strict_reading() {
    for key in ["title", "description", "resource"] {
        assert_eq!(
            one(&document(&format!("type: A\n{key}: 2024\n"), "")),
            problem(
                3,
                Check::OkfField,
                &format!("`{key}` is not a string (emberdeck reads OKF §4.1 strictly)")
            ),
            "{key}"
        );
    }
}

#[test]
fn tags_are_a_list_of_strings() {
    assert_eq!(
        one(&document("type: A\ntags: x\n", "")),
        problem(3, Check::OkfField, "`tags` is not a list (OKF §4.1)")
    );
    assert_eq!(
        one(&document("type: A\ntags: [a, [b]]\n", "")),
        problem(3, Check::OkfField, "`tags[1]` is not a string (OKF §4.1)")
    );
}

#[test]
fn sources_is_a_list_of_mappings() {
    assert_eq!(
        one(&document("type: A\nsources: x\n", "")),
        problem(3, Check::OkfSources, "`sources` is not a list (OKF §5.1)")
    );
    assert_eq!(
        one(&document("type: A\nsources:\n  - x\n", "")),
        problem(
            4,
            Check::OkfSources,
            "`sources[0]` is not a mapping (OKF §5.1)"
        )
    );
}

#[test]
fn a_source_needs_a_resource() {
    assert_eq!(
        one(&document("type: A\nsources:\n  - id: a\n", "")),
        problem(
            4,
            Check::OkfSources,
            "`sources[0].resource` is missing; it is required (OKF §5.1)"
        )
    );
    assert_eq!(
        one(&document("type: A\nsources:\n  - resource: ''\n", "")),
        problem(
            4,
            Check::OkfSources,
            "`sources[0].resource` is empty (OKF §5.1)"
        )
    );
}

#[test]
fn source_names_are_strings_by_a_strict_reading() {
    let (concept, problems) = kept(&document(
        "type: A\nsources:\n  - resource: 7\n    id: 1\n    title: 2.50\n    author: 3\n",
        "",
    ));
    let source = concept.sources.first().expect("a source");
    assert_eq!(
        (
            source.resource.as_str(),
            source.id.as_deref(),
            source.title.as_deref(),
            source.author.as_deref()
        ),
        ("7", Some("1"), Some("2.50"), Some("3"))
    );
    assert_eq!(
        problems,
        [
            "`sources[0].id` is not a string (emberdeck reads OKF §5.1 strictly)",
            "`sources[0].resource` is not a string (emberdeck reads OKF §5.1 strictly)",
            "`sources[0].title` is not a string (emberdeck reads OKF §5.1 strictly)",
            "`sources[0].author` is not a string (emberdeck reads OKF §5.1, §7 strictly)",
        ]
    );
    assert_eq!(
        one(&document("type: A\nsources:\n  - resource: [r]\n", "")),
        problem(
            4,
            Check::OkfSources,
            "`sources[0].resource` is not a string (OKF §5.1)"
        )
    );
}

#[test]
fn source_ids_are_unique_by_a_strict_reading() {
    assert_eq!(
        one(&document(
            "type: A\nsources:\n  - id: a\n    resource: r\n  - id: a\n    resource: s\n",
            ""
        )),
        problem(
            6,
            Check::OkfSources,
            "`sources[1].id` repeats `a`; footnotes join on it (emberdeck reads OKF §5.1 strictly)"
        )
    );
}

#[test]
fn a_source_author_is_an_actor_or_a_team() {
    for author in ["human:a", "process:b", "agent/1.0", "team:finance-fpa"] {
        let concept = clean(
            "a.md",
            &document(
                &format!("type: A\nsources:\n  - resource: r\n    author: {author}\n"),
                "",
            ),
        );
        assert_eq!(
            concept
                .sources
                .first()
                .and_then(|source| source.author.as_deref()),
            Some(author)
        );
    }
    for author in ["nonsense", "team:", "human:", "/x", "x/"] {
        assert_eq!(
            one(&document(
                &format!("type: A\nsources:\n  - resource: r\n    author: \"{author}\"\n"),
                ""
            )),
            problem(
                5,
                Check::OkfSources,
                "`sources[0].author` is not an actor (`<producer>/<version>`, `human:<id>`, `process:<id>`) or `team:<id>`, the form of the specification's examples (emberdeck reads OKF §5.1, §7 strictly)"
            ),
            "{author}"
        );
    }
}

fn count(value: &str) -> String {
    document(
        &format!("type: A\nsources:\n  - resource: r\n    usage_count: {value}\n"),
        "",
    )
}

#[test]
fn usage_count_is_a_non_negative_integer_in_any_yaml_spelling() {
    for (value, expected) in [
        ("0", 0),
        ("+5", 5),
        ("0o17", 15),
        ("0xff", 255),
        ("9223372036854775807", 9_223_372_036_854_775_807),
        ("9223372036854775808", 9_223_372_036_854_775_808),
        ("0x8000000000000000", 9_223_372_036_854_775_808),
        ("18446744073709551615", u64::MAX),
        ("&a 9223372036854775808", 9_223_372_036_854_775_808),
        ("!!int 9223372036854775808", 9_223_372_036_854_775_808),
        ("&a !!int # c\n      18446744073709551615", u64::MAX),
        ("&a 5", 5),
    ] {
        let concept = clean("a.md", &count(value));
        assert_eq!(
            concept
                .sources
                .first()
                .and_then(|source| source.usage_count),
            Some(expected),
            "{value}"
        );
    }
    for value in [
        "-1",
        "1.5",
        "1e19",
        ".inf",
        "many",
        "'5'",
        "0x",
        "0o8",
        "!!int many",
        "!!int '9223372036854775808'",
        "!!str 7",
        "!!str 9223372036854775808",
        "!!float 7",
        "! 7",
        "!local 7",
    ] {
        assert_eq!(
            one(&count(value)),
            problem(
                5,
                Check::OkfSources,
                "`sources[0].usage_count` is not a non-negative integer (OKF §5.1)"
            ),
            "{value}"
        );
    }
    for value in [
        "18446744073709551616",
        "0x10000000000000000",
        "0o2000000000000000000000",
    ] {
        assert_eq!(
            one(&count(value)),
            problem(
                5,
                Check::OkfSources,
                "`sources[0].usage_count` is above 18446744073709551615, emberdeck's limit (emberdeck reads OKF §5.1 strictly)"
            ),
            "{value}"
        );
    }
}

#[test]
fn usage_count_through_an_alias_is_read_up_to_i64() {
    let aliased = |value: &str| {
        document(
            &format!(
                "type: A\nextra: &n {value}\nsources:\n  - resource: r\n    usage_count: *n\n"
            ),
            "",
        )
    };
    let (concept, problems) = parse("a.md", &aliased("7"));
    assert_eq!(
        concept.and_then(|concept| concept
            .sources
            .first()
            .and_then(|source| source.usage_count)),
        Some(7)
    );
    assert_eq!(problems, []);
    let (concept, problems) = parse("a.md", &aliased("9223372036854775808"));
    assert_eq!(concept.map(|concept| concept.sources.len()), Some(1));
    assert_eq!(
        problems
            .iter()
            .map(|problem| problem.message.as_str())
            .collect::<Vec<_>>(),
        [
            "`sources[0].usage_count` is an alias; emberdeck reads a number above 9223372036854775807 only where it is written (emberdeck reads OKF §5.1 strictly)"
        ]
    );
}

#[test]
fn last_modified_is_a_datetime() {
    assert_eq!(
        one(&document(
            "type: A\nsources:\n  - resource: r\n    last_modified: 2026-04-02\n",
            ""
        )),
        problem(
            5,
            Check::OkfSources,
            "`sources[0].last_modified` is not an ISO 8601 datetime with a UTC offset, such as 2026-06-30T14:00:00Z (OKF §5)"
        )
    );
}

#[test]
fn a_source_keeps_its_own_usage_window() {
    let concept = clean(
        "a.md",
        &document(
            "type: A\nsources:\n  - resource: r\n    usage_window: { from: 2026-06-01T00:00:00Z, to: 2026-06-02T00:00:00Z }\n",
            "",
        ),
    );
    assert_eq!(
        concept
            .sources
            .first()
            .and_then(|source| source.usage_window.clone()),
        Some(Window {
            from: stamp("2026-06-01T00:00:00Z"),
            to: stamp("2026-06-02T00:00:00Z"),
        })
    );
}

#[test]
fn a_usage_window_is_a_mapping_with_from_and_to() {
    assert_eq!(
        one(&document("type: A\nusage_window: x\n", "")),
        problem(
            3,
            Check::OkfSources,
            "`usage_window` is not a mapping (OKF §5.1)"
        )
    );
    assert_eq!(
        one(&document(
            "type: A\nusage_window: { to: 2026-06-02T00:00:00Z }\n",
            ""
        )),
        problem(
            3,
            Check::OkfSources,
            "`usage_window.from` is missing; it is required (OKF §5.1)"
        )
    );
    assert_eq!(
        one(&document(
            "type: A\nusage_window: { from: 2026-06-02T00:00:00Z }\n",
            ""
        )),
        problem(
            3,
            Check::OkfSources,
            "`usage_window.to` is missing; it is required (OKF §5.1)"
        )
    );
    assert_eq!(
        one(&document(
            "type: A\nusage_window: { from: x, to: 2026-06-02T00:00:00Z }\n",
            ""
        )),
        problem(
            3,
            Check::OkfSources,
            "`usage_window.from` is not an ISO 8601 datetime with a UTC offset, such as 2026-06-30T14:00:00Z (OKF §5)"
        )
    );
}

#[test]
fn a_backwards_usage_window_is_rejected_by_a_strict_reading() {
    assert_eq!(
        one(&document(
            "type: A\nusage_window: { from: 2026-06-02T00:00:00Z, to: 2026-06-02T01:00:00+02:00 }\n",
            ""
        )),
        problem(
            3,
            Check::OkfSources,
            "`usage_window` ends before it starts: `from` is later than `to` (emberdeck reads OKF §5.1 strictly)"
        )
    );
    assert!(
        parse(
            "a.md",
            &document(
                "type: A\nusage_window: { from: 2026-06-02T00:00:00Z, to: 2026-06-02T00:00:00Z }\n",
                ""
            )
        )
        .0
        .is_some()
    );
}

#[test]
fn generated_needs_an_actor() {
    assert_eq!(
        one(&document("type: A\ngenerated: x\n", "")),
        problem(
            3,
            Check::OkfTrust,
            "`generated` is not a mapping (OKF §5.2)"
        )
    );
    assert_eq!(
        one(&document(
            "type: A\ngenerated: { at: 2026-01-01T00:00:00Z }\n",
            ""
        )),
        problem(
            3,
            Check::OkfTrust,
            "`generated.by` is missing; it is required (OKF §5.2)"
        )
    );
    assert_eq!(
        clean(
            "a.md",
            &document("type: A\ngenerated: { by: human:a }\n", "")
        )
        .generated,
        Some(Generated {
            by: owned("human:a"),
            at: None,
        })
    );
    assert_eq!(
        one(&document(
            "type: A\ngenerated: { by: human:a, at: later }\n",
            ""
        )),
        problem(
            3,
            Check::OkfTrust,
            "`generated.at` is not an ISO 8601 datetime with a UTC offset, such as 2026-06-30T14:00:00Z (OKF §5)"
        )
    );
}

#[test]
fn actors_take_three_forms() {
    for actor in ["human:a", "process:b", "tool/1.0"] {
        assert!(
            parse(
                "a.md",
                &document(&format!("type: A\ngenerated: {{ by: \"{actor}\" }}\n"), "")
            )
            .0
            .is_some(),
            "{actor}"
        );
    }
    for actor in ["human:", "process:", "/x", "x/", "team", "team:finance"] {
        assert_eq!(
            one(&document(
                &format!("type: A\ngenerated: {{ by: \"{actor}\" }}\n"),
                ""
            )),
            problem(
                3,
                Check::OkfTrust,
                "`generated.by` is not an actor: `<producer>/<version>`, `human:<id>` or `process:<id>` (OKF §7)"
            ),
            "{actor}"
        );
    }
}

#[test]
fn verified_is_a_bare_mapping_or_a_list() {
    assert_eq!(
        clean(
            "a.md",
            &document(
                "type: A\nverified: { by: human:a, at: 2026-01-01T00:00:00Z }\n",
                ""
            )
        )
        .verified,
        vec![verification("human:a", "2026-01-01T00:00:00Z")]
    );
    assert_eq!(
        clean(
            "a.md",
            &document(
                "type: A\nverified:\n  - { by: human:a, at: 2026-01-01T00:00:00Z }\n  - { by: process:b, at: 2026-01-02T00:00:00Z }\n",
                ""
            )
        )
        .verified,
        vec![
            verification("human:a", "2026-01-01T00:00:00Z"),
            verification("process:b", "2026-01-02T00:00:00Z"),
        ]
    );
}

#[test]
fn verification_events_need_by_and_at() {
    assert_eq!(
        found(&document("type: A\nverified:\n  - { x: 1 }\n  - y\n", "")),
        [
            problem(
                4,
                Check::OkfTrust,
                "`verified[0].by` is missing; it is required (OKF §5.2)"
            ),
            problem(
                4,
                Check::OkfTrust,
                "`verified[0].at` is missing; it is required (OKF §5.2)"
            ),
            problem(
                5,
                Check::OkfTrust,
                "`verified[1]` is not a mapping (OKF §5.2)"
            ),
        ]
    );
    assert_eq!(
        one(&document("type: A\nverified: x\n", "")),
        problem(3, Check::OkfTrust, "`verified` is not a list (OKF §5.2)")
    );
}

#[test]
fn status_values() {
    let (concept, problems) = parse("a.md", &document("type: A\nstatus: deprecated\n", ""));
    assert_eq!(
        concept.map(|concept| concept.status),
        Some(Status::Deprecated)
    );
    assert_eq!(
        problems
            .into_iter()
            .map(|found| (found.line, found.check, found.message))
            .collect::<Vec<_>>(),
        [problem(
            3,
            Check::OkfLifecycle,
            "`status` is `deprecated`; emberdeck keeps no withdrawn document: delete it and record the removal in log.md (emberdeck reads OKF §5.4 strictly)"
        )]
    );
    for (value, status) in [("draft", Status::Draft), ("stable", Status::Stable)] {
        assert_eq!(
            clean(
                "a.md",
                &document(&format!("type: A\nstatus: {value}\n"), "")
            )
            .status,
            status
        );
    }
    assert_eq!(
        clean("a.md", &document("type: A\n", "")).status,
        Status::Stable
    );
    assert_eq!(
        one(&document("type: A\nstatus: retired\n", "")),
        problem(
            3,
            Check::OkfLifecycle,
            "`status` is not `draft`, `stable` or `deprecated` (OKF §5.4)"
        )
    );
    assert_eq!(
        one(&document("type: A\nstatus: 1\n", "")),
        problem(
            3,
            Check::OkfLifecycle,
            "`status` is not a string (OKF §5.4)"
        )
    );
}

#[test]
fn stale_after_is_a_datetime() {
    assert_eq!(
        clean(
            "a.md",
            &document("type: A\nstale_after: 2026-09-23T00:00:00+02:00\n", "")
        )
        .stale_after,
        Some(stamp("2026-09-23T00:00:00+02:00"))
    );
    assert_eq!(
        one(&document("type: A\nstale_after: 2026-12-31\n", "")),
        problem(
            3,
            Check::OkfLifecycle,
            "`stale_after` is not an ISO 8601 datetime with a UTC offset, such as 2026-06-30T14:00:00Z (OKF §5)"
        )
    );
}

#[test]
fn timestamp_is_reported_even_when_generated_is_present() {
    assert_eq!(
        lines(&document(
            "type: A\ngenerated: { by: human:a }\ntimestamp: '2026-01-01T00:00:00Z'\n",
            ""
        )),
        [(4, Check::OkfLegacy)]
    );
}
fn computation(frontmatter: &str, body: &str) -> String {
    document(&format!("{COMPUTATION_HEAD}{frontmatter}"), body)
}

fn definition(text: &str) -> Option<Definition> {
    clean("c.md", text)
        .computation
        .map(|computation| computation.definition)
}

#[test]
fn an_inline_fenced_block_is_the_definition() {
    assert_eq!(
        definition(&computation(
            "",
            "\n# Computation\n\n```sql\nSELECT 1\n```\n"
        )),
        Some(Definition::Inline(owned("SELECT 1\n")))
    );
}

#[test]
fn an_inline_indented_block_is_the_definition() {
    assert_eq!(
        definition(&computation("", "\n# Computation\n\n    SELECT 2\n")),
        Some(Definition::Inline(owned("SELECT 2\n")))
    );
}

#[test]
fn distinct_inline_programs_give_distinct_concepts() {
    assert_ne!(
        clean(
            "c.md",
            &computation("", "\n# Computation\n\n    SELECT 1\n")
        ),
        clean(
            "c.md",
            &computation("", "\n# Computation\n\n    DROP TABLE t\n")
        )
    );
}

#[test]
fn a_file_with_no_block_is_the_definition() {
    assert_eq!(
        definition(&computation(
            "computation: lib/revenue.sql\n",
            "\n# Computation\n\nSee the file.\n"
        )),
        Some(Definition::File(owned("lib/revenue.sql")))
    );
    assert_eq!(
        definition(&computation("computation: lib/revenue.sql\n", "")),
        Some(Definition::File(owned("lib/revenue.sql")))
    );
}

#[test]
fn a_block_nested_under_the_heading_counts() {
    let quoted = "\n# Computation\n\n> ```sql\n> SELECT 1\n> ```\n";
    assert_eq!(
        definition(&computation("", quoted)),
        Some(Definition::Inline(owned("SELECT 1\n")))
    );
    assert_eq!(
        one(&computation("computation: x.sql\n", quoted)),
        problem(
            9,
            Check::OkfComputation,
            "`computation` names the file, so the body holds no code block under `# Computation` (OKF §10.3)"
        )
    );
}

#[test]
fn a_nested_block_under_another_heading_does_not_count() {
    assert_eq!(
        definition(&computation(
            "computation: x.sql\n",
            "\n# Computation\n\nSee the file.\n\n# Examples\n\n> ```sql\n> SELECT 1\n> ```\n"
        )),
        Some(Definition::File(owned("x.sql")))
    );
}

#[test]
fn without_a_file_the_body_needs_exactly_one_block() {
    let message = "without `computation`, the body holds the computation as exactly one code block under `# Computation` (OKF §10.3)";
    assert_eq!(
        one(&computation("", "\n# Computation\n\nProse only.\n")),
        problem(6, Check::OkfComputation, message)
    );
    assert_eq!(
        one(&computation("", "\nNo section.\n")),
        problem(5, Check::OkfComputation, message)
    );
    assert_eq!(
        one(&computation(
            "",
            "\n# Computation\n\n    A\n\nText.\n\n    B\n"
        )),
        problem(6, Check::OkfComputation, message)
    );
}

#[test]
fn every_computation_section_counts() {
    let message = "without `computation`, the body holds the computation as exactly one code block under `# Computation` (OKF §10.3)";
    assert_eq!(
        one(&computation(
            "",
            "\n# Computation\n\n    A\n\n# Computation\n\n    B\n"
        )),
        problem(6, Check::OkfComputation, message)
    );
    assert_eq!(
        one(&computation(
            "computation: f.sql\n",
            "\n# Computation\n\nSee the file.\n\n# Computation\n\n    B\n"
        )),
        problem(
            13,
            Check::OkfComputation,
            "`computation` names the file, so the body holds no code block under `# Computation` (OKF §10.3)"
        )
    );
}

#[test]
fn a_block_under_another_heading_does_not_count() {
    assert_eq!(
        definition(&computation(
            "",
            "\n# Example\n\n    NOT THIS\n\n# Computation\n\n    THIS\n\n# Notes\n\n    NOR THIS\n"
        )),
        Some(Definition::Inline(owned("THIS\n")))
    );
}

#[test]
fn a_file_and_a_block_conflict() {
    assert_eq!(
        one(&computation(
            "computation: f.sql\n",
            "\n# Computation\n\n    SELECT 1\n"
        )),
        problem(
            9,
            Check::OkfComputation,
            "`computation` names the file, so the body holds no code block under `# Computation` (OKF §10.3)"
        )
    );
}

#[test]
fn runtime_is_required_and_not_empty() {
    assert_eq!(
        found(&document(
            "type: Attested Computation\n",
            "\n# Computation\n\n    X\n"
        )),
        [problem(
            2,
            Check::OkfComputation,
            "`runtime` is missing; it is required (OKF §10.2)"
        )]
    );
    assert_eq!(
        one(&document(
            "type: Attested Computation\nruntime: ' '\n",
            "\n# Computation\n\n    X\n"
        )),
        problem(3, Check::OkfComputation, "`runtime` is empty (OKF §10.2)")
    );
    assert_eq!(
        one(&document(
            "type: Attested Computation\nruntime: 1\n",
            "\n# Computation\n\n    X\n"
        )),
        problem(
            3,
            Check::OkfComputation,
            "`runtime` is not a string (OKF §10.2)"
        )
    );
}

#[test]
fn an_empty_computation_path() {
    assert_eq!(
        one(&computation("computation: ''\n", "")),
        problem(
            4,
            Check::OkfComputation,
            "`computation` is empty (OKF §10.2)"
        )
    );
}

#[test]
fn computation_fields_on_another_type_are_ignored() {
    assert_eq!(
        clean(
            "a.md",
            &document("type: Metric\nruntime: 1\nparameters: x\n", "")
        )
        .computation,
        None
    );
}

#[test]
fn parameters_are_named_typed_and_required_flags() {
    let body = "\n# Computation\n\n    X\n";
    assert_eq!(
        clean(
            "c.md",
            &computation(
                "parameters:\n  - { name: year, type: integer, required: false }\n",
                body
            )
        )
        .computation
        .map(|computation| computation.parameters),
        Some(vec![Parameter {
            required: false,
            ..parameter("year", "integer")
        }])
    );
    assert_eq!(
        one(&computation("parameters: x\n", body)),
        problem(
            4,
            Check::OkfComputation,
            "`parameters` is not a list (OKF §10.2)"
        )
    );
    assert_eq!(
        found(&computation("parameters:\n  - { x: 1 }\n  - y\n", body)),
        [
            problem(
                5,
                Check::OkfComputation,
                "`parameters[0].name` is missing; it is required (OKF §10.2)"
            ),
            problem(
                5,
                Check::OkfComputation,
                "`parameters[0].type` is missing; it is required (OKF §10.2)"
            ),
            problem(
                5,
                Check::OkfComputation,
                "`parameters[0].required` is missing; it is required (OKF §10.2)"
            ),
            problem(
                6,
                Check::OkfComputation,
                "`parameters[1]` is not a mapping (OKF §10.2)"
            ),
        ]
    );
    assert_eq!(
        one(&computation(
            "parameters:\n  - { name: y, type: t, required: yes }\n",
            body
        )),
        problem(
            5,
            Check::OkfComputation,
            "`parameters[0].required` is not a boolean (OKF §10.2)"
        )
    );
    assert_eq!(
        one(&computation(
            "parameters:\n  - { name: '', type: t, required: true }\n",
            body
        )),
        problem(
            5,
            Check::OkfComputation,
            "`parameters[0].name` is empty (OKF §10.2)"
        )
    );
}

#[test]
fn parameter_names_are_unique_by_a_strict_reading() {
    assert_eq!(
        one(&computation(
            "parameters:\n  - { name: a, type: t, required: true }\n  - { name: a, type: u, required: true }\n",
            "\n# Computation\n\n    X\n"
        )),
        problem(
            6,
            Check::OkfComputation,
            "`parameters[1].name` repeats the parameter name `a` (emberdeck reads OKF §10.2 strictly)"
        )
    );
    assert_eq!(
        found(&computation(
            "parameters:\n  - {}\n  - { name: x, type: t, required: true }\n  - name: x\n    type: t\n    required: true\n",
            "\n# Computation\n\n    X\n"
        ))
        .pop(),
        Some(problem(
            7,
            Check::OkfComputation,
            "`parameters[2].name` repeats the parameter name `x` (emberdeck reads OKF §10.2 strictly)"
        ))
    );
}

#[test]
fn executor_and_attester_name_a_resource_by_a_strict_reading() {
    let body = "\n# Computation\n\n    X\n";
    assert_eq!(
        one(&computation("executor: {}\n", body)),
        problem(
            4,
            Check::OkfComputation,
            "`executor.resource` is missing; it is required (emberdeck reads OKF §10.2 strictly)"
        )
    );
    assert_eq!(
        one(&computation("attester: { other: 1 }\n", body)),
        problem(
            4,
            Check::OkfComputation,
            "`attester.resource` is missing; it is required (emberdeck reads OKF §10.2 strictly)"
        )
    );
    assert_eq!(
        one(&computation("executor: x\n", body)),
        problem(
            4,
            Check::OkfComputation,
            "`executor` is not a mapping (OKF §10.2)"
        )
    );
    assert_eq!(
        one(&computation("attester: x\n", body)),
        problem(
            4,
            Check::OkfComputation,
            "`attester` is not a mapping (OKF §10.2)"
        )
    );
    assert_eq!(
        one(&computation("executor: { resource: '' }\n", body)),
        problem(
            4,
            Check::OkfComputation,
            "`executor.resource` is empty (emberdeck reads OKF §10.2 strictly)"
        )
    );
    assert_eq!(
        one(&computation(
            "executor: { resource: r, receipt: [a, 1] }\n",
            body
        )),
        problem(
            4,
            Check::OkfComputation,
            "`executor.receipt[1]` is not a string (OKF §10.2)"
        )
    );
    assert_eq!(
        clean("c.md", &computation("executor: { resource: r }\n", body))
            .computation
            .and_then(|computation| computation.executor),
        Some(Executor {
            resource: Some(owned("r")),
            receipt: Vec::new(),
        })
    );
}

#[test]
fn a_footnote_names_a_source_id_by_a_strict_reading() {
    assert_eq!(
        one(&document(
            "type: A\nsources:\n  - id: a\n    resource: r\n",
            "\nA claim.[^a] Another.[^b]\n\n[^a]: A\n[^b]: B\n"
        )),
        problem(
            8,
            Check::OkfSources,
            "the footnote `[^b]` names no `sources[].id` (emberdeck reads OKF §5.1 strictly)"
        )
    );
}

#[test]
fn a_footnote_without_a_definition_is_plain_text_by_a_strict_reading() {
    assert_eq!(
        one(&document(
            "type: A\nsources:\n  - id: a\n    resource: r\n",
            "\nA claim.[^a]\n"
        )),
        problem(
            8,
            Check::OkfSources,
            "the footnote `[^a]` has no definition, so Markdown reads it as plain text (emberdeck reads OKF §5.1 strictly)"
        )
    );
}

#[test]
fn bracket_text_in_code_and_entities_is_no_footnote() {
    let text = document(
        "type: A\n",
        "\n```sql\nSELECT REGEXP_REPLACE(x, \"[^0-9]\", \"\")\n```\n\n    [^abc]\n\nUse `[^x]` and &#91;^entity] literally.\n",
    );
    assert_eq!(found(&text), []);
}

#[test]
fn a_footnote_to_a_source_missing_its_resource_is_not_reported_twice() {
    assert_eq!(
        lines(&document(
            "type: A\nsources:\n  - id: a\n",
            "\nA claim.[^a]\n\n[^a]: A\n"
        )),
        [(4, Check::OkfSources)]
    );
}

#[test]
fn citations_is_reported_only_as_a_list() {
    assert_eq!(
        lines(&document(
            "type: A\n",
            "\n# Citations\n\n- https://x\n\n## Citations\n\n- y\n"
        )),
        [(5, Check::OkfLegacy)]
    );
    assert_eq!(
        found(&document(
            "type: A\n",
            "\n# Citations\n\nWe cite with footnotes.\n"
        )),
        []
    );
}

#[test]
fn trust_tiers() {
    let tier = |frontmatter: &str| clean("a.md", &document(frontmatter, "")).trust_tier();
    assert_eq!(tier("type: A\n"), TrustTier::Unverified);
    assert_eq!(
        tier("type: A\nverified: { by: process:n, at: 2026-01-01T00:00:00Z }\n"),
        TrustTier::MachineConfirmed
    );
    assert_eq!(
        tier(
            "type: A\nverified:\n  - { by: process:n, at: 2026-01-01T00:00:00Z }\n  - { by: human:a, at: 2026-01-02T00:00:00Z }\n"
        ),
        TrustTier::HumanReviewed
    );
}

#[test]
fn the_latest_verification_is_the_last_verified_time() {
    let concept = clean(
        "a.md",
        &document(
            "type: A\nverified:\n  - { by: human:a, at: 2026-01-02T00:00:00+05:00 }\n  - { by: human:b, at: 2026-01-01T23:00:00Z }\n  - { by: human:c, at: 2026-01-01T00:00:00Z }\n",
            "",
        ),
    );
    assert_eq!(
        concept.last_verified(),
        Some(&stamp("2026-01-01T23:00:00Z"))
    );
    assert_eq!(
        clean("a.md", &document("type: A\n", "")).last_verified(),
        None
    );
}

#[test]
fn a_source_uses_its_own_usage_window_else_the_concept_window() {
    let concept = clean(
        "a.md",
        &document(
            "type: A\nusage_window: { from: 2026-01-01T00:00:00Z, to: 2026-02-01T00:00:00Z }\nsources:\n  - resource: own\n    usage_window: { from: 2026-03-01T00:00:00Z, to: 2026-04-01T00:00:00Z }\n  - resource: shared\n",
            "",
        ),
    );
    let windows: Vec<Option<&Window>> = concept
        .sources
        .iter()
        .map(|source| concept.usage_window_of(source))
        .collect();
    assert_eq!(
        windows,
        [
            concept
                .sources
                .first()
                .and_then(|source| source.usage_window.as_ref()),
            concept.usage_window.as_ref()
        ]
    );
    assert_ne!(windows.first(), windows.get(1));
    let alone = clean(
        "a.md",
        &document("type: A\nsources:\n  - resource: r\n", ""),
    );
    assert_eq!(
        alone
            .sources
            .first()
            .and_then(|source| alone.usage_window_of(source)),
        None
    );
}

#[test]
fn staleness_compares_instants() {
    let concept = clean(
        "a.md",
        &document("type: A\nstale_after: 2026-09-23T02:00:00+02:00\n", ""),
    );
    assert!(!concept.is_stale(&instant("2026-09-22T23:59:59Z")));
    assert!(concept.is_stale(&instant("2026-09-23T00:00:00Z")));
    assert!(concept.is_stale(&instant("2026-09-23T00:00:01Z")));
    assert!(!clean("a.md", &document("type: A\n", "")).is_stale(&instant("9999-12-31T00:00:00Z")));
}

#[test]
fn last_changed_falls_back_to_timestamp_only_without_generated() {
    let with_generated = Concept {
        generated: Some(generated("human:a", "2026-02-01T00:00:00Z")),
        timestamp: Some(owned("2026-01-01T00:00:00Z")),
        ..base("a.md", "---\ntype: A\n---\n", "A")
    };
    assert_eq!(with_generated.last_changed(), Some("2026-02-01T00:00:00Z"));
    let generated_without_at = Concept {
        generated: Some(Generated {
            by: owned("human:a"),
            at: None,
        }),
        ..with_generated.clone()
    };
    assert_eq!(generated_without_at.last_changed(), None);
    let legacy = Concept {
        generated: None,
        ..with_generated
    };
    assert_eq!(legacy.last_changed(), Some("2026-01-01T00:00:00Z"));
}

proptest! {
    #[test]
    fn parse_never_panics_and_lines_start_at_one(text in any::<String>()) {
        let (concept, problems) = parse("a.md", &text);
        prop_assert!(problems.iter().all(|problem| problem.line >= 1));
        prop_assert!(concept.is_none() || problems.iter().all(super::Problem::is_strict));
    }

    #[test]
    fn frontmatter_like_text_never_panics(
        yaml in "[a-z_:{}\\[\\], 0-9'\"\n-]{0,80}",
        body in "[a-z#\\[\\]^:`\n -]{0,80}",
    ) {
        let (concept, problems) = parse("a.md", &document(&yaml, &body));
        prop_assert!(problems.iter().all(|problem| problem.line >= 1));
        prop_assert_eq!(
            concept.is_some(),
            problems.iter().all(super::Problem::is_strict) && concept.is_some()
        );
    }
}

#[test]
fn a_usage_window_reports_both_missing_ends() {
    assert_eq!(
        lines(&document("type: A\nusage_window: { a: 1 }\n", "")),
        [(3, Check::OkfSources), (3, Check::OkfSources)]
    );
}

#[test]
fn a_window_whose_ends_are_the_same_instant_has_no_finding() {
    assert_eq!(
        lines(&document(
            "type: A\nusage_window: { from: 2026-06-01T02:00:00+02:00, to: 2026-06-01T00:00:00Z }\n",
            ""
        )),
        []
    );
}
