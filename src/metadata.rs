use crate::model::{DependencyItem, Metadata};
use directories::ProjectDirs;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

pub const INITIALIZR_URL: &str = "https://start.spring.io";
const CACHE_TTL_SECS: u64 = 60 * 60 * 24; // 24 hours

fn cache_path() -> Option<PathBuf> {
    ProjectDirs::from("io", "ruspring", "ruspring").map(|d| d.cache_dir().join("metadata.json"))
}

/// Instant metadata load: reads valid disk cache if present, otherwise returns bundled metadata
/// in <1ms so startup is always instantaneous.
pub fn load_fast() -> Metadata {
    if let Some(path) = cache_path() {
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(mut meta) = serde_json::from_slice::<Metadata>(&bytes) {
                let stale = fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| SystemTime::now().duration_since(t).ok())
                    .map(|age| age > Duration::from_secs(CACHE_TTL_SECS))
                    .unwrap_or(false);
                meta.source = if stale {
                    "cache (stale)".to_string()
                } else {
                    "cache".to_string()
                };
                return meta;
            }
        }
    }
    bundled_metadata()
}

/// Fetches live metadata from start.spring.io, updates the local cache, and returns it.
pub fn fetch_and_cache() -> Result<Metadata, String> {
    let url = format!("{INITIALIZR_URL}/metadata/client");
    let resp = ureq::get(&url)
        .set("Accept", "application/vnd.initializr.v2.2+json")
        .set("User-Agent", concat!("ruspring/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(8))
        .call()
        .map_err(|e| format!("Failed to reach start.spring.io: {e}"))?;

    let json: Value = resp
        .into_json()
        .map_err(|e| format!("Failed to parse start.spring.io metadata JSON: {e}"))?;

    let meta = parse_initializr_metadata(&json)?;

    if let Some(path) = cache_path() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(serialized) = serde_json::to_vec(&meta) {
            let _ = fs::write(path, serialized);
        }
    }

    Ok(meta)
}

fn parse_initializr_metadata(root: &Value) -> Result<Metadata, String> {
    let boot_values = root
        .pointer("/bootVersion/values")
        .and_then(|v| v.as_array())
        .ok_or("Missing bootVersion.values in metadata")?;

    let boot_versions: Vec<String> = boot_values
        .iter()
        .filter_map(|v| v.get("id").and_then(|s| s.as_str()).map(clean_boot_id))
        .collect();

    let default_boot_version = root
        .pointer("/bootVersion/default")
        .and_then(|v| v.as_str())
        .map(clean_boot_id)
        .or_else(|| boot_versions.first().cloned())
        .unwrap_or_else(|| "3.4.3".to_string());

    let java_values = root
        .pointer("/javaVersion/values")
        .and_then(|v| v.as_array())
        .ok_or("Missing javaVersion.values in metadata")?;

    let java_versions: Vec<String> = java_values
        .iter()
        .filter_map(|v| v.get("id").and_then(|s| s.as_str()).map(String::from))
        .collect();

    let default_java_version = root
        .pointer("/javaVersion/default")
        .and_then(|v| v.as_str())
        .map(String::from)
        .or_else(|| java_versions.first().cloned())
        .unwrap_or_else(|| "21".to_string());

    let mut dependencies = Vec::new();
    if let Some(groups) = root.pointer("/dependencies/values").and_then(|v| v.as_array()) {
        for group in groups {
            let group_name = group
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("Other")
                .to_string();
            if let Some(items) = group.get("values").and_then(|v| v.as_array()) {
                for item in items {
                    if let (Some(id), Some(name)) = (
                        item.get("id").and_then(|v| v.as_str()),
                        item.get("name").and_then(|v| v.as_str()),
                    ) {
                        let description = item
                            .get("description")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        dependencies.push(DependencyItem {
                            id: id.to_string(),
                            name: name.to_string(),
                            description,
                            group: group_name.clone(),
                        });
                    }
                }
            }
        }
    }

    Ok(Metadata {
        source: "start.spring.io (live)".to_string(),
        boot_versions,
        default_boot_version,
        java_versions,
        default_java_version,
        dependencies,
    })
}

fn clean_boot_id(id: &str) -> String {
    id.strip_suffix(".RELEASE").unwrap_or(id).to_string()
}

pub fn filter_dependencies<'a>(deps: &'a [DependencyItem], query: &str) -> Vec<&'a DependencyItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return deps.iter().collect();
    }
    let terms: Vec<&str> = q.split_whitespace().collect();
    deps.iter()
        .filter(|d| {
            let hay = format!(
                "{} {} {} {}",
                d.id.to_lowercase(),
                d.name.to_lowercase(),
                d.group.to_lowercase(),
                d.description.to_lowercase()
            );
            terms.iter().all(|t| hay.contains(t))
        })
        .collect()
}

/// Curated offline catalog so ruspring works with zero latency even completely offline.
pub fn bundled_metadata() -> Metadata {
    let dep = |id: &str, name: &str, group: &str, desc: &str| DependencyItem {
        id: id.to_string(),
        name: name.to_string(),
        group: group.to_string(),
        description: desc.to_string(),
    };

    Metadata {
        source: "bundled (offline)".to_string(),
        boot_versions: vec![
            "3.4.3".into(),
            "3.4.2".into(),
            "3.3.9".into(),
            "3.5.0-M2".into(),
        ],
        default_boot_version: "3.4.3".into(),
        java_versions: vec!["23".into(), "21".into(), "17".into()],
        default_java_version: "21".into(),
        dependencies: vec![
            // Web
            dep("web", "Spring Web", "Web", "Build web, including RESTful, applications using Spring MVC. Uses Apache Tomcat as default embedded container."),
            dep("webflux", "Spring Reactive Web", "Web", "Build reactive web applications with Spring WebFlux and Netty."),
            dep("graphql", "Spring for GraphQL", "Web", "Build GraphQL applications with Spring for GraphQL and GraphQL Java."),
            dep("websocket", "WebSocket", "Web", "Build Servlet-based WebSocket applications with SockJS and STOMP."),
            dep("jersey", "Jersey", "Web", "Framework for developing RESTful Web Services in Java that provides support for JAX-RS APIs."),
            // Developer Tools
            dep("devtools", "Spring Boot DevTools", "Developer Tools", "Provides fast application restarts, LiveReload, and configurations for enhanced development experience."),
            dep("lombok", "Lombok", "Developer Tools", "Java annotation library which helps to reduce boilerplate code."),
            dep("configuration-processor", "Spring Configuration Processor", "Developer Tools", "Generate metadata for developers to offer contextual help and code completion."),
            dep("docker-compose", "Docker Compose Support", "Developer Tools", "Provides docker compose support for enhanced development experience."),
            // Security
            dep("security", "Spring Security", "Security", "Highly customizable authentication and access-control framework for Spring applications."),
            dep("oauth2-client", "OAuth2 Client", "Security", "Spring Boot integration for Spring Security's OAuth2/OpenID Connect client features."),
            dep("oauth2-resource-server", "OAuth2 Resource Server", "Security", "Spring Boot integration for Spring Security's OAuth2 resource server features."),
            // SQL
            dep("data-jpa", "Spring Data JPA", "SQL", "Persist data in SQL stores with Java Persistence API using Spring Data and Hibernate."),
            dep("data-jdbc", "Spring Data JDBC", "SQL", "Persist data in SQL stores with plain JDBC using Spring Data."),
            dep("jdbc", "JDBC API", "SQL", "Database Connectivity API that defines how a client may connect and query a database."),
            dep("postgresql", "PostgreSQL Driver", "SQL", "A JDBC and R2DBC driver that allows Java programs to connect to a PostgreSQL database."),
            dep("mysql", "MySQL Driver", "SQL", "MySQL JDBC driver."),
            dep("mariadb", "MariaDB Driver", "SQL", "MariaDB JDBC and R2DBC driver."),
            dep("h2", "H2 Database", "SQL", "Provides a fast in-memory database that supports JDBC API and R2DBC access."),
            dep("flyway", "Flyway Migration", "SQL", "Version control for your database so you can migrate from any version of your database."),
            dep("liquibase", "Liquibase Migration", "SQL", "Liquibase database migration and source control library."),
            // NoSQL
            dep("data-redis", "Spring Data Redis", "NoSQL", "Advanced and thread-safe Java Redis client for synchronous, asynchronous, and reactive usage."),
            dep("data-mongodb", "Spring Data MongoDB", "NoSQL", "Store data in flexible, JSON-like documents."),
            dep("data-elasticsearch", "Spring Data Elasticsearch", "NoSQL", "A distributed, RESTful search and analytics engine with Spring Data Elasticsearch."),
            // Messaging
            dep("kafka", "Spring for Apache Kafka", "Messaging", "Publish, subscribe, store, and process streams of records."),
            dep("amqp", "Spring for RabbitMQ", "Messaging", "Gives your applications a common platform to send and receive messages."),
            // I/O
            dep("validation", "Validation", "I/O", "Bean Validation with Hibernate validator."),
            dep("mail", "Java Mail Sender", "I/O", "Send email using Java Mail and Spring Framework's JavaMailSender."),
            dep("cache", "Spring Cache Abstraction", "I/O", "Provides cache-related operations, such as the ability to update the content of the cache."),
            dep("quartz", "Quartz Scheduler", "I/O", "Schedule jobs using Quartz."),
            // Ops
            dep("actuator", "Spring Boot Actuator", "Ops", "Supports built in endpoints that let you monitor and manage your application."),
            dep("prometheus", "Prometheus", "Observability", "Expose Micrometer metrics in Prometheus format."),
            dep("distributed-tracing", "Distributed Tracing", "Observability", "Enable span and trace IDs in logs."),
            // Template Engines
            dep("thymeleaf", "Thymeleaf", "Template Engines", "A modern server-side Java template engine for both web and standalone environments."),
            dep("freemarker", "Apache FreeMarker", "Template Engines", "Java library to generate text output based on templates and changing data."),
            // Testing
            dep("testcontainers", "Testcontainers", "Testing", "Provide lightweight, throwaway instances of common databases or anything else that can run in a Docker container."),
            // Cloud / AI
            dep("cloud-feign", "OpenFeign", "Spring Cloud Routing", "Declarative REST Client. OpenFeign creates a dynamic implementation of an interface."),
            dep("cloud-gateway", "Gateway", "Spring Cloud Routing", "Provides a simple, yet effective way to route to APIs in Spring + WebFlux."),
        ],
    }
}
