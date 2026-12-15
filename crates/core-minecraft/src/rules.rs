use std::collections::HashMap;

use crate::version::Rule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsName {
    Windows,
    MacOs,
    Linux,
}

impl OsName {
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }

    pub fn as_mojang(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::MacOs => "osx",
            Self::Linux => "linux",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsArch {
    X86,
    X86_64,
    Arm64,
}

impl OsArch {
    pub fn current() -> Self {
        match std::env::consts::ARCH {
            "x86" => Self::X86,
            "aarch64" => Self::Arm64,
            _ => Self::X86_64,
        }
    }

    pub fn as_mojang(self) -> &'static str {
        match self {
            Self::X86 => "x86",
            Self::X86_64 => "x86_64",
            Self::Arm64 => "arm64",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RuleContext {
    pub os: OsName,
    pub arch: OsArch,
    pub features: HashMap<String, bool>,
}

impl RuleContext {
    pub fn current() -> Self {
        Self {
            os: OsName::current(),
            arch: OsArch::current(),
            features: HashMap::new(),
        }
    }

    pub fn windows() -> Self {
        Self {
            os: OsName::Windows,
            arch: OsArch::X86_64,
            features: HashMap::new(),
        }
    }

    pub fn with_feature(mut self, key: &str, value: bool) -> Self {
        self.features.insert(key.to_string(), value);
        self
    }
}

pub fn rules_allow(rules: &[Rule], context: &RuleContext) -> bool {
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for rule in rules {
        if rule_matches(rule, context) {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

fn rule_matches(rule: &Rule, context: &RuleContext) -> bool {
    if let Some(os) = &rule.os {
        if let Some(name) = &os.name {
            if name != context.os.as_mojang() {
                return false;
            }
        }
        if let Some(arch) = &os.arch {
            if arch != context.arch.as_mojang() {
                return false;
            }
        }
        // os.version is a regex used by a few old macOS rules. The launcher
        // targets Windows; ignoring it keeps the common rules correct.
    }
    if let Some(features) = &rule.features {
        for (key, expected) in features {
            if context.features.get(key).copied().unwrap_or(false) != *expected {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(action: &str, os: Option<&str>, arch: Option<&str>) -> Rule {
        Rule {
            action: action.to_string(),
            os: os.map(|name| crate::version::OsRule {
                name: Some(name.to_string()),
                arch: arch.map(str::to_string),
                version: None,
            }),
            features: None,
        }
    }

    #[test]
    fn empty_rules_allow_everything() {
        assert!(rules_allow(&[], &RuleContext::windows()));
    }

    #[test]
    fn windows_only_library_is_excluded_on_linux() {
        let rules = vec![rule("allow", Some("windows"), None)];
        assert!(rules_allow(&rules, &RuleContext::windows()));
        let linux = RuleContext {
            os: OsName::Linux,
            arch: OsArch::X86_64,
            features: HashMap::new(),
        };
        assert!(!rules_allow(&rules, &linux));
    }

    #[test]
    fn disallow_rule_wins_after_allow() {
        let rules = vec![
            rule("allow", None, None),
            rule("disallow", Some("windows"), None),
        ];
        assert!(!rules_allow(&rules, &RuleContext::windows()));
    }

    #[test]
    fn feature_rules_need_the_feature() {
        let rules = vec![Rule {
            action: "allow".to_string(),
            os: None,
            features: Some(HashMap::from([("is_demo_user".to_string(), true)])),
        }];
        assert!(!rules_allow(&rules, &RuleContext::windows()));
        assert!(rules_allow(
            &rules,
            &RuleContext::windows().with_feature("is_demo_user", true)
        ));
    }
}
