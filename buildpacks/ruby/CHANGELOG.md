# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Read the Ruby version from `.ruby-version` when `Gemfile.lock` has none. A series such as `4.0` installs its newest release. ([#346](https://github.com/heroku/buildpacks-ruby/issues/346))

## [13.0.1] - 2026-11-19

### Changed

- Default Ruby version is now 3.4.13 ([#555](https://github.com/heroku/buildpacks-ruby/pull/555))

## [13.0.0] - 2026-10-23

### Changed

- Default Ruby version is now 3.4.12 ([#547](https://github.com/heroku/buildpacks-ruby/pull/547))

## [12.5.0] - 2026-10-16

### Added

- Support for beta Bundler versions such as `4.1.0.beta2`. ([#545](https://github.com/heroku/buildpacks-ruby/pull/545))

### Changed

- Updated libcnb to 0.32.0, which includes OpenTelemetry crate upgrades. ([#542](https://github.com/heroku/buildpacks-ruby/pull/542))
- Switched to the faster `zlib-rs` backend for decompressing Ruby downloads. ([#541](https://github.com/heroku/buildpacks-ruby/pull/541))

## [12.4.2] - 2026-09-28

### Fixed

- No longer warns that the Rubygems cache directory could not be deleted when a cached build installed no new gems and the directory does not exist. ([#534](https://github.com/heroku/buildpacks-ruby/pull/534))

## [12.4.1] - 2026-07-08

### Changed

- Updated libcnb to 0.31.0, which includes OpenTelemetry crate upgrades. ([#517](https://github.com/heroku/buildpacks-ruby/pull/517))

## [12.4.0] - 2026-04-22

### Added

- Added support for Ubuntu 26.04 (and thus Heroku-26 / `heroku/builder:26`).

## [12.3.0] - 2026-03-02

### Changed

- Changed the S3 URLs used for downloads to use AWS' dual-stack (IPv6 compatible) endpoint. ([#483](https://github.com/heroku/buildpacks-ruby/pull/483))

## [12.2.0] - 2025-12-02

### Added

- All filesystem errors from the buildpack now produce additional "debug" output to show possibly related facts about the filesystem [#469](https://github.com/heroku/buildpacks-ruby/pull/469)
- Support two space `BUNDLED WITH` indented `Gemfile.lock` [#470](https://github.com/heroku/buildpacks-ruby/pull/470)

## [12.1.0] - 2025-09-09

### Added

- Set default `export PUMA_PERSISTENT_TIMEOUT=95` to match recommended router 2.0 settings [#454](https://github.com/heroku/buildpacks-ruby/pull/454)

## [12.0.0] - 2025-09-08

### Changed

- Updated requires for Node.js tooling. ([#452](https://github.com/heroku/buildpacks-ruby/pull/452))

## [11.0.0] - 2025-08-06

### Changed

- Default Ruby version is now 3.3.9 ([#444](https://github.com/heroku/buildpacks-ruby/pull/444))

## [10.1.0] - 2025-07-11

### Added

- When Node.js tooling is required, buildplan configuration is added to disable dev dependency pruning. ([#439](https://github.com/heroku/buildpacks-ruby/pull/439))

## [10.0.1] - 2025-06-09

### Fixed

- The `cache` directory that holds downloaded gems is now deleted after `bundle install`. This action reduces the final image size and does not impact future gem installation performance. ([#434](https://github.com/heroku/buildpacks-ruby/pull/434))

## [10.0.0] - 2025-06-02

### Changed

- Removed statsd based metrics collection agent (associated with the `barnes` gem). Fir uses OTel and does not support statsd metrics collection ([#429](https://github.com/heroku/buildpacks-ruby/pull/429))

### Fixed

- Ruby binary downloads now retry before failing a build ([#428](https://github.com/heroku/buildpacks-ruby/pull/428))

## [9.0.0] - 2025-05-19

### Changed

- The `bundle install` command now runs on every deploy, the `HEROKU_SKIP_BUNDLE_DIGEST` environment variable has no effect. ([#425](https://github.com/heroku/buildpacks-ruby/pull/425))
- Default Ruby version is now 3.3.8 ([#426](https://github.com/heroku/buildpacks-ruby/pull/426))

## [8.0.0] - 2025-05-05

### Fixed

- Internal API used for producing buildpack output updated. ([#419](https://github.com/heroku/buildpacks-ruby/pull/419))

### Changed

- Removed support for Ubuntu 20.04 (and thus Heroku-20 / `heroku/builder:20`). ([#422](https://github.com/heroku/buildpacks-ruby/pull/422))

## [7.0.1] - 2025-04-09

### Added

- Introduce tracing observability for buildpack diagnostics and usage. ([#412](https://github.com/heroku/buildpacks-ruby/pull/412))

### Changed

- Updated libcnb to 0.28.1, which includes tracing improvements/fixes. ([#416](https://github.com/heroku/buildpacks-ruby/pull/416))

## [7.0.0] - 2025-03-19

### Changed

- Default Ruby version is now 3.3.7 and default bundler version is now 2.5.23 ([#408](https://github.com/heroku/buildpacks-ruby/pull/408))

### Fixed

- The `docker run` command no longer requires an entrypoint when using default processes provided by `heroku/ruby` directly (and not the `heroku/procfile` buildpack) ([#404](https://github.com/heroku/buildpacks-ruby/pull/404))

## [6.0.0] - 2025-03-12

### Changed

- Gem install behavior and configuration ([#402](https://github.com/heroku/buildpacks-ruby/pull/402))
  - Gem install path is now configured with `GEM_HOME` and `GEM_PATH` instead of `BUNDLE_PATH`.
  - Cleaning gems is now accomplished via running `bundle clean --force`. Previously it was accomplished by setting `BUNDLE_CLEAN=1`.
  - The `BUNDLE_DEPLOYMENT=1` environment variable is changed to `BUNDLE_FROZEN=1`.
  - The `BUNDLE_BIN` environment variable is no longer set.

## [5.1.0] - 2025-02-28

### Changed

- Enabled `libcnb`'s `trace` feature. ([#398](https://github.com/heroku/buildpacks-ruby/pull/398))

## [5.0.1] - 2025-01-13

### Fixed

- Executables from the applications `bin` directory will be placed on the path before dependencies installed via bundler ([#383](https://github.com/heroku/buildpacks-ruby/pull/383))
- Binaries from user installed gems will be placed on the path before binaries that ship with Ruby ([#383](https://github.com/heroku/buildpacks-ruby/pull/383))

## [5.0.0] - 2024-12-17

### Changed

- Default Ruby version is now 3.2.6 ([#374](https://github.com/heroku/buildpacks-ruby/pull/374))
- Default Bundler version is now 2.5.6 ([#374](https://github.com/heroku/buildpacks-ruby/pull/374))

## [4.0.2] - 2024-12-16

### Fixed

- Ruby pre-release verssions like `3.4.0.rc1` now work as expected. ([#372](https://github.com/heroku/buildpacks-ruby/pull/372))
- Layer metadata deserialization to Rust structs is now using `#[serde(deny_unknown_fields)]` this prevents the accidental scenario where metadata containing a superset of fields could accidentally be deserialized to the wrong struct. It's unlikely this is currently happening with the current buildpack, but it's a possibly-observable difference so it's being listed ([#371](https://github.com/heroku/buildpacks-ruby/pull/371))

## [4.0.1] - 2024-12-11

### Fixed

- A bug introduced in 4.0.0 would result in incorrectly skipping running `bundle install` when the `Gemfile` or `Gemfile.lock` or environment variables had changed. The bug is now fixed. ([#364](https://github.com/heroku/buildpacks-ruby/pull/364))

## [4.0.0] - 2024-11-27

### Changed

- Default process types defined by the Ruby buildpack now use IPv6 host `::` which is equivalent of IPv4 host `0.0.0.0`. This will only affect applications that do not define a `web` process type via the `Procfile` and [Procfile Cloud Native Buildpack](https://github.com/heroku/buildpacks-procfile). Those applications must make sure to update their configuration to bind to an IPv6 host. ([#354](https://github.com/heroku/buildpacks-ruby/pull/354))

### Added

- The buildpack now warns the user when environmental variables used in running the default process are not defined. ([#307](https://github.com/heroku/buildpacks-ruby/pull/307))

## [3.0.0] - 2024-05-17

### Changed

- The buildpack now implements Buildpack API 0.10 instead of 0.9, and so requires `lifecycle` 0.17.x or newer. ([#283](https://github.com/heroku/buildpacks-ruby/pull/283))

### Added

- Added support for Ubuntu 24.04 (and thus Heroku-24 / `heroku/builder:24`). ([#284](https://github.com/heroku/buildpacks-ruby/pull/284))

## [2.1.3] - 2024-03-18

### Changed

- The `fun_run` commons library was moved to it's own crate ([#232](https://github.com/heroku/buildpacks-ruby/pull/232))

### Added

- Raise a helpful error when a file cannot be accessed at the time of buildpack detection ([#243](https://github.com/heroku/buildpacks-ruby/pull/243))

## [2.1.2] - 2023-10-31

### Fixed

- Update build logging style (https://github.com/heroku/buildpacks-ruby/pull/198)

## [2.1.1] - 2023-10-24

### Fixed

- Updated buildpack display name, description and keywords. ([#223](https://github.com/heroku/buildpack-ruby/pull/223))

## [2.1.0] - 2023-09-26

### Added

- Introduce heroku build metrics support (https://github.com/heroku/buildpacks-ruby/pull/172)
- Changelog moved to be per-crate rather than for the whole project (https://github.com/heroku/buildpacks-ruby/pull/154)

## [2.0.1] - 2023-07-25

- Commons: Introduce `build_output` module (https://github.com/heroku/buildpacks-ruby/pull/155)
- Commons: Remove `gem_list`, `rake_status`, `rake_task_detect` modules (https://github.com/heroku/buildpacks-ruby/pull/155)
- Commons: `EnvCommand` removed, replaced with `fun_run` (https://github.com/heroku/buildpacks-ruby/pull/139)

## [2.0.0] - 2023-01-31

- Initial version of Ruby buildpack in Rust (https://github.com/heroku/buildpacks-ruby/pull/93)
- Version 2.0.0 for the first release is not a typo. There was an issue in pack where a builder with the same name and version number would reuse artifacts left on image from [prior runs which caused issues](https://github.com/buildpacks/pack/issues/1322#issuecomment-1038241038). There were prior releases of `heroku/ruby` CNB from different sources that triggered this problem. To ensure no one would encounter that issue we developed and released using a version we know has not been used before. Version 2.0 was the first major version without a prior release of `heroku/ruby` CNB from any source.

[unreleased]: https://github.com/heroku/buildpacks-ruby/compare/v13.0.1...HEAD
[13.0.1]: https://github.com/heroku/buildpacks-ruby/compare/v13.0.0...v13.0.1
[13.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v12.5.0...v13.0.0
[12.5.0]: https://github.com/heroku/buildpacks-ruby/compare/v12.4.2...v12.5.0
[12.4.2]: https://github.com/heroku/buildpacks-ruby/compare/v12.4.1...v12.4.2
[12.4.1]: https://github.com/heroku/buildpacks-ruby/compare/v12.4.0...v12.4.1
[12.4.0]: https://github.com/heroku/buildpacks-ruby/compare/v12.3.0...v12.4.0
[12.3.0]: https://github.com/heroku/buildpacks-ruby/compare/v12.2.0...v12.3.0
[12.2.0]: https://github.com/heroku/buildpacks-ruby/compare/v12.1.0...v12.2.0
[12.1.0]: https://github.com/heroku/buildpacks-ruby/compare/v12.0.0...v12.1.0
[12.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v11.0.0...v12.0.0
[11.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v10.1.0...v11.0.0
[10.1.0]: https://github.com/heroku/buildpacks-ruby/compare/v10.0.1...v10.1.0
[10.0.1]: https://github.com/heroku/buildpacks-ruby/compare/v10.0.0...v10.0.1
[10.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v9.0.0...v10.0.0
[9.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v8.0.0...v9.0.0
[8.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v7.0.1...v8.0.0
[7.0.1]: https://github.com/heroku/buildpacks-ruby/compare/v7.0.0...v7.0.1
[7.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v6.0.0...v7.0.0
[6.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v5.1.0...v6.0.0
[5.1.0]: https://github.com/heroku/buildpacks-ruby/compare/v5.0.1...v5.1.0
[5.0.1]: https://github.com/heroku/buildpacks-ruby/compare/v5.0.0...v5.0.1
[5.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v4.0.2...v5.0.0
[4.0.2]: https://github.com/heroku/buildpacks-ruby/compare/v4.0.1...v4.0.2
[4.0.1]: https://github.com/heroku/buildpacks-ruby/compare/v4.0.0...v4.0.1
[4.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v3.0.0...v4.0.0
[3.0.0]: https://github.com/heroku/buildpacks-ruby/compare/v2.1.3...v3.0.0
[2.1.3]: https://github.com/heroku/buildpacks-ruby/compare/v2.1.2...v2.1.3
[2.1.2]: https://github.com/heroku/buildpacks-ruby/compare/v2.1.1...v2.1.2
[2.1.1]: https://github.com/heroku/buildpacks-ruby/compare/v2.1.0...v2.1.1
[2.1.0]: https://github.com/heroku/buildpacks-ruby/compare/v2.0.1...v2.1.0
[2.0.1]: https://github.com/heroku/buildpacks-ruby/releases/tag/v2.0.1
