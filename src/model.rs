use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildTool {
    Maven,
    GradleGroovy,
    GradleKotlin,
}

impl BuildTool {
    pub const ALL: &'static [BuildTool] = &[
        BuildTool::Maven,
        BuildTool::GradleGroovy,
        BuildTool::GradleKotlin,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            BuildTool::Maven => "Maven",
            BuildTool::GradleGroovy => "Gradle - Groovy",
            BuildTool::GradleKotlin => "Gradle - Kotlin",
        }
    }

    pub fn initializr_type(&self) -> &'static str {
        match self {
            BuildTool::Maven => "maven-project",
            BuildTool::GradleGroovy => "gradle-project",
            BuildTool::GradleKotlin => "gradle-project-kotlin",
        }
    }

    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "maven" | "maven-project" | "mvn" => Some(BuildTool::Maven),
            "gradle" | "gradle-groovy" | "gradle-project" => Some(BuildTool::GradleGroovy),
            "gradle-kotlin" | "gradle-kts" | "gradle-project-kotlin" | "kts" => {
                Some(BuildTool::GradleKotlin)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Java,
    Kotlin,
    Groovy,
}

impl Language {
    pub const ALL: &'static [Language] = &[Language::Java, Language::Kotlin, Language::Groovy];

    pub fn label(&self) -> &'static str {
        match self {
            Language::Java => "Java",
            Language::Kotlin => "Kotlin",
            Language::Groovy => "Groovy",
        }
    }

    pub fn initializr_id(&self) -> &'static str {
        match self {
            Language::Java => "java",
            Language::Kotlin => "kotlin",
            Language::Groovy => "groovy",
        }
    }

    pub fn ext(&self) -> &'static str {
        match self {
            Language::Java => "java",
            Language::Kotlin => "kt",
            Language::Groovy => "groovy",
        }
    }

    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "java" => Some(Language::Java),
            "kotlin" | "kt" => Some(Language::Kotlin),
            "groovy" => Some(Language::Groovy),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Packaging {
    Jar,
    War,
}

impl Packaging {
    pub const ALL: &'static [Packaging] = &[Packaging::Jar, Packaging::War];

    pub fn label(&self) -> &'static str {
        match self {
            Packaging::Jar => "Jar",
            Packaging::War => "War",
        }
    }

    pub fn initializr_id(&self) -> &'static str {
        match self {
            Packaging::Jar => "jar",
            Packaging::War => "war",
        }
    }

    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "jar" => Some(Packaging::Jar),
            "war" => Some(Packaging::War),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConfigFormat {
    Properties,
    Yaml,
}

impl ConfigFormat {
    pub const ALL: &'static [ConfigFormat] = &[ConfigFormat::Properties, ConfigFormat::Yaml];

    pub fn label(&self) -> &'static str {
        match self {
            ConfigFormat::Properties => "Properties",
            ConfigFormat::Yaml => "YAML",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GenerationMode {
    /// Try start.spring.io first, fall back to offline engine on network error
    Hybrid,
    /// Always use start.spring.io API
    Online,
    /// Instant local template generation (<1ms, no internet required)
    Offline,
}

impl GenerationMode {
    pub const ALL: &'static [GenerationMode] = &[
        GenerationMode::Hybrid,
        GenerationMode::Offline,
        GenerationMode::Online,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            GenerationMode::Hybrid => "Hybrid (Online + Offline fallback)",
            GenerationMode::Offline => "Offline (Instant <1ms)",
            GenerationMode::Online => "Online (start.spring.io)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub build_tool: BuildTool,
    pub language: Language,
    pub boot_version: String,
    pub group_id: String,
    pub artifact_id: String,
    pub name: String,
    pub description: String,
    pub package_name: String,
    pub packaging: Packaging,
    pub java_version: String,
    pub config_format: ConfigFormat,
    pub dependencies: Vec<String>,
    pub output_dir: PathBuf,
    pub mode: GenerationMode,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            build_tool: BuildTool::Maven,
            language: Language::Java,
            boot_version: "3.4.3".to_string(),
            group_id: "com.example".to_string(),
            artifact_id: "demo".to_string(),
            name: "demo".to_string(),
            description: "Demo project for Spring Boot".to_string(),
            package_name: "com.example.demo".to_string(),
            packaging: Packaging::Jar,
            java_version: "21".to_string(),
            config_format: ConfigFormat::Properties,
            dependencies: vec!["web".to_string()],
            output_dir: PathBuf::from("."),
            mode: GenerationMode::Hybrid,
        }
    }
}

impl ProjectConfig {
    pub fn recompute_package_name(&mut self) {
        let clean_artifact: String = self
            .artifact_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_lowercase();
        let group = self.group_id.trim_end_matches('.');
        if clean_artifact.is_empty() {
            self.package_name = group.to_string();
        } else {
            self.package_name = format!("{group}.{clean_artifact}");
        }
    }

    pub fn application_class_name(&self) -> String {
        let base: String = self
            .name
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|s| !s.is_empty())
            .map(|part| {
                let mut chars = part.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect();
        if base.is_empty() {
            "DemoApplication".to_string()
        } else if base.ends_with("Application") {
            base
        } else {
            format!("{base}Application")
        }
    }

    pub fn target_dir(&self) -> PathBuf {
        self.output_dir.join(&self.artifact_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metadata {
    pub source: String,
    pub boot_versions: Vec<String>,
    pub default_boot_version: String,
    pub java_versions: Vec<String>,
    pub default_java_version: String,
    pub dependencies: Vec<DependencyItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationReport {
    pub target_dir: PathBuf,
    pub used_mode: String,
    pub file_count: usize,
    pub elapsed_ms: u128,
    pub fallback_reason: Option<String>,
}
