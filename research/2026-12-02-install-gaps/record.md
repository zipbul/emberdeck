# Install: the workflow's credential and the question on an update, the owner's direction of 2026-12-02

## Direction

After `emberdeck install --enforcement` wrote this repository's workflow, two gaps were named. The owner, 2026-12-02:
"어 진짜 구멍이 맞는지부터 최고의 정확한 근본해결안으로", and on the reviewed plan: "해 정확하게". The plan was reviewed by
Codex and Opus (two rounds each).

## Findings

1. The workflow `install` writes checks out with actions/checkout (v7.0.1, commit
   3d3c42e5aac5ba805825da76410c181273ba90b1) without `with:`. Its action.yml: `persist-credentials`, "Whether to
   configure the token or SSH key with the local git config", `default: true`. Its README: "The auth token is persisted
   in the local git config. This enables your scripts to run authenticated git commands. The token is removed during
   post-job cleanup. Set `persist-credentials: false` to opt-out." zizmor's artipacked audit
   (https://docs.zizmor.sh/audits/): "Unless needed for `git` operations, [actions/checkout] should be used with
   `persist-credentials: false`." No step of the job runs an authenticated git command (curl, sha256sum, tar,
   `emberdeck check --strict`). Severity low: the token has `contents: read`, ends with the job, and no artifact is
   uploaded.
2. On an update, released 0.4.0 lists the settings not present in `not_applied` and tells the agent nothing more, after
   a setting removed by hand, after the workflow was left out for want of a release, and after a refusal. Extension 4a
   of "Update emberdeck after an upgrade" has the agent ask the person and run `--enforcement` on yes, but no output,
   block or skill delivers that step. Severity medium: the consent step for a missing setting is lost.

## Decisions

1. The workflow's checkout keeps no credential: `persist-credentials: false`.
2. On an update, where a setting that `--enforcement` would add now is not present (the workflow excepted while no
   release of the running version exists), the settings line carries `ask`: "Ask the user whether to add the settings
   not applied; on yes run again with `--enforcement`; on no, or when no user can answer, leave them as they are". It
   is carried whether the settings are `kept` or `none`, as extension 4a asks in both; `none` cannot tell a refusal
   from settings removed by hand, and no manifest is kept, so a setting the person removed or refused is asked about
   again at each update. `--no-enforcement` is not named: it removes the settings present.
