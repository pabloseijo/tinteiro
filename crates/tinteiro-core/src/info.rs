use serde::Serialize;
use ts_rs::TS;

/// Application metadata shown by the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

impl AppInfo {
    pub fn current() -> Self {
        Self {
            name: "Tinteiro".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_workspace_version() {
        let info = AppInfo::current();
        assert_eq!(info.name, "Tinteiro");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    }
}
