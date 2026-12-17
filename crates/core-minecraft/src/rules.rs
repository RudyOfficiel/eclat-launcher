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

/// Détecte un jeton d'architecture 32 bits « x86 » sans confondre « x86_64 ».
fn contains_x86_32(value: &str) -> bool {
    let mut index = 0;
    while let Some(offset) = value[index..].find("x86") {
        let start = index + offset;
        let after = start + 3;
        let is_64 = value[after..].starts_with("_64") || value[after..].starts_with("-64");
        if !is_64 {
            return true;
        }
        index = after;
    }
    false
}

/// Indique si une cible native (classifieur Maven ou nom de bibliothèque)
/// correspond à l'architecture demandée.
///
/// `natives-windows` sans suffixe désigne la build 64 bits par défaut. Les
/// cibles `-arm64` et `-x86` ne sont retenues que sur l'architecture
/// correspondante, pour ne jamais mélanger des DLL de plusieurs architectures
/// dans le même dossier de natives.
pub fn native_target_matches_arch(target: &str, arch: OsArch) -> bool {
    let lower = target.to_ascii_lowercase();
    if lower.contains("arm64") || lower.contains("aarch64") {
        return arch == OsArch::Arm64;
    }
    if contains_x86_32(&lower) || lower.contains("i386") || lower.contains("i686") {
        return arch == OsArch::X86;
    }
    if lower.contains("x86_64") || lower.contains("amd64") || lower.contains("x64") {
        return arch == OsArch::X86_64;
    }
    if lower.contains("natives-") || lower.starts_with("natives") {
        return arch == OsArch::X86_64;
    }
    true
}

/// Vérifie qu'un classifieur natif correspond à l'OS et à l'architecture
/// courants (par exemple `natives-windows-arm64` est refusé sur Windows x64).
pub fn native_classifier_matches(classifier: &str, context: &RuleContext) -> bool {
    let lower = classifier.to_ascii_lowercase();
    let os_matches = if lower.contains("windows") {
        context.os == OsName::Windows
    } else if lower.contains("macos") || lower.contains("osx") {
        context.os == OsName::MacOs
    } else if lower.contains("linux") {
        context.os == OsName::Linux
    } else {
        true
    };
    os_matches && native_target_matches_arch(&lower, context.arch)
}

/// Vérifie le classifieur natif éventuellement présent dans le nom Maven
/// d'une bibliothèque (`group:artefact:version:natives-windows-arm64`).
/// Les bibliothèques sans classifieur natif restent toujours autorisées.
pub fn native_library_name_matches(name: &str, context: &RuleContext) -> bool {
    let Some(classifier) = crate::maven::parse_maven_name(name).and_then(|coordinate| coordinate.classifier) else {
        return true;
    };
    if !crate::maven::is_native_classifier(Some(&classifier)) {
        return true;
    }
    native_classifier_matches(&classifier, context)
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
    fn filters_native_targets_by_architecture() {
        assert!(native_target_matches_arch("natives-windows", OsArch::X86_64));
        assert!(!native_target_matches_arch("natives-windows", OsArch::Arm64));
        assert!(!native_target_matches_arch("natives-windows", OsArch::X86));
        assert!(native_target_matches_arch("natives-windows-arm64", OsArch::Arm64));
        assert!(!native_target_matches_arch("natives-windows-arm64", OsArch::X86_64));
        assert!(native_target_matches_arch("natives-windows-x86", OsArch::X86));
        assert!(!native_target_matches_arch("natives-windows-x86", OsArch::X86_64));
        assert!(native_target_matches_arch("natives-windows-x86_64", OsArch::X86_64));
        assert!(!native_target_matches_arch("natives-windows-x86_64", OsArch::X86));
        assert!(native_target_matches_arch("natives-linux", OsArch::X86_64));
        assert!(!native_target_matches_arch("natives-macos-arm64", OsArch::X86_64));
        // Un libellé sans marqueur natif n'est pas filtré par cette fonction.
        assert!(native_target_matches_arch("sources", OsArch::X86));
    }

    #[test]
    fn native_classifier_checks_os_and_arch() {
        let windows_x64 = RuleContext::windows();
        assert!(native_classifier_matches("natives-windows", &windows_x64));
        assert!(!native_classifier_matches("natives-windows-arm64", &windows_x64));
        assert!(!native_classifier_matches("natives-windows-x86", &windows_x64));
        assert!(!native_classifier_matches("natives-linux", &windows_x64));
        let windows_arm = RuleContext {
            os: OsName::Windows,
            arch: OsArch::Arm64,
            features: HashMap::new(),
        };
        assert!(native_classifier_matches("natives-windows-arm64", &windows_arm));
        assert!(!native_classifier_matches("natives-windows", &windows_arm));
        let linux = RuleContext {
            os: OsName::Linux,
            arch: OsArch::X86_64,
            features: HashMap::new(),
        };
        assert!(native_classifier_matches("natives-linux", &linux));
        assert!(!native_classifier_matches("natives-windows", &linux));
    }

    #[test]
    fn native_library_names_are_filtered_by_classifier() {
        let windows_x64 = RuleContext::windows();
        assert!(native_library_name_matches(
            "org.lwjgl:lwjgl:3.4.3-mojang:natives-windows",
            &windows_x64
        ));
        assert!(!native_library_name_matches(
            "org.lwjgl:lwjgl:3.4.3-mojang:natives-windows-arm64",
            &windows_x64
        ));
        assert!(!native_library_name_matches(
            "org.lwjgl:lwjgl:3.4.3-mojang:natives-windows-x86",
            &windows_x64
        ));
        assert!(native_library_name_matches(
            "org.lwjgl:lwjgl:3.4.3-mojang",
            &windows_x64
        ));
        assert!(native_library_name_matches(
            "com.example:lib:1.0:sources",
            &windows_x64
        ));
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
