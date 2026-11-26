use commons::gemfile_lock::{ResolvedRubyVersion, RubyVersion};
use regex::Regex;
use std::fmt::Display;

// Update these together with each Ruby release, a `X.Y` request in `.ruby-version` resolves to them.
pub(crate) const LATEST_RUBY_3_3: &str = "3.3.14";
pub(crate) const LATEST_RUBY_3_4: &str = "3.4.13";
pub(crate) const LATEST_RUBY_4_0: &str = "4.0.10";
const LATEST_RUBIES: [&str; 3] = [LATEST_RUBY_3_3, LATEST_RUBY_3_4, LATEST_RUBY_4_0];

/// A Ruby version as written in `.ruby-version`, either exact (`3.4.13`) or a series (`3.4`).
#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) enum RequestedRubyVersion {
    Exact(String),
    Series { major: u16, minor: u16 },
}

impl RequestedRubyVersion {
    fn is_satisfied_by(&self, version: &str) -> bool {
        match self {
            Self::Exact(exact) => version == exact,
            Self::Series { major, minor } => version.starts_with(&format!("{major}.{minor}.")),
        }
    }

    fn resolve(&self) -> Result<ResolvedRubyVersion, RubyVersionFileError> {
        match self {
            Self::Exact(exact) => Ok(ResolvedRubyVersion(exact.clone())),
            Self::Series { major, minor } => LATEST_RUBIES
                .iter()
                .find(|latest| self.is_satisfied_by(latest))
                .map(|latest| ResolvedRubyVersion((*latest).to_string()))
                .ok_or(RubyVersionFileError::UnsupportedSeries {
                    major: *major,
                    minor: *minor,
                }),
        }
    }
}

impl Display for RequestedRubyVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Exact(exact) => f.write_str(exact),
            Self::Series { major, minor } => write!(f, "{major}.{minor}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RubyVersionOrigin {
    GemfileLock,
    RubyVersionFile,
    Default,
}

impl Display for RubyVersionOrigin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::GemfileLock => "Gemfile.lock",
            Self::RubyVersionFile => ".ruby-version",
            Self::Default => "default",
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SelectedRubyVersion {
    pub(crate) version: ResolvedRubyVersion,
    pub(crate) origin: RubyVersionOrigin,
    /// A `.ruby-version` request that the version from `Gemfile.lock` does not satisfy.
    pub(crate) ignored_request: Option<RequestedRubyVersion>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RubyVersionFileError {
    NoVersion,
    MultipleVersions(Vec<String>),
    InvalidVersion(String),
    UnsupportedSeries { major: u16, minor: u16 },
}

/// The `X.Y` series that a `.ruby-version` can request, i.e. `3.3, 3.4, 4.0`
pub(crate) fn supported_series() -> String {
    LATEST_RUBIES
        .iter()
        .filter_map(|latest| latest.rsplit_once('.').map(|(series, _)| series))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Chooses the Ruby version to install: `Gemfile.lock` first, then `.ruby-version`, then the default.
pub(crate) fn select(
    lockfile: &RubyVersion,
    ruby_version_file: Option<&str>,
    default: &str,
) -> Result<SelectedRubyVersion, RubyVersionFileError> {
    match (lockfile, ruby_version_file) {
        (RubyVersion::Explicit(locked), contents) => Ok(SelectedRubyVersion {
            version: ResolvedRubyVersion(locked.clone()),
            origin: RubyVersionOrigin::GemfileLock,
            ignored_request: contents
                .and_then(|contents| parse(contents).ok())
                .filter(|requested| !requested.is_satisfied_by(locked)),
        }),
        (RubyVersion::Default, Some(contents)) => Ok(SelectedRubyVersion {
            version: parse(contents)?.resolve()?,
            origin: RubyVersionOrigin::RubyVersionFile,
            ignored_request: None,
        }),
        (RubyVersion::Default, None) => Ok(SelectedRubyVersion {
            version: ResolvedRubyVersion(default.to_string()),
            origin: RubyVersionOrigin::Default,
            ignored_request: None,
        }),
    }
}

/// Parses `.ruby-version` in the formats that rbenv, chruby, mise and rv share: `3.4.13`,
/// `ruby-3.4.13`, `3.4`, `3.4.0-preview2`, and an rvm `@gemset` suffix. Blank lines and `#` comments
/// are ignored.
pub(crate) fn parse(contents: &str) -> Result<RequestedRubyVersion, RubyVersionFileError> {
    let lines = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect::<Vec<_>>();

    match lines.as_slice() {
        [] => Err(RubyVersionFileError::NoVersion),
        [line] => parse_version(line),
        _ => Err(RubyVersionFileError::MultipleVersions(
            lines.iter().map(ToString::to_string).collect(),
        )),
    }
}

fn parse_version(line: &str) -> Result<RequestedRubyVersion, RubyVersionFileError> {
    let version_re =
        Regex::new(r"^(\d+)\.(\d+)(?:\.(\d+)(?:[.-]([0-9A-Za-z]+))?)?$").expect("Clippy checked");
    let without_prefix = line.strip_prefix("ruby-").unwrap_or(line);
    let version = without_prefix
        .split_once('@')
        .map_or(without_prefix, |(version, _gemset)| version);

    let invalid = || RubyVersionFileError::InvalidVersion(line.to_string());
    let captures = version_re.captures(version).ok_or_else(invalid)?;
    let major = &captures[1];
    let minor = &captures[2];

    match (captures.get(3), captures.get(4)) {
        (None, _) => Ok(RequestedRubyVersion::Series {
            major: major.parse().map_err(|_| invalid())?,
            minor: minor.parse().map_err(|_| invalid())?,
        }),
        (Some(patch), None) => Ok(RequestedRubyVersion::Exact(format!(
            "{major}.{minor}.{}",
            patch.as_str()
        ))),
        // Gemfile.lock and the Ruby binaries spell pre-releases with a dot, i.e. `3.4.0.preview2`
        (Some(patch), Some(prerelease)) => Ok(RequestedRubyVersion::Exact(format!(
            "{major}.{minor}.{}.{}",
            patch.as_str(),
            prerelease.as_str()
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(major: u16, minor: u16) -> RequestedRubyVersion {
        RequestedRubyVersion::Series { major, minor }
    }

    fn exact(version: &str) -> RequestedRubyVersion {
        RequestedRubyVersion::Exact(version.to_string())
    }

    #[test]
    fn parses_a_series() {
        assert_eq!(parse("4.0\n"), Ok(series(4, 0)));
    }

    #[test]
    fn parses_an_exact_version() {
        assert_eq!(parse("3.4.13\n"), Ok(exact("3.4.13")));
    }

    #[test]
    fn parses_the_ruby_prefix() {
        assert_eq!(parse("ruby-3.4.13"), Ok(exact("3.4.13")));
        assert_eq!(parse("ruby-4.0"), Ok(series(4, 0)));
    }

    #[test]
    fn parses_an_rvm_gemset_suffix() {
        assert_eq!(parse("ruby-3.4.13@my-app"), Ok(exact("3.4.13")));
    }

    #[test]
    fn parses_prereleases_into_the_gemfile_lock_spelling() {
        assert_eq!(parse("3.4.0-preview2"), Ok(exact("3.4.0.preview2")));
        assert_eq!(parse("3.4.0.rc1"), Ok(exact("3.4.0.rc1")));
    }

    #[test]
    fn ignores_whitespace_blank_lines_and_comments() {
        assert_eq!(parse("# pinned by rv\n\n  4.0  \n\n"), Ok(series(4, 0)));
    }

    #[test]
    fn rejects_an_empty_file() {
        assert_eq!(parse("\n# nothing\n"), Err(RubyVersionFileError::NoVersion));
    }

    #[test]
    fn rejects_multiple_versions() {
        assert_eq!(
            parse("3.4.13\n4.0.10\n"),
            Err(RubyVersionFileError::MultipleVersions(vec![
                "3.4.13".to_string(),
                "4.0.10".to_string()
            ]))
        );
    }

    #[test]
    fn rejects_what_it_cannot_install() {
        for contents in [
            "4",
            "~> 4.0",
            ">= 3.4",
            "jruby-9.4.8.0",
            "truffleruby-24.1",
            "latest",
        ] {
            assert_eq!(
                parse(contents),
                Err(RubyVersionFileError::InvalidVersion(contents.to_string())),
                "{contents}"
            );
        }
    }

    #[test]
    fn gemfile_lock_wins_over_ruby_version_file() {
        assert_eq!(
            select(
                &RubyVersion::Explicit("4.0.9".to_string()),
                Some("4.0"),
                "3.4.13"
            ),
            Ok(SelectedRubyVersion {
                version: ResolvedRubyVersion("4.0.9".to_string()),
                origin: RubyVersionOrigin::GemfileLock,
                ignored_request: None,
            })
        );
    }

    #[test]
    fn reports_a_ruby_version_file_that_gemfile_lock_does_not_satisfy() {
        assert_eq!(
            select(
                &RubyVersion::Explicit("3.4.13".to_string()),
                Some("4.0"),
                "3.4.13"
            ),
            Ok(SelectedRubyVersion {
                version: ResolvedRubyVersion("3.4.13".to_string()),
                origin: RubyVersionOrigin::GemfileLock,
                ignored_request: Some(series(4, 0)),
            })
        );
    }

    #[test]
    fn does_not_fail_on_an_invalid_ruby_version_file_when_gemfile_lock_decides() {
        assert_eq!(
            select(
                &RubyVersion::Explicit("3.1.4-jruby-9.4.8.0".to_string()),
                Some("jruby-9.4.8.0"),
                "3.4.13"
            ),
            Ok(SelectedRubyVersion {
                version: ResolvedRubyVersion("3.1.4-jruby-9.4.8.0".to_string()),
                origin: RubyVersionOrigin::GemfileLock,
                ignored_request: None,
            })
        );
    }

    #[test]
    fn resolves_a_series_to_its_latest_release() {
        assert_eq!(
            select(&RubyVersion::Default, Some("4.0"), "3.4.13"),
            Ok(SelectedRubyVersion {
                version: ResolvedRubyVersion(LATEST_RUBY_4_0.to_string()),
                origin: RubyVersionOrigin::RubyVersionFile,
                ignored_request: None,
            })
        );
    }

    #[test]
    fn installs_an_exact_version_as_written() {
        assert_eq!(
            select(&RubyVersion::Default, Some("3.2.2"), "3.4.13"),
            Ok(SelectedRubyVersion {
                version: ResolvedRubyVersion("3.2.2".to_string()),
                origin: RubyVersionOrigin::RubyVersionFile,
                ignored_request: None,
            })
        );
    }

    #[test]
    fn rejects_a_series_without_a_known_latest_release() {
        assert_eq!(
            select(&RubyVersion::Default, Some("3.2"), "3.4.13"),
            Err(RubyVersionFileError::UnsupportedSeries { major: 3, minor: 2 })
        );
    }

    #[test]
    fn fails_on_an_invalid_ruby_version_file_when_it_decides() {
        assert_eq!(
            select(&RubyVersion::Default, Some("~> 4.0"), "3.4.13"),
            Err(RubyVersionFileError::InvalidVersion("~> 4.0".to_string()))
        );
    }

    #[test]
    fn falls_back_to_the_default_without_any_request() {
        assert_eq!(
            select(&RubyVersion::Default, None, "3.4.13"),
            Ok(SelectedRubyVersion {
                version: ResolvedRubyVersion("3.4.13".to_string()),
                origin: RubyVersionOrigin::Default,
                ignored_request: None,
            })
        );
    }

    #[test]
    fn supported_series_lists_the_series_of_each_latest_release() {
        assert_eq!(supported_series(), "3.3, 3.4, 4.0");
    }
}
