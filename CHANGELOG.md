# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.0](https://github.com/zipbul/emberdeck/compare/v0.6.2...v0.7.0) - 2026-12-28

### Added

- [**breaking**] add emberdeck new, serve agy and drop the Stop hook ([#59](https://github.com/zipbul/emberdeck/pull/59))

## [0.6.2](https://github.com/zipbul/emberdeck/compare/v0.6.1...v0.6.2) - 2026-12-16

### Fixed

- align B2 diagnostics, finding input names and Parents cycle lines ([#53](https://github.com/zipbul/emberdeck/pull/53))
- frame role instructions and correct reference-title wording ([#52](https://github.com/zipbul/emberdeck/pull/52))

### Other

- split CLI binary into cohesive modules and flatten install results ([#54](https://github.com/zipbul/emberdeck/pull/54))
- *(deps)* bump rust-toolchain from 1.100.0 to 1.100.1 ([#47](https://github.com/zipbul/emberdeck/pull/47))
- *(deps)* bump the cargo group with 4 updates ([#50](https://github.com/zipbul/emberdeck/pull/50))
- eliminate redundant bundle passes and harden file operations ([#51](https://github.com/zipbul/emberdeck/pull/51))
- assert only what the documents specify ([#45](https://github.com/zipbul/emberdeck/pull/45))
- build and test every target, release by hand, settle the reviews ([#44](https://github.com/zipbul/emberdeck/pull/44))
- install emberdeck 0.6.1 in the bundle check ([#39](https://github.com/zipbul/emberdeck/pull/39))

## [0.6.1](https://github.com/zipbul/emberdeck/compare/v0.6.0...v0.6.1) - 2026-12-14

### Fixed

- name the baseline form in the help and the item context in full ([#38](https://github.com/zipbul/emberdeck/pull/38))

### Other

- say two baselines of one snapshot may differ in their base ([#37](https://github.com/zipbul/emberdeck/pull/37))
- install emberdeck 0.6.0 and record the first baseline ([#35](https://github.com/zipbul/emberdeck/pull/35))

## [0.6.0](https://github.com/zipbul/emberdeck/compare/v0.5.1...v0.6.0) - 2026-12-13

### Added

- [**breaking**] confirm a document by its parts and the bundle by baselines ([#34](https://github.com/zipbul/emberdeck/pull/34))
- name the changed parts in status and review on one snapshot ([#32](https://github.com/zipbul/emberdeck/pull/32))

### Other

- list a design review of the whole tool before the trust model changes ([#31](https://github.com/zipbul/emberdeck/pull/31))
- list the review costs of a record format change and of code re-opens ([#30](https://github.com/zipbul/emberdeck/pull/30))
- install emberdeck 0.5.1 in the bundle check ([#28](https://github.com/zipbul/emberdeck/pull/28))

## [0.5.1](https://github.com/zipbul/emberdeck/compare/v0.5.0...v0.5.1) - 2026-12-09

### Fixed

- switch the bundle to emberdeck 0.5.0 and close two status gaps ([#26](https://github.com/zipbul/emberdeck/pull/26))

## [0.5.0](https://github.com/zipbul/emberdeck/compare/v0.4.1...v0.5.0) - 2026-12-09

### Added

- [**breaking**] mark terms and Affects for the item context in format v16 ([#24](https://github.com/zipbul/emberdeck/pull/24))

### Fixed

- list and remove the code records of deleted files ([#23](https://github.com/zipbul/emberdeck/pull/23))

### Other

- list that nothing checks a document's text against the code ([#25](https://github.com/zipbul/emberdeck/pull/25))
- install emberdeck 0.4.1 in the bundle check ([#21](https://github.com/zipbul/emberdeck/pull/21))

## [0.4.1](https://github.com/zipbul/emberdeck/compare/v0.4.0...v0.4.1) - 2026-12-02

### Fixed

- keep no checkout credential and ask on an update ([#20](https://github.com/zipbul/emberdeck/pull/20))

### Other

- check the bundle on each pull request with emberdeck's workflow ([#18](https://github.com/zipbul/emberdeck/pull/18))

## [0.4.0](https://github.com/zipbul/emberdeck/compare/v0.3.3...v0.4.0) - 2026-12-02

### Added

- [**breaking**] name the commands and options exactly ([#15](https://github.com/zipbul/emberdeck/pull/15))

### Other

- name the token as the option names it ([#17](https://github.com/zipbul/emberdeck/pull/17))

## [0.3.3](https://github.com/zipbul/emberdeck/compare/v0.3.2...v0.3.3) - 2026-12-01

### Other

- pass the app's client ID to create-github-app-token ([#13](https://github.com/zipbul/emberdeck/pull/13))

## [0.3.2](https://github.com/zipbul/emberdeck/compare/v0.3.1...v0.3.2) - 2026-11-30

### Other

- run act before a push that changes the CI or build files ([#12](https://github.com/zipbul/emberdeck/pull/12))
- verify the Bun download and stop act-pr on gh failures ([#11](https://github.com/zipbul/emberdeck/pull/11))
- name the open candidates and declare the pass the tests assert ([#10](https://github.com/zipbul/emberdeck/pull/10))
- fix the review findings on CI, release and tooling ([#9](https://github.com/zipbul/emberdeck/pull/9))
- check the workflows with actionlint and run them locally with act ([#8](https://github.com/zipbul/emberdeck/pull/8))
- run just fast on each pull request ([#7](https://github.com/zipbul/emberdeck/pull/7))
- install and run the JavaScript tools with Bun ([#6](https://github.com/zipbul/emberdeck/pull/6))
- ask whether the bundle needs a place for decision records ([#5](https://github.com/zipbul/emberdeck/pull/5))
- merge into main by squash and protect it ([#3](https://github.com/zipbul/emberdeck/pull/3))
- link this repository's files on main
- release from main

## [0.3.1](https://github.com/zipbul/emberdeck/compare/v0.3.0...v0.3.1) - 2026-11-29

### Fixed

- follow the requirements in the code and assert only them in tests

### Other

- test the mutants of each change and the whole package weekly
- specify gate's error output and a link at the bundle path
- keep only the owner's decisions in ENGINEERING.md

## [0.3.0] - 2026-11-27

### Added

- report an installed version that differs from the binary
- add emberdeck uninstall and the enforcement flags
- deliver emberdeck to coding agents and complete code linkage

### Fixed

- find the hook's root where emberdeck is installed

### Other

- release with release-plz and dist
- *(research)* record the Rust asset report and the skill count study
- *(research)* record the CLI naming review and the install direction
- install emberdeck into its own repository
- run each check where its source recommends it
- *(research)* record the research and decisions of phases 3 and 4
- Write emberdeck's own specification as an emberdeck bundle
- Implement phase 2: trust state, status and confirm
- Run only the checks a turn's changes need
- Skip the Stop-hook check when nothing changed since the last pass
- Add research on the development knowledge coding agents need in writing
- Implement the phase 1 validator: OKF v0.2 and format v15 checks
