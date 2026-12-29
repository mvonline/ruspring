use crate::initializr;
use crate::model::{
    BuildTool, ConfigFormat, GeneratedFile, GenerationMode, GenerationReport, Language, Packaging,
    ProjectConfig,
};
use std::fs;
use std::time::Instant;

struct DepCoord {
    group: &'static str,
    artifact: &'static str,
    scope: &'static str, // "compile", "runtime", "test", "provided", "annotationProcessor"
}

fn resolve_dep_coord(id: &str) -> DepCoord {
    match id {
        "web" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-web", scope: "compile" },
        "webflux" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-webflux", scope: "compile" },
        "graphql" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-graphql", scope: "compile" },
        "websocket" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-websocket", scope: "compile" },
        "jersey" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-jersey", scope: "compile" },
        "devtools" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-devtools", scope: "runtime" },
        "lombok" => DepCoord { group: "org.projectlombok", artifact: "lombok", scope: "annotationProcessor" },
        "configuration-processor" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-configuration-processor", scope: "annotationProcessor" },
        "docker-compose" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-docker-compose", scope: "runtime" },
        "security" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-security", scope: "compile" },
        "oauth2-client" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-oauth2-client", scope: "compile" },
        "oauth2-resource-server" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-oauth2-resource-server", scope: "compile" },
        "data-jpa" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-data-jpa", scope: "compile" },
        "data-jdbc" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-data-jdbc", scope: "compile" },
        "jdbc" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-jdbc", scope: "compile" },
        "postgresql" => DepCoord { group: "org.postgresql", artifact: "postgresql", scope: "runtime" },
        "mysql" => DepCoord { group: "com.mysql", artifact: "mysql-connector-j", scope: "runtime" },
        "mariadb" => DepCoord { group: "org.mariadb.jdbc", artifact: "mariadb-java-client", scope: "runtime" },
        "h2" => DepCoord { group: "com.h2database", artifact: "h2", scope: "runtime" },
        "flyway" => DepCoord { group: "org.flywaydb", artifact: "flyway-core", scope: "compile" },
        "liquibase" => DepCoord { group: "org.liquibase", artifact: "liquibase-core", scope: "compile" },
        "data-redis" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-data-redis", scope: "compile" },
        "data-mongodb" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-data-mongodb", scope: "compile" },
        "data-elasticsearch" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-data-elasticsearch", scope: "compile" },
        "kafka" => DepCoord { group: "org.springframework.kafka", artifact: "spring-kafka", scope: "compile" },
        "amqp" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-amqp", scope: "compile" },
        "validation" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-validation", scope: "compile" },
        "mail" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-mail", scope: "compile" },
        "cache" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-cache", scope: "compile" },
        "quartz" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-quartz", scope: "compile" },
        "actuator" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-actuator", scope: "compile" },
        "prometheus" => DepCoord { group: "io.micrometer", artifact: "micrometer-registry-prometheus", scope: "runtime" },
        "distributed-tracing" => DepCoord { group: "io.micrometer", artifact: "micrometer-tracing-bridge-brave", scope: "compile" },
        "thymeleaf" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-thymeleaf", scope: "compile" },
        "freemarker" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter-freemarker", scope: "compile" },
        "testcontainers" => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-testcontainers", scope: "test" },
        "cloud-feign" => DepCoord { group: "org.springframework.cloud", artifact: "spring-cloud-starter-openfeign", scope: "compile" },
        "cloud-gateway" => DepCoord { group: "org.springframework.cloud", artifact: "spring-cloud-starter-gateway", scope: "compile" },
        // Generic fallback for any unknown starter ID
        _ => DepCoord { group: "org.springframework.boot", artifact: "spring-boot-starter", scope: "compile" },
    }
}

/// Generates the full project file list in-memory (<1ms). Used for both Offline mode and live UI preview.
pub fn render_offline_files(cfg: &ProjectConfig) -> Vec<GeneratedFile> {
    let mut files = Vec::new();
    let pkg_path = cfg.package_name.replace('.', "/");
    let app_class = cfg.application_class_name();
    let lang_dir = cfg.language.initializr_id();
    let ext = cfg.language.ext();

    // 1. Build file(s)
    match cfg.build_tool {
        BuildTool::Maven => {
            files.push(GeneratedFile {
                path: "pom.xml".to_string(),
                content: render_pom_xml(cfg),
            });
        }
        BuildTool::GradleGroovy => {
            files.push(GeneratedFile {
                path: "build.gradle".to_string(),
                content: render_build_gradle(cfg, false),
            });
            files.push(GeneratedFile {
                path: "settings.gradle".to_string(),
                content: format!("rootProject.name = '{}'\n", cfg.artifact_id),
            });
        }
        BuildTool::GradleKotlin => {
            files.push(GeneratedFile {
                path: "build.gradle.kts".to_string(),
                content: render_build_gradle(cfg, true),
            });
            files.push(GeneratedFile {
                path: "settings.gradle.kts".to_string(),
                content: format!("rootProject.name = \"{}\"\n", cfg.artifact_id),
            });
        }
    }

    // 2. Main Application class
    files.push(GeneratedFile {
        path: format!("src/main/{lang_dir}/{pkg_path}/{app_class}.{ext}"),
        content: render_main_class(cfg, &app_class),
    });

    // 3. ServletInitializer if WAR
    if cfg.packaging == Packaging::War {
        files.push(GeneratedFile {
            path: format!("src/main/{lang_dir}/{pkg_path}/ServletInitializer.{ext}"),
            content: render_servlet_initializer(cfg, &app_class),
        });
    }

    // 4. Test class
    files.push(GeneratedFile {
        path: format!("src/test/{lang_dir}/{pkg_path}/{app_class}Tests.{ext}"),
        content: render_test_class(cfg, &app_class),
    });

    // 5. Application config
    match cfg.config_format {
        ConfigFormat::Properties => {
            files.push(GeneratedFile {
                path: "src/main/resources/application.properties".to_string(),
                content: format!("spring.application.name={}\n", cfg.name),
            });
        }
        ConfigFormat::Yaml => {
            files.push(GeneratedFile {
                path: "src/main/resources/application.yml".to_string(),
                content: format!("spring:\n  application:\n    name: {}\n", cfg.name),
            });
        }
    }

    // 6. .gitignore & HELP.md
    files.push(GeneratedFile {
        path: ".gitignore".to_string(),
        content: render_gitignore(cfg.build_tool),
    });
    files.push(GeneratedFile {
        path: "HELP.md".to_string(),
        content: render_help_md(cfg),
    });

    files
}

/// Generates the project to disk using the configured GenerationMode (Hybrid, Online, or Offline).
pub fn generate_project(cfg: &ProjectConfig) -> Result<GenerationReport, String> {
    let started = Instant::now();
    let target_dir = cfg.target_dir();

    match cfg.mode {
        GenerationMode::Online => {
            let zip_bytes = initializr::download_zip(cfg)?;
            let count = initializr::extract_zip_to_dir(&zip_bytes, &target_dir)?;
            Ok(GenerationReport {
                target_dir,
                used_mode: "online (start.spring.io)".to_string(),
                file_count: count,
                elapsed_ms: started.elapsed().as_millis(),
                fallback_reason: None,
            })
        }
        GenerationMode::Offline => {
            let files = render_offline_files(cfg);
            let count = write_files_to_dir(&files, &target_dir)?;
            Ok(GenerationReport {
                target_dir,
                used_mode: "offline (local engine)".to_string(),
                file_count: count,
                elapsed_ms: started.elapsed().as_millis(),
                fallback_reason: None,
            })
        }
        GenerationMode::Hybrid => match initializr::download_zip(cfg) {
            Ok(zip_bytes) => {
                let count = initializr::extract_zip_to_dir(&zip_bytes, &target_dir)?;
                Ok(GenerationReport {
                    target_dir,
                    used_mode: "online (start.spring.io)".to_string(),
                    file_count: count,
                    elapsed_ms: started.elapsed().as_millis(),
                    fallback_reason: None,
                })
            }
            Err(err) => {
                let files = render_offline_files(cfg);
                let count = write_files_to_dir(&files, &target_dir)?;
                Ok(GenerationReport {
                    target_dir,
                    used_mode: "offline (fallback)".to_string(),
                    file_count: count,
                    elapsed_ms: started.elapsed().as_millis(),
                    fallback_reason: Some(err),
                })
            }
        },
    }
}

pub fn generate_zip_bytes(cfg: &ProjectConfig) -> Result<(Vec<u8>, String), String> {
    match cfg.mode {
        GenerationMode::Online => {
            let bytes = initializr::download_zip(cfg)?;
            Ok((bytes, "online (start.spring.io)".to_string()))
        }
        GenerationMode::Offline => {
            let files = render_offline_files(cfg);
            let bytes = initializr::files_to_zip(&files)?;
            Ok((bytes, "offline (local engine)".to_string()))
        }
        GenerationMode::Hybrid => match initializr::download_zip(cfg) {
            Ok(bytes) => Ok((bytes, "online (start.spring.io)".to_string())),
            Err(_) => {
                let files = render_offline_files(cfg);
                let bytes = initializr::files_to_zip(&files)?;
                Ok((bytes, "offline (fallback)".to_string()))
            }
        },
    }
}

fn write_files_to_dir(files: &[GeneratedFile], target_dir: &std::path::Path) -> Result<usize, String> {
    fs::create_dir_all(target_dir)
        .map_err(|e| format!("Failed creating {}: {e}", target_dir.display()))?;

    for f in files {
        let full = target_dir.join(&f.path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
        }
        fs::write(&full, &f.content)
            .map_err(|e| format!("Failed writing {}: {e}", full.display()))?;
    }

    // Ensure standard resource subdirectories exist
    let _ = fs::create_dir_all(target_dir.join("src/main/resources/static"));
    let _ = fs::create_dir_all(target_dir.join("src/main/resources/templates"));

    Ok(files.len())
}

fn render_pom_xml(cfg: &ProjectConfig) -> String {
    let mut deps_xml = String::new();
    let deps: Vec<String> = if cfg.dependencies.is_empty() {
        vec!["starter".to_string()]
    } else {
        cfg.dependencies.clone()
    };

    for id in &deps {
        let coord = resolve_dep_coord(id);
        let optional = if coord.scope == "runtime" && id == "devtools" {
            "\n            <optional>true</optional>"
        } else if coord.scope == "annotationProcessor" {
            "\n            <optional>true</optional>"
        } else {
            ""
        };
        let scope = match coord.scope {
            "runtime" => "\n            <scope>runtime</scope>",
            "test" => "\n            <scope>test</scope>",
            "provided" => "\n            <scope>provided</scope>",
            _ => "",
        };
        deps_xml.push_str(&format!(
            "        <dependency>\n            <groupId>{}</groupId>\n            <artifactId>{}</artifactId>{}{}\n        </dependency>\n",
            coord.group, coord.artifact, scope, optional
        ));
    }

    if cfg.packaging == Packaging::War {
        deps_xml.push_str(
            "        <dependency>\n            <groupId>org.springframework.boot</groupId>\n            <artifactId>spring-boot-starter-tomcat</artifactId>\n            <scope>provided</scope>\n        </dependency>\n",
        );
    }

    if cfg.language == Language::Kotlin {
        deps_xml.push_str(
            "        <dependency>\n            <groupId>org.jetbrains.kotlin</groupId>\n            <artifactId>kotlin-reflect</artifactId>\n        </dependency>\n",
        );
    }

    deps_xml.push_str(
        "        <dependency>\n            <groupId>org.springframework.boot</groupId>\n            <artifactId>spring-boot-starter-test</artifactId>\n            <scope>test</scope>\n        </dependency>\n",
    );

    let packaging_tag = if cfg.packaging == Packaging::War {
        "\n    <packaging>war</packaging>"
    } else {
        ""
    };

    let kotlin_props = if cfg.language == Language::Kotlin {
        "\n        <kotlin.version>1.9.25</kotlin.version>"
    } else {
        ""
    };

    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 https://maven.apache.org/xsd/maven-4.0.0.xsd">
    <modelVersion>4.0.0</modelVersion>
    <parent>
        <groupId>org.springframework.boot</groupId>
        <artifactId>spring-boot-starter-parent</artifactId>
        <version>{boot_version}</version>
        <relativePath/>
    </parent>
    <groupId>{group_id}</groupId>
    <artifactId>{artifact_id}</artifactId>
    <version>0.0.1-SNAPSHOT</version>{packaging_tag}
    <name>{name}</name>
    <description>{description}</description>
    <properties>
        <java.version>{java_version}</java.version>{kotlin_props}
    </properties>
    <dependencies>
{deps_xml}    </dependencies>

    <build>
        <plugins>
            <plugin>
                <groupId>org.springframework.boot</groupId>
                <artifactId>spring-boot-maven-plugin</artifactId>
            </plugin>
        </plugins>
    </build>
</project>
"#,
        boot_version = cfg.boot_version,
        group_id = cfg.group_id,
        artifact_id = cfg.artifact_id,
        packaging_tag = packaging_tag,
        name = cfg.name,
        description = cfg.description,
        java_version = cfg.java_version,
        kotlin_props = kotlin_props,
        deps_xml = deps_xml,
    )
}

fn render_build_gradle(cfg: &ProjectConfig, kotlin_dsl: bool) -> String {
    let q = if kotlin_dsl { "\"" } else { "'" };
    let mut plugins = String::new();
    match cfg.language {
        Language::Java => plugins.push_str("    java\n"),
        Language::Groovy => plugins.push_str("    groovy\n"),
        Language::Kotlin => {
            if kotlin_dsl {
                plugins.push_str("    kotlin(\"jvm\") version \"1.9.25\"\n");
                plugins.push_str("    kotlin(\"plugin.spring\") version \"1.9.25\"\n");
            } else {
                plugins.push_str("    id 'org.jetbrains.kotlin.jvm' version '1.9.25'\n");
                plugins.push_str("    id 'org.jetbrains.kotlin.plugin.spring' version '1.9.25'\n");
            }
        }
    }
    if cfg.packaging == Packaging::War {
        plugins.push_str("    war\n");
    }
    if kotlin_dsl {
        plugins.push_str(&format!(
            "    id(\"org.springframework.boot\") version \"{}\"\n",
            cfg.boot_version
        ));
        plugins.push_str("    id(\"io.spring.dependency-management\") version \"1.1.7\"\n");
    } else {
        plugins.push_str(&format!(
            "    id 'org.springframework.boot' version '{}'\n",
            cfg.boot_version
        ));
        plugins.push_str("    id 'io.spring.dependency-management' version '1.1.7'\n");
    }

    let mut deps_block = String::new();
    let deps: Vec<String> = if cfg.dependencies.is_empty() {
        vec!["starter".to_string()]
    } else {
        cfg.dependencies.clone()
    };

    for id in &deps {
        let c = resolve_dep_coord(id);
        let conf = match c.scope {
            "runtime" => "runtimeOnly",
            "test" => "testImplementation",
            "provided" => "providedRuntime",
            "annotationProcessor" => "annotationProcessor",
            _ => "implementation",
        };
        if kotlin_dsl {
            deps_block.push_str(&format!("    {conf}(\"{}:{}\")\n", c.group, c.artifact));
        } else {
            deps_block.push_str(&format!("    {conf} '{}:{}'\n", c.group, c.artifact));
        }
    }
    if cfg.language == Language::Kotlin {
        if kotlin_dsl {
            deps_block.push_str("    implementation(\"org.jetbrains.kotlin:kotlin-reflect\")\n");
        } else {
            deps_block.push_str("    implementation 'org.jetbrains.kotlin:kotlin-reflect'\n");
        }
    }
    if kotlin_dsl {
        deps_block.push_str("    testImplementation(\"org.springframework.boot:spring-boot-starter-test\")\n");
    } else {
        deps_block.push_str("    testImplementation 'org.springframework.boot:spring-boot-starter-test'\n");
    }

    let toolchain = if kotlin_dsl {
        format!(
            "java {{\n    toolchain {{\n        languageVersion = JavaLanguageVersion.of({})\n    }}\n}}",
            cfg.java_version
        )
    } else {
        format!(
            "java {{\n    toolchain {{\n        languageVersion = JavaLanguageVersion.of({})\n    }}\n}}",
            cfg.java_version
        )
    };

    let test_task = if kotlin_dsl {
        "tasks.withType<Test> {\n    useJUnitPlatform()\n}"
    } else {
        "tasks.named('test') {\n    useJUnitPlatform()\n}"
    };

    format!(
        "plugins {{\n{plugins}}}\n\ngroup = {q}{group}{q}\nversion = {q}0.0.1-SNAPSHOT{q}\n\n{toolchain}\n\nrepositories {{\n    mavenCentral()\n}}\n\ndependencies {{\n{deps_block}}}\n\n{test_task}\n",
        plugins = plugins,
        q = q,
        group = cfg.group_id,
        toolchain = toolchain,
        deps_block = deps_block,
        test_task = test_task,
    )
}

fn render_main_class(cfg: &ProjectConfig, app_class: &str) -> String {
    match cfg.language {
        Language::Java => format!(
            r#"package {pkg};

import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;

@SpringBootApplication
public class {app_class} {{

    public static void main(String[] args) {{
        SpringApplication.run({app_class}.class, args);
    }}

}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
        Language::Kotlin => format!(
            r#"package {pkg}

import org.springframework.boot.autoconfigure.SpringBootApplication
import org.springframework.boot.runApplication

@SpringBootApplication
class {app_class}

fun main(args: Array<String>) {{
    runApplication<{app_class}>(*args)
}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
        Language::Groovy => format!(
            r#"package {pkg}

import org.springframework.boot.SpringApplication
import org.springframework.boot.autoconfigure.SpringBootApplication

@SpringBootApplication
class {app_class} {{

    static void main(String[] args) {{
        SpringApplication.run({app_class}, args)
    }}

}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
    }
}

fn render_servlet_initializer(cfg: &ProjectConfig, app_class: &str) -> String {
    match cfg.language {
        Language::Java => format!(
            r#"package {pkg};

import org.springframework.boot.builder.SpringApplicationBuilder;
import org.springframework.boot.web.servlet.support.SpringBootServletInitializer;

public class ServletInitializer extends SpringBootServletInitializer {{

    @Override
    protected SpringApplicationBuilder configure(SpringApplicationBuilder application) {{
        return application.sources({app_class}.class);
    }}

}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
        Language::Kotlin => format!(
            r#"package {pkg}

import org.springframework.boot.builder.SpringApplicationBuilder
import org.springframework.boot.web.servlet.support.SpringBootServletInitializer

class ServletInitializer : SpringBootServletInitializer() {{

    override fun configure(application: SpringApplicationBuilder): SpringApplicationBuilder {{
        return application.sources({app_class}::class.java)
    }}

}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
        Language::Groovy => format!(
            r#"package {pkg}

import org.springframework.boot.builder.SpringApplicationBuilder
import org.springframework.boot.web.servlet.support.SpringBootServletInitializer

class ServletInitializer extends SpringBootServletInitializer {{

    @Override
    protected SpringApplicationBuilder configure(SpringApplicationBuilder application) {{
        application.sources({app_class})
    }}

}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
    }
}

fn render_test_class(cfg: &ProjectConfig, app_class: &str) -> String {
    match cfg.language {
        Language::Java => format!(
            r#"package {pkg};

import org.junit.jupiter.api.Test;
import org.springframework.boot.test.context.SpringBootTest;

@SpringBootTest
class {app_class}Tests {{

    @Test
    void contextLoads() {{
    }}

}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
        Language::Kotlin => format!(
            r#"package {pkg}

import org.junit.jupiter.api.Test
import org.springframework.boot.test.context.SpringBootTest

@SpringBootTest
class {app_class}Tests {{

    @Test
    fun contextLoads() {{
    }}

}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
        Language::Groovy => format!(
            r#"package {pkg}

import org.junit.jupiter.api.Test
import org.springframework.boot.test.context.SpringBootTest

@SpringBootTest
class {app_class}Tests {{

    @Test
    void contextLoads() {{
    }}

}}
"#,
            pkg = cfg.package_name,
            app_class = app_class
        ),
    }
}

fn render_gitignore(build_tool: BuildTool) -> String {
    match build_tool {
        BuildTool::Maven => r#"HELP.md
target/
!.mvn/wrapper/maven-wrapper.jar
!**/src/main/**/target/
!**/src/test/**/target/

### IntelliJ IDEA ###
.idea
*.iws
*.iml
*.ipr

### VS Code ###
.vscode/

### OS ###
.DS_Store
Thumbs.db
"#
        .to_string(),
        BuildTool::GradleGroovy | BuildTool::GradleKotlin => r#"HELP.md
.gradle
build/
!gradle/wrapper/gradle-wrapper.jar
!**/src/main/**/build/
!**/src/test/**/build/

### IntelliJ IDEA ###
.idea
*.iws
*.iml
*.ipr

### VS Code ###
.vscode/

### OS ###
.DS_Store
Thumbs.db
"#
        .to_string(),
    }
}

fn render_help_md(cfg: &ProjectConfig) -> String {
    format!(
        r#"# {name}

Generated by **ruspring** (Spring Boot {boot}, Java {java}, {build}, {lang}).

## Quick Start

{run_cmd}
"#,
        name = cfg.name,
        boot = cfg.boot_version,
        java = cfg.java_version,
        build = cfg.build_tool.label(),
        lang = cfg.language.label(),
        run_cmd = match cfg.build_tool {
            BuildTool::Maven => "```bash\nmvn spring-boot:run\n```",
            BuildTool::GradleGroovy | BuildTool::GradleKotlin => "```bash\ngradle bootRun\n```",
        }
    )
}
