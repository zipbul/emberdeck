use proptest::prelude::*;

use super::Concept;
use crate::finding::{Check, Finding};
use crate::{Code, File, Request};

fn parse(path: &str, text: &str) -> (Option<Concept>, Vec<super::Problem>) {
    let decoded = super::parse(path, text);
    (decoded.concept, decoded.problems)
}

fn document(frontmatter: &str, body: &str) -> String {
    format!("---\n{frontmatter}---\n{body}")
}

fn findings_of(path: &str, text: &str) -> Vec<Finding> {
    parse(path, text)
        .1
        .into_iter()
        .map(|problem| problem.located(path))
        .collect()
}

fn findings(text: &str) -> Vec<Finding> {
    findings_of("a.md", text)
}

fn checks(text: &str) -> Vec<(usize, Check)> {
    let mut checks: Vec<(usize, Check)> = findings(text)
        .into_iter()
        .map(|finding| (finding.line, finding.check))
        .collect();
    checks.sort_unstable();
    checks
}

fn sorted(text: &str) -> Vec<Finding> {
    let mut found = findings(text);
    found.sort_unstable_by_key(|finding| (finding.line, finding.check));
    found
}

fn located(found: &[Finding]) -> Vec<(usize, Check)> {
    found
        .iter()
        .map(|finding| (finding.line, finding.check))
        .collect()
}

fn single(text: &str) -> Finding {
    let mut found = findings(text);
    assert_eq!(found.len(), 1, "{text:?}: {found:?}");
    found.remove(0)
}

fn assert_strict(finding: &Finding, section: &str, case: &str) {
    assert!(finding.message.contains("strictly"), "{case}: {finding:?}");
    assert!(finding.message.contains(section), "{case}: {finding:?}");
}

fn assert_not_strict(finding: &Finding, case: &str) {
    assert!(!finding.message.contains("strictly"), "{case}: {finding:?}");
}

fn names_path(finding: &Finding, steps: &[&str]) -> bool {
    let mut rest = finding.message.as_str();
    for step in steps {
        let Some(at) = rest.find(step) else {
            return false;
        };
        rest = rest
            .get(at.saturating_add(step.len())..)
            .unwrap_or_default();
    }
    true
}

fn assert_names_path(finding: &Finding, steps: &[&str], case: &str) {
    assert!(
        names_path(finding, steps),
        "{case}: {steps:?} in order in {finding:?}"
    );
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

```
SELECT SUM(amount) AS revenue
FROM finance.recognized_revenue
WHERE fiscal_year = @year
```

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

```
SELECT SUM(amount) AS revenue
FROM finance.recognized_revenue
WHERE fiscal_year = @year
```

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

```
SELECT gross_profit
FROM {{ ref('fct_income_statement') }}
WHERE fiscal_year = {{ var('year') }}
  AND segment = {{ var('segment') }}
```

Gross profit by segment per the cost-allocation standard.[^cost-alloc]

[^cost-alloc]: Cost allocation standard
";

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn the_specification_examples_give_no_finding() {
    for (example, path, text) in [
        ("§4.3", "tables/orders.md", SPEC_4_3),
        ("§4.4", "playbooks/freshness.md", SPEC_4_4),
        ("§10.2", "computations/revenue.md", SPEC_10_2),
        (
            "Appendix A income statement",
            "metrics/income-statement.md",
            APPENDIX_INCOME_STATEMENT,
        ),
        (
            "Appendix A revenue",
            "computations/revenue.md",
            APPENDIX_REVENUE,
        ),
        (
            "Appendix A profit",
            "computations/profit.md",
            APPENDIX_PROFIT,
        ),
    ] {
        assert_eq!(findings_of(path, text), [], "{example}");
    }
}

// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn appendix_a_v0_1_form_gives_the_two_legacy_findings() {
    let mut found = findings_of("metrics/income-statement.md", APPENDIX_V01);
    found.sort_unstable_by_key(|finding| finding.line);
    assert_eq!(
        located(&found),
        [(6, Check::OkfLegacy), (26, Check::OkfLegacy)]
    );
    assert_strict(&found[0], "§13.1", "timestamp");
    assert_strict(&found[1], "§13.1", "# Citations");
}

// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
#[test]
fn a_type_alone_gives_no_finding() {
    assert_eq!(checks(&document("type: Anything New\n", "\nBody.\n")), []);
}

// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
#[test]
fn a_type_of_white_space_is_a_non_empty_string() {
    for kind in ["' '", "\"\\t\"", "!!str ' '"] {
        assert_eq!(
            checks(&document(&format!("type: {kind}\n"), "")),
            [],
            "{kind}"
        );
    }
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
#[test]
fn unknown_keys_give_no_finding() {
    assert_eq!(
        checks(&document("type: A\nowner: team\nscore: 3\n", "")),
        []
    );
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_number_a_boolean_or_a_null_as_title_description_or_resource_is_a_strict_finding() {
    for key in ["title", "description", "resource"] {
        for value in [
            "2024", "5", "0.20", "-1e3", ".inf", "true", "false", "~", "null", "",
        ] {
            let case = format!("{key}: {value}");
            let finding = single(&document(&format!("type: A\n{case}\n"), ""));
            assert_eq!(
                (finding.line, finding.check),
                (3, Check::OkfField),
                "{case}"
            );
            assert_strict(&finding, "§4.1", &case);
            assert!(finding.message.contains(key), "{case}: {finding:?}");
        }
    }
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
#[test]
fn a_string_as_title_description_or_resource_gives_no_finding() {
    for key in ["title", "description", "resource"] {
        for value in [
            "Orders",
            "''",
            "'5'",
            "\"true\"",
            "!!str 5",
            "not a URI",
            "|\n  block",
        ] {
            assert_eq!(
                checks(&document(&format!("type: A\n{key}: {value}\n"), "")),
                [],
                "{key}: {value}"
            );
        }
    }
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_anchored_or_tagged_number_where_a_name_belongs_is_a_strict_finding() {
    for value in ["&a 9", "!!int 9"] {
        let found = sorted(&document(
            &format!("type: A\nresource: {value}\nsources:\n  - resource: {value}\n"),
            "",
        ));
        assert_eq!(
            located(&found),
            [(3, Check::OkfField), (5, Check::OkfSources)],
            "{value}"
        );
        assert_strict(&found[0], "§4.1", value);
        assert_strict(&found[1], "§5.1", value);
    }
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_quoted_scalar_under_a_core_tag_other_than_str_is_a_strict_finding() {
    for tag in [
        "!!int",
        "!!float",
        "!!bool",
        "!!null",
        "!<tag:yaml.org,2002:int>",
    ] {
        let finding = single(&document(&format!("type: A\nresource: {tag} \"7\"\n"), ""));
        assert_eq!((finding.line, finding.check), (3, Check::OkfField), "{tag}");
        assert_strict(&finding, "§4.1", tag);
        assert!(finding.message.contains("resource"), "{tag}: {finding:?}");
    }
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
#[test]
fn a_scalar_under_the_str_tag_or_quoted_is_a_string() {
    for value in [
        "!!str \"7\"",
        "\"7\"",
        "!!str 7",
        "!<tag:yaml.org,2002:str> \"7\"",
    ] {
        assert_eq!(
            checks(&document(&format!("type: A\nresource: {value}\n"), "")),
            [],
            "{value}"
        );
    }
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_collection_as_title_description_or_resource_breaks_okf() {
    for key in ["title", "description", "resource"] {
        for (value, line) in [("[a, b]", 3), ("{a: b}", 3), ("\n  - a", 4)] {
            let case = format!("{key}: {value}");
            let finding = single(&document(&format!("type: A\n{case}\n"), ""));
            assert_eq!(
                (finding.line, finding.check),
                (line, Check::OkfField),
                "{case}"
            );
            assert!(finding.message.contains(key), "{case}: {finding:?}");
            assert_not_strict(&finding, &case);
        }
    }
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
#[test]
fn invalid_yaml_is_a_frontmatter_finding() {
    assert_eq!(
        single(&document("type: A\ntitle: [x\n", "")).check,
        Check::OkfFrontmatter
    );
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
#[test]
fn a_frontmatter_that_is_not_one_mapping_gives_no_type_finding() {
    for yaml in [
        "- type\n",
        "just text\n",
        "",
        "# note\n",
        "~\n",
        "type: [x\n",
        "b: c: d\n",
        "type: A\n...\ntype: B\n",
    ] {
        assert_eq!(
            single(&document(yaml, "")).check,
            Check::OkfFrontmatter,
            "{yaml}"
        );
    }
}

fn no_type(text: &str) -> (usize, Check) {
    let finding = single(text);
    assert!(finding.message.contains("type"), "{text:?}: {finding:?}");
    assert_not_strict(&finding, text);
    (finding.line, finding.check)
}

// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_frontmatter_without_a_non_empty_type() {
    for (yaml, line) in [
        ("title: A\n", 2),
        ("{title: A}\n", 2),
        ("{}\n", 2),
        ("# note\n\ntitle: A\n", 4),
    ] {
        assert_eq!(
            no_type(&document(yaml, "")),
            (line, Check::OkfType),
            "{yaml}"
        );
    }
    for yaml in [
        "type:\n",
        "type: ''\n",
        "type: 3\n",
        "type: [a]\n",
        "type: true\n",
        "type: !!int \"3\"\n",
    ] {
        assert_eq!(
            no_type(&document(&format!("title: A\n{yaml}"), "")),
            (3, Check::OkfType),
            "{yaml}"
        );
    }
}

// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn fields_are_still_checked_without_a_type() {
    assert_eq!(
        checks(&document(
            "title: 5\nstatus: bogus\nstale_after: tomorrow\ntimestamp: x\n",
            "\n# Citations\n\n- x\n"
        )),
        [
            (2, Check::OkfType),
            (2, Check::OkfField),
            (3, Check::OkfLifecycle),
            (4, Check::OkfLifecycle),
            (5, Check::OkfLegacy),
            (10, Check::OkfLegacy),
        ]
    );
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn tags_that_are_not_a_list_of_strings_break_okf() {
    let whole: &[&str] = &["tags"];
    let second: &[&str] = &["tags", "1"];
    for (yaml, line, path) in [
        ("tags: x\n", 3, whole),
        ("tags: 7\n", 3, whole),
        ("tags: ~\n", 3, whole),
        ("tags: {a: b}\n", 3, whole),
        ("tags: [a, [b]]\n", 3, second),
        ("tags: [a, 7]\n", 3, second),
        ("tags: [a, true]\n", 3, second),
        ("tags: [a, ~]\n", 3, second),
        ("tags:\n  - a\n  - {b: c}\n", 5, second),
        ("tags:\n  - a\n  -\n", 5, second),
    ] {
        let finding = single(&document(&format!("type: A\n{yaml}"), ""));
        assert_eq!(
            (finding.line, finding.check),
            (line, Check::OkfField),
            "{yaml}"
        );
        assert_names_path(&finding, path, yaml);
        assert_not_strict(&finding, yaml);
    }
}

// @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
#[test]
fn tags_that_are_a_list_of_strings_give_no_finding() {
    for yaml in [
        "tags: []\n",
        "tags: [a, '7', !!str 8]\n",
        "tags:\n  - a b\n",
    ] {
        assert_eq!(
            checks(&document(&format!("type: A\n{yaml}"), "")),
            [],
            "{yaml}"
        );
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn sources_is_a_list_of_mappings() {
    assert_eq!(
        checks(&document("type: A\nsources: x\n", "")),
        [(3, Check::OkfSources)]
    );
    assert_eq!(
        checks(&document("type: A\nsources:\n  - x\n", "")),
        [(4, Check::OkfSources)]
    );
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_source_needs_a_resource() {
    assert_eq!(
        checks(&document("type: A\nsources:\n  - id: a\n", "")),
        [(4, Check::OkfSources)]
    );
    assert_eq!(
        checks(&document("type: A\nsources:\n  - resource: ''\n", "")),
        [(4, Check::OkfSources)]
    );
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn source_names_that_are_numbers_are_strict_findings() {
    let found = sorted(&document(
        "type: A\nsources:\n  - resource: 7\n    id: 1\n    title: 2.50\n",
        "",
    ));
    assert_eq!(
        located(&found),
        [
            (4, Check::OkfSources),
            (5, Check::OkfSources),
            (6, Check::OkfSources),
        ]
    );
    assert_strict(&found[0], "§5.1", "resource");
    assert_strict(&found[1], "§5.1", "id");
    assert_strict(&found[2], "§5.1", "title");
}

fn source_resource(value: &str) -> Finding {
    single(&document(
        &format!("type: A\nsources:\n  - resource: {value}\n"),
        "",
    ))
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_source_resource_that_is_a_number_or_a_boolean_is_a_strict_finding() {
    for value in ["7", "2.5", "true", "!!int \"7\""] {
        let finding = source_resource(value);
        assert_eq!(
            (finding.line, finding.check),
            (4, Check::OkfSources),
            "{value}"
        );
        assert_strict(&finding, "§5.1", value);
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_source_resource_that_is_a_collection_or_a_null_breaks_okf() {
    for value in ["[r]", "{a: r}", "~", "", "!<tag:yaml.org,2002:null> ''"] {
        let finding = source_resource(value);
        assert_eq!(
            (finding.line, finding.check),
            (4, Check::OkfSources),
            "{value}"
        );
        assert_not_strict(&finding, value);
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_source_name_that_is_a_collection_breaks_what_okf_states() {
    for (key, value) in [
        ("id", "[a]"),
        ("id", "{a: b}"),
        ("title", "[a]"),
        ("title", "{a: b}"),
    ] {
        let finding = single(&document(
            &format!("type: A\nsources:\n  - resource: r\n    {key}: {value}\n"),
            "",
        ));
        let case = format!("{key}: {value}");
        assert_eq!(
            (finding.line, finding.check),
            (5, Check::OkfSources),
            "{case}"
        );
        assert_not_strict(&finding, &case);
        assert_names_path(&finding, &["sources", "0", key], &case);
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn source_ids_are_unique_by_a_strict_reading() {
    for (first, second) in [
        ("a", "a"),
        ("s", "S"),
        ("a b", "A  b"),
        ("Straße", "STRASSE"),
        ("\"a\\vb\"", "A B"),
    ] {
        let finding = single(&document(
            &format!(
                "type: A\nsources:\n  - id: {first}\n    resource: r\n  - id: {second}\n    resource: s\n"
            ),
            "",
        ));
        assert_eq!(
            (finding.line, finding.check),
            (6, Check::OkfSources),
            "{second}"
        );
        assert_strict(&finding, "§5.1", second);
        assert_names_path(&finding, &["sources", "1", "id"], second);
    }
}

fn author(value: &str) -> String {
    document(
        &format!("type: A\nsources:\n  - resource: r\n    author: {value}\n"),
        "",
    )
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(105515af-eed0-4fa8-b6b2-277ef86a68f6)
#[test]
fn a_source_author_that_is_an_actor_or_a_team_gives_no_finding() {
    for value in [
        "\"human:a\"",
        "\"process:b\"",
        "\"agent/1.0\"",
        "\"team:finance-fpa\"",
        "\"team:ga4-docs\"",
    ] {
        assert_eq!(checks(&author(value)), [], "{value}");
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(105515af-eed0-4fa8-b6b2-277ef86a68f6)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_source_author_of_another_form_breaks_okf() {
    for value in [
        "\"nonsense\"",
        "\"team:\"",
        "\"team\"",
        "\"human:\"",
        "\"/x\"",
        "\"x/\"",
        "3",
        "2.5",
        "true",
        "!!int \"3\"",
        "[a/1]",
    ] {
        let finding = single(&author(value));
        assert_eq!(
            (finding.line, finding.check),
            (5, Check::OkfSources),
            "{value}"
        );
        assert_not_strict(&finding, value);
    }
}

fn count(value: &str) -> String {
    document(
        &format!("type: A\nsources:\n  - resource: r\n    usage_count: {value}\n"),
        "",
    )
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
#[test]
fn usage_count_is_a_non_negative_integer_in_any_yaml_spelling() {
    for value in [
        "0",
        "-0",
        "+5",
        "0o17",
        "0xff",
        "0xFF",
        "18446744073709551615",
        "18446744073709551616",
        "0x10000000000000000",
        "&a 5",
        "!!int 5",
        "!!int '5'",
        "!!int \"0x1f\"",
        "&a !!int '+5'",
        "&a !!int # c\n      18446744073709551616",
        "!<tag:yaml.org,2002:int> 5",
        "!<tag:yaml.org,2002:int> '5'",
    ] {
        assert_eq!(checks(&count(value)), [], "{value}");
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_null_a_quoted_count_or_a_whole_float_as_usage_count_is_a_strict_finding() {
    for value in [
        "~",
        "null",
        "",
        "!!null ''",
        "'5'",
        "\"0x1f\"",
        "'+5'",
        "!!str 7",
        "! 7",
        "5.0",
        "5.",
        "5e2",
        "1e19",
        "2.50e1",
        "0.0",
        "-0.0",
        "!!float 7",
        "!!float '7'",
        "!<tag:yaml.org,2002:str> 5",
        "!<tag:yaml.org,2002:float> 5",
        "!<tag:yaml.org,2002:null> ''",
    ] {
        let finding = single(&count(value));
        assert_eq!(
            (finding.line, finding.check),
            (5, Check::OkfSources),
            "{value}"
        );
        assert_strict(&finding, "§5.1", value);
        assert_names_path(&finding, &["sources", "0", "usage_count"], value);
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn any_other_usage_count_breaks_okf() {
    for value in [
        "-1",
        "'-1'",
        "-5.0",
        "1.5",
        "5e-1",
        ".5",
        ".inf",
        ".nan",
        "many",
        "'many'",
        "''",
        "true",
        "[5]",
        "{a: 5}",
        "0x",
        "0o8",
        "++5",
        "0x+5",
        "0o+5",
        "'0x'",
        "!!int many",
        "!!int 'many'",
        "!!int '-1'",
        "!!int \"\"",
        "!!float many",
        "!!bool 5",
        "!local 7",
        "!<tag:example.com,2000:int> 5",
        ".",
        "e5",
        "'5.0'",
    ] {
        let finding = single(&count(value));
        assert_eq!(
            (finding.line, finding.check),
            (5, Check::OkfSources),
            "{value}"
        );
        assert_not_strict(&finding, value);
    }
}

fn aliased(value: &str) -> String {
    document(
        &format!("type: A\nextra: &n {value}\nsources:\n  - resource: r\n    usage_count: *n\n"),
        "",
    )
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
#[test]
fn a_usage_count_through_an_alias_to_an_integer_gives_no_finding() {
    for value in ["7", "18446744073709551616", "!!int '7'"] {
        assert_eq!(checks(&aliased(value)), [], "{value}");
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_usage_count_through_an_alias_to_a_string_or_a_whole_float_is_a_strict_finding() {
    for value in ["'5'", "!!str 5", "5.0"] {
        let finding = single(&aliased(value));
        assert_eq!(
            (finding.line, finding.check),
            (6, Check::OkfSources),
            "{value}"
        );
        assert_strict(&finding, "§5.1", value);
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_usage_count_through_an_alias_to_any_other_value_breaks_okf() {
    for value in ["1.5", "many"] {
        let finding = single(&aliased(value));
        assert_eq!(
            (finding.line, finding.check),
            (6, Check::OkfSources),
            "{value}"
        );
        assert_not_strict(&finding, value);
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn last_modified_is_a_datetime() {
    assert_eq!(
        checks(&document(
            "type: A\nsources:\n  - resource: r\n    last_modified: 2026-04-02\n",
            ""
        )),
        [(5, Check::OkfSources)]
    );
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
#[test]
fn a_source_may_carry_its_own_usage_window() {
    assert_eq!(
        checks(&document(
            "type: A\nsources:\n  - resource: r\n    usage_window: { from: 2026-06-01T00:00:00Z, to: 2026-06-02T00:00:00Z }\n",
            "",
        )),
        []
    );
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_usage_window_is_a_mapping_with_from_and_to() {
    for yaml in [
        "usage_window: x\n",
        "usage_window: { to: 2026-06-02T00:00:00Z }\n",
        "usage_window: { from: 2026-06-02T00:00:00Z }\n",
        "usage_window: { from: x, to: 2026-06-02T00:00:00Z }\n",
    ] {
        assert_eq!(
            checks(&document(&format!("type: A\n{yaml}"), "")),
            [(3, Check::OkfSources)],
            "{yaml}"
        );
    }
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_generated_without_an_actor_or_with_a_bad_time_is_a_trust_finding() {
    for yaml in [
        "generated: x\n",
        "generated: { at: 2026-01-01T00:00:00Z }\n",
        "generated: { by: human:a, at: later }\n",
    ] {
        assert_eq!(
            checks(&document(&format!("type: A\n{yaml}"), "")),
            [(3, Check::OkfTrust)],
            "{yaml}"
        );
    }
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
#[test]
fn a_generated_with_only_an_actor_gives_no_finding() {
    assert_eq!(
        checks(&document("type: A\ngenerated: { by: human:a }\n", "")),
        []
    );
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
#[test]
fn an_actor_in_one_of_the_three_forms_gives_no_finding() {
    for actor in ["human:a", "process:b", "tool/1.0"] {
        assert_eq!(
            checks(&document(
                &format!("type: A\ngenerated: {{ by: \"{actor}\" }}\n"),
                ""
            )),
            [],
            "{actor}"
        );
    }
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_actor_in_another_form_is_a_trust_finding() {
    for actor in ["human:", "process:", "/x", "x/", "team", "team:finance"] {
        assert_eq!(
            checks(&document(
                &format!("type: A\ngenerated: {{ by: \"{actor}\" }}\n"),
                ""
            )),
            [(3, Check::OkfTrust)],
            "{actor}"
        );
    }
}

const AT: &str = "2026-01-01T00:00:00Z";

fn bundle_with(note: &str) -> Vec<File> {
    [
        (
            "index.md",
            "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n",
        ),
        ("log.md", "# Log\n"),
        (
            "project.md",
            "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n",
        ),
        ("a.md", note),
    ]
    .map(|(path, text)| File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    })
    .into()
}

fn record_of(files: &[File]) -> File {
    let token = crate::status(&crate::tests::contents(files), &Code::default())
        .documents
        .into_iter()
        .find(|line| line.state.path == "a.md")
        .expect("a line for the document")
        .state
        .token
        .expect("a token");
    let confirmation = crate::confirm(
        &crate::tests::contents(files),
        &Request {
            path: "a.md",
            token: &token,
            by: "a/1",
            at: AT,
        },
    )
    .expect("a confirmation");
    File {
        path: confirmation.path,
        bytes: serde_json::to_vec(&confirmation.record).expect("a record"),
    }
}

// @ed(033c1273-3d27-44ed-8b72-f5c31517a5d7)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn a_bare_verified_mapping_is_a_list_of_that_one_event() {
    let record = record_of(&bundle_with("---\ntype: Note\nstatus: draft\n---\nText.\n"));
    let mut confirmed = bundle_with(
        "---\ntype: Note\nverified:\n  by: a/1\n  at: 2026-01-01T00:00:00Z\n---\nText.\n",
    );
    confirmed.push(record);
    assert_eq!(
        crate::check(&crate::tests::contents(&confirmed), &Code::default(), None)
            .into_iter()
            .filter(|finding| finding.path == "a.md")
            .collect::<Vec<_>>(),
        []
    );
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_verification_event_without_by_and_at_is_a_trust_finding() {
    assert_eq!(
        checks(&document("type: A\nverified:\n  - { x: 1 }\n  - y\n", "")),
        [
            (4, Check::OkfTrust),
            (4, Check::OkfTrust),
            (5, Check::OkfTrust)
        ]
    );
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_verified_scalar_is_a_trust_finding() {
    assert_eq!(
        checks(&document("type: A\nverified: x\n", "")),
        [(3, Check::OkfTrust)]
    );
}

// @ed(1f7ccd71-ee31-4432-83ae-6544a3a754a5)
// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_deprecated_status_is_a_strict_lifecycle_finding() {
    let finding = single(&document("type: A\nstatus: deprecated\n", ""));
    assert_eq!((finding.line, finding.check), (3, Check::OkfLifecycle));
    assert_strict(&finding, "§5.4", "deprecated");
}

// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
#[test]
fn a_draft_a_stable_or_no_status_gives_no_finding() {
    for yaml in [
        "type: A\nstatus: draft\n",
        "type: A\nstatus: stable\n",
        "type: A\n",
    ] {
        assert_eq!(checks(&document(yaml, "")), [], "{yaml}");
    }
}

// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn any_other_status_is_a_lifecycle_finding() {
    for value in ["retired", "1"] {
        assert_eq!(
            checks(&document(&format!("type: A\nstatus: {value}\n"), "")),
            [(3, Check::OkfLifecycle)],
            "{value}"
        );
    }
}

// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
#[test]
fn a_stale_after_that_is_an_absolute_instant_gives_no_finding() {
    assert_eq!(
        checks(&document(
            "type: A\nstale_after: 2026-09-23T00:00:00+02:00\n",
            ""
        )),
        []
    );
}

// @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_stale_after_that_is_a_date_is_a_lifecycle_finding() {
    assert_eq!(
        checks(&document("type: A\nstale_after: 2026-12-31\n", "")),
        [(3, Check::OkfLifecycle)]
    );
}

// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn timestamp_is_reported_even_when_generated_is_present() {
    assert_eq!(
        checks(&document(
            "type: A\ngenerated: { by: human:a }\ntimestamp: '2026-01-01T00:00:00Z'\n",
            ""
        )),
        [(4, Check::OkfLegacy)]
    );
}

// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn timestamp_is_reported_on_the_line_of_its_key() {
    for yaml in [
        "timestamp:\n  '2026-01-01T00:00:00Z'\n",
        "timestamp:\n",
        "timestamp: [a]\n",
    ] {
        assert_eq!(
            checks(&document(&format!("type: A\n{yaml}"), "")),
            [(3, Check::OkfLegacy)],
            "{yaml}"
        );
    }
}

fn computation(frontmatter: &str, body: &str) -> String {
    document(&format!("{COMPUTATION_HEAD}{frontmatter}"), body)
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn an_inline_fenced_block_gives_no_finding() {
    assert_eq!(
        checks(&computation(
            "",
            "\n# Computation\n\n```sql\nSELECT 1\n```\n"
        )),
        []
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn a_file_with_no_block_gives_no_finding() {
    assert_eq!(
        checks(&computation(
            "computation: lib/revenue.sql\n",
            "\n# Computation\n\nSee the file.\n"
        )),
        []
    );
    assert_eq!(
        checks(&computation("computation: lib/revenue.sql\n", "")),
        []
    );
}

const QUOTED_BLOCK: &str = "\n# Computation\n\n> ```sql\n> SELECT 1\n> ```\n";

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn a_block_nested_under_the_heading_is_the_computation() {
    assert_eq!(checks(&computation("", QUOTED_BLOCK)), []);
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_block_nested_under_the_heading_conflicts_with_a_file() {
    assert_eq!(
        checks(&computation("computation: x.sql\n", QUOTED_BLOCK)),
        [(9, Check::OkfComputation)]
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn a_nested_block_under_another_heading_does_not_count() {
    assert_eq!(
        checks(&computation(
            "computation: x.sql\n",
            "\n# Computation\n\nSee the file.\n\n# Examples\n\n> ```sql\n> SELECT 1\n> ```\n"
        )),
        []
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn without_a_file_the_body_needs_exactly_one_block() {
    assert_eq!(
        checks(&computation("", "\n# Computation\n\nProse only.\n")),
        [(6, Check::OkfComputation)]
    );
    assert_eq!(
        single(&computation("", "\nNo section.\n")).check,
        Check::OkfComputation
    );
    assert_eq!(
        checks(&computation(
            "",
            "\n# Computation\n\n```\nA\n```\n\nText.\n\n```\nB\n```\n"
        )),
        [(6, Check::OkfComputation)]
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_computation_missing_from_a_file_without_a_body_is_a_finding_on_a_line_of_the_file() {
    let text = computation("", "");
    assert_eq!(checks(&text), [(1, Check::OkfComputation)]);
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn every_computation_section_counts() {
    assert_eq!(
        checks(&computation(
            "",
            "\n# Computation\n\n```\nA\n```\n\n# Computation\n\n```\nB\n```\n"
        )),
        [(6, Check::OkfComputation)]
    );
    assert_eq!(
        checks(&computation(
            "computation: f.sql\n",
            "\n# Computation\n\nSee the file.\n\n# Computation\n\n```\nB\n```\n"
        )),
        [(13, Check::OkfComputation)]
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn a_block_under_another_heading_does_not_count() {
    assert_eq!(
        checks(&computation(
            "",
            "\n# Example\n\n```\nNOT THIS\n```\n\n# Computation\n\n```\nTHIS\n```\n\n# Notes\n\n```\nNOR THIS\n```\n"
        )),
        []
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_file_and_a_block_conflict() {
    assert_eq!(
        checks(&computation(
            "computation: f.sql\n",
            "\n# Computation\n\n```\nSELECT 1\n```\n"
        )),
        [(9, Check::OkfComputation)]
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn runtime_is_required() {
    assert_eq!(
        single(&document(
            "type: Attested Computation\n",
            "\n# Computation\n\n```\nX\n```\n"
        ))
        .check,
        Check::OkfComputation
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn a_required_contract_field_without_a_value_is_a_computation_finding() {
    for value in ["", "~", "null"] {
        let runtime = format!("type: Attested Computation\nruntime: {value}\n");
        let found = single(&document(&runtime, ONE_BLOCK));
        assert_eq!((found.line, found.check), (3, Check::OkfComputation));
        assert!(found.message.contains("`runtime`"), "{}", found.message);
        let parameter =
            format!("parameters:\n  - name: {value}\n    type: {value}\n    required: {value}\n");
        let found = findings(&computation(&parameter, ONE_BLOCK));
        assert_eq!(found.len(), 3, "{found:?}");
        for (finding, (line, key)) in found.iter().zip([
            (5, "`parameters[0].name`"),
            (6, "`parameters[0].type`"),
            (7, "`parameters[0].required`"),
        ]) {
            assert_eq!((finding.line, finding.check), (line, Check::OkfComputation));
            assert!(finding.message.contains(key), "{key}: {}", finding.message);
        }
    }
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn a_computation_that_is_no_path_is_the_one_finding_whatever_the_body_holds() {
    for value in ["", "~", "[f.sql]", "{ file: f.sql }", "''", "' '"] {
        for body in [ONE_BLOCK, "", "\n# Computation\n\nProse only.\n"] {
            let found = single(&computation(&format!("computation: {value}\n"), body));
            assert_eq!(
                (found.line, found.check),
                (4, Check::OkfComputation),
                "{value}"
            );
            assert!(found.message.contains("`computation`"), "{}", found.message);
        }
    }
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn computation_fields_on_another_type_give_no_finding() {
    assert_eq!(
        checks(&document("type: Metric\nruntime: 1\nparameters: x\n", "")),
        []
    );
}

const ONE_BLOCK: &str = "\n# Computation\n\n```\nX\n```\n";

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn a_parameter_with_a_name_a_type_and_a_required_flag_gives_no_finding() {
    assert_eq!(
        checks(&computation(
            "parameters:\n  - { name: year, type: integer, required: false }\n",
            ONE_BLOCK
        )),
        []
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn parameters_that_are_not_a_list_are_a_computation_finding() {
    assert_eq!(
        checks(&computation("parameters: x\n", ONE_BLOCK)),
        [(4, Check::OkfComputation)]
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_parameter_without_a_name_a_type_and_a_required_flag_is_a_computation_finding() {
    assert_eq!(
        checks(&computation(
            "parameters:\n  - { x: 1 }\n  - y\n",
            ONE_BLOCK
        )),
        [
            (5, Check::OkfComputation),
            (5, Check::OkfComputation),
            (5, Check::OkfComputation),
            (6, Check::OkfComputation),
        ]
    );
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn an_executor_or_an_attester_that_is_not_a_mapping_is_a_computation_finding() {
    for yaml in ["executor: x\n", "attester: x\n"] {
        assert_eq!(
            checks(&computation(yaml, ONE_BLOCK)),
            [(4, Check::OkfComputation)],
            "{yaml}"
        );
    }
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_resource_of_an_executor_or_an_attester_that_is_no_url_or_path_is_a_computation_finding() {
    for key in ["executor", "attester"] {
        for value in ["", "~", "[r]", "{ file: r }", "''", "' '"] {
            let yaml = format!("{key}:\n  resource: {value}\n");
            let found = single(&computation(&yaml, ONE_BLOCK));
            assert_eq!(
                (found.line, found.check),
                (5, Check::OkfComputation),
                "{yaml}"
            );
            assert!(
                found.message.contains(&format!("`{key}.resource`")),
                "{}",
                found.message
            );
        }
    }
}

// @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
#[test]
fn an_executor_or_an_attester_that_is_a_mapping_gives_no_finding() {
    for yaml in [
        "executor: { resource: r }\n",
        "executor: {}\n",
        "attester: { other: 1 }\n",
    ] {
        assert_eq!(checks(&computation(yaml, ONE_BLOCK)), [], "{yaml}");
    }
}

// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_list_under_a_citations_heading_is_reported_on_its_first_line() {
    for (body, line) in [
        ("\n# Citations\n\n- https://x\n", 7),
        ("\n# Citations\n\nThe sources:\n\n1. x\n", 9),
    ] {
        assert_eq!(
            checks(&document("type: A\n", body)),
            [(line, Check::OkfLegacy)],
            "{body:?}"
        );
    }
}

// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
#[test]
fn a_list_under_a_lower_citations_heading_is_not_reported() {
    assert_eq!(
        checks(&document("type: A\n", "\n# Other\n\n## Citations\n\n- y\n")),
        []
    );
}

// @ed(457f17e0-a032-4da8-8516-98636fc5b167)
#[test]
fn prose_under_a_citations_heading_is_not_reported() {
    assert_eq!(
        findings(&document(
            "type: A\n",
            "\n# Citations\n\nWe cite with footnotes.\n"
        )),
        []
    );
}

proptest! {
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn parse_never_panics_and_lines_start_at_one(text in any::<String>()) {
        let (_, problems) = parse("a.md", &text);
        prop_assert!(problems.iter().all(|problem| problem.line >= 1));
    }

    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn frontmatter_like_text_never_panics(
        yaml in "[a-z_:{}\\[\\], 0-9'\"\n-]{0,80}",
        body in "[a-z#\\[\\]^:`\n -]{0,80}",
    ) {
        let (_, problems) = parse("a.md", &document(&yaml, &body));
        prop_assert!(problems.iter().all(|problem| problem.line >= 1));
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[test]
fn a_usage_window_names_its_missing_end() {
    for (window, end) in [
        ("{ to: 2026-06-02T00:00:00Z }", "from"),
        ("{ from: 2026-06-01T00:00:00Z }", "to"),
    ] {
        let finding = single(&document(&format!("type: A\nusage_window: {window}\n"), ""));
        assert_eq!(finding.check, Check::OkfSources, "{window}");
        assert_names_path(&finding, &["usage_window", end], window);
    }
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_usage_window_without_both_ends_has_a_finding_for_each() {
    let found = sorted(&document("type: A\nusage_window: { a: 1 }\n", ""));
    assert_eq!(
        located(&found),
        [(3, Check::OkfSources), (3, Check::OkfSources)]
    );
    let mut ends: Vec<(bool, bool)> = found
        .iter()
        .map(|finding| {
            (
                names_path(finding, &["usage_window", "from"]),
                names_path(finding, &["usage_window", "to"]),
            )
        })
        .collect();
    ends.sort_unstable();
    assert_eq!(ends, [(false, true), (true, false)], "{found:?}");
}

// @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
#[test]
fn a_window_whose_ends_are_the_same_instant_has_no_finding() {
    assert_eq!(
        checks(&document(
            "type: A\nusage_window: { from: 2026-06-01T02:00:00+02:00, to: 2026-06-01T00:00:00Z }\n",
            ""
        )),
        []
    );
}
