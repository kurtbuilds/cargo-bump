use anyhow::{anyhow, Result};
use semver::Version;

#[derive(Debug, Clone, Copy)]
pub enum BumpLevel {
    Patch,
    Minor,
    Major,
}

pub fn parse_version(s: &str) -> Result<Version> {
    Version::parse(s).map_err(|e| anyhow!("Invalid version '{}': {}", s, e))
}

pub fn bump_version(version: &Version, level: BumpLevel) -> Version {
    let mut v = version.clone();
    match level {
        BumpLevel::Patch => {
            v.patch += 1;
        }
        BumpLevel::Minor => {
            v.minor += 1;
            v.patch = 0;
        }
        BumpLevel::Major => {
            v.major += 1;
            v.minor = 0;
            v.patch = 0;
        }
    }
    v.pre = semver::Prerelease::EMPTY;
    v.build = semver::BuildMetadata::EMPTY;
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bump_patch() {
        let v = Version::parse("1.2.3").unwrap();
        let bumped = bump_version(&v, BumpLevel::Patch);
        assert_eq!(bumped.to_string(), "1.2.4");
    }

    #[test]
    fn test_bump_minor() {
        let v = Version::parse("1.2.3").unwrap();
        let bumped = bump_version(&v, BumpLevel::Minor);
        assert_eq!(bumped.to_string(), "1.3.0");
    }

    #[test]
    fn test_bump_major() {
        let v = Version::parse("1.2.3").unwrap();
        let bumped = bump_version(&v, BumpLevel::Major);
        assert_eq!(bumped.to_string(), "2.0.0");
    }

    #[test]
    fn test_bump_clears_prerelease() {
        let v = Version::parse("1.2.3-alpha.1").unwrap();
        let bumped = bump_version(&v, BumpLevel::Patch);
        assert_eq!(bumped.to_string(), "1.2.4");
    }
}
