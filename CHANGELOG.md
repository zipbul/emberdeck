# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
