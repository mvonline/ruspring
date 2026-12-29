use crate::generator;
use crate::metadata;
use crate::model::{
    BuildTool, ConfigFormat, GenerationMode, Language, Packaging, ProjectConfig,
};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "ruspring",
    version,
    about = "Blazing-fast Spring Boot project generator (CLI, TUI, Web UI & Desktop GUI)",
    long_about = "ruspring generates Spring Boot projects in milliseconds using a hybrid engine:\n  - Online: start.spring.io API\n  - Offline: instant built-in template engine (<1ms)\n\nRun with no arguments to launch the interactive TUI."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Generate a Spring Boot project directly from CLI flags
    #[command(alias = "init")]
    New(NewArgs),
    /// Launch the interactive Terminal UI (default when no subcommand is given)
    Tui,
    /// Launch the embedded local Web UI (start.spring.io clone in your browser)
    Web {
        /// Port to bind on 127.0.0.1
        #[arg(short, long, default_value_t = 8080)]
        port: u16,
        /// Do not automatically open the browser
        #[arg(long)]
        no_open: bool,
    },
    /// Launch the native Desktop GUI
    Gui,
    /// Search and list available Spring Boot dependencies
    Deps {
        /// Optional search query (matches id, name, group, description)
        query: Option<String>,
    },
    /// Refresh local metadata cache from start.spring.io
    Sync,
}

#[derive(Args, Debug)]
pub struct NewArgs {
    /// Project artifact ID (also used as directory & project name if not overridden)
    #[arg(default_value = "demo")]
    pub artifact: String,

    /// Build tool: maven, gradle (groovy), gradle-kotlin (kts)
    #[arg(short, long, default_value = "maven")]
    pub build: String,

    /// Language: java, kotlin, groovy
    #[arg(short, long, default_value = "java")]
    pub lang: String,

    /// Spring Boot version (e.g. 3.4.3)
    #[arg(long)]
    pub boot: Option<String>,

    /// Java version (e.g. 21, 17, 23)
    #[arg(short, long)]
    pub java: Option<String>,

    /// Group ID
    #[arg(short, long, default_value = "com.example")]
    pub group: String,

    /// Display name (defaults to artifact)
    #[arg(short, long)]
    pub name: Option<String>,

    /// Project description
    #[arg(long, default_value = "Demo project for Spring Boot")]
    pub description: String,

    /// Root package name (defaults to <group>.<artifact>)
    #[arg(long)]
    pub package: Option<String>,

    /// Packaging: jar or war
    #[arg(short, long, default_value = "jar")]
    pub packaging: String,

    /// Comma-separated dependency IDs (e.g. web,data-jpa,postgresql,lombok)
    #[arg(short, long, value_delimiter = ',')]
    pub deps: Vec<String>,

    /// Use application.yml instead of application.properties (offline mode)
    #[arg(long)]
    pub yaml: bool,

    /// Output parent directory
    #[arg(short, long, default_value = ".")]
    pub output: PathBuf,

    /// Force offline generation (<1ms, zero network)
    #[arg(long, conflicts_with = "online")]
    pub offline: bool,

    /// Force online generation via start.spring.io
    #[arg(long, conflicts_with = "offline")]
    pub online: bool,

    /// Preview generated files without writing to disk
    #[arg(long)]
    pub preview: bool,
}

pub fn run_new(args: NewArgs) -> Result<(), String> {
    let meta = metadata::load_fast();
    let build_tool = BuildTool::from_str_loose(&args.build)
        .ok_or_else(|| format!("Unknown build tool '{}'. Use: maven, gradle, gradle-kotlin", args.build))?;
    let language = Language::from_str_loose(&args.lang)
        .ok_or_else(|| format!("Unknown language '{}'. Use: java, kotlin, groovy", args.lang))?;
    let packaging = Packaging::from_str_loose(&args.packaging)
        .ok_or_else(|| format!("Unknown packaging '{}'. Use: jar, war", args.packaging))?;

    let mode = if args.offline {
        GenerationMode::Offline
    } else if args.online {
        GenerationMode::Online
    } else {
        GenerationMode::Hybrid
    };

    let mut cfg = ProjectConfig {
        build_tool,
        language,
        boot_version: args.boot.unwrap_or(meta.default_boot_version),
        group_id: args.group,
        artifact_id: args.artifact.clone(),
        name: args.name.unwrap_or(args.artifact),
        description: args.description,
        package_name: String::new(),
        packaging,
        java_version: args.java.unwrap_or(meta.default_java_version),
        config_format: if args.yaml {
            ConfigFormat::Yaml
        } else {
            ConfigFormat::Properties
        },
        dependencies: args
            .deps
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        output_dir: args.output,
        mode,
    };

    if let Some(pkg) = args.package {
        cfg.package_name = pkg;
    } else {
        cfg.recompute_package_name();
    }

    if args.preview {
        let files = generator::render_offline_files(&cfg);
        println!("Preview for {} ({} files):\n", cfg.target_dir().display(), files.len());
        for f in &files {
            println!("  - {}", f.path);
        }
        return Ok(());
    }

    let report = generator::generate_project(&cfg)?;
    println!(
        "Generated {} ({} files) in {}ms via {}",
        report.target_dir.display(),
        report.file_count,
        report.elapsed_ms,
        report.used_mode
    );
    if let Some(reason) = report.fallback_reason {
        eprintln!("Note: fell back to offline engine ({reason})");
    }
    Ok(())
}

pub fn run_deps(query: Option<String>) {
    let meta = metadata::load_fast();
    let q = query.unwrap_or_default();
    let matches = metadata::filter_dependencies(&meta.dependencies, &q);
    println!(
        "Showing {} dependencies (source: {}):\n",
        matches.len(),
        meta.source
    );
    for d in matches {
        println!("  {:<26} {:<30} [{}]", d.id, d.name, d.group);
    }
}

pub fn run_sync() -> Result<(), String> {
    println!("Fetching latest metadata from start.spring.io...");
    let meta = metadata::fetch_and_cache()?;
    println!(
        "Synced! Boot versions: {}, Java versions: {}, Dependencies: {}",
        meta.boot_versions.len(),
        meta.java_versions.len(),
        meta.dependencies.len()
    );
    Ok(())
}
