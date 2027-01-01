<div align="center">
  <img src="assets/logo.jpg" alt="ruspring logo" width="128" />
  <h1>ruspring</h1>
  <p><strong>Blazing-fast, lightweight Spring Boot project generator written in Rust</strong><br/>CLI · Interactive TUI · Embedded Web UI · Native Desktop GUI</p>

  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-6db33f.svg?style=flat-square" alt="License: MIT" /></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.85+-DE6B2C.svg?style=flat-square&logo=rust&logoColor=white" alt="Rust" /></a>
    <a href="https://spring.io/projects/spring-boot"><img src="https://img.shields.io/badge/Spring%20Boot-Initializr-6DB33F.svg?style=flat-square&logo=springboot&logoColor=white" alt="Spring Boot" /></a>
    <a href="https://github.com/mvonline/ruspring/releases"><img src="https://img.shields.io/github/v/release/mvonline/ruspring?style=flat-square&color=blue" alt="GitHub Release" /></a>
    <a href="https://github.com/mvonline/ruspring/releases"><img src="https://img.shields.io/badge/Platforms-Linux%20%7C%20macOS%20%7C%20Windows-2ea44f.svg?style=flat-square" alt="Platforms" /></a>
    <a href="https://rustyard.store/apps/ruspring/"><img src="https://rustyard.store/badge.svg" alt="Listed on Rustyard" /></a>
  </p>
</div>

Think of **`ruspring`** as [start.spring.io](https://start.spring.io) compiled into one fast native binary with an instant `<1ms` offline fallback engine.

**What it does:** generates ready-to-run Spring Boot projects (Maven/Gradle, Java/Kotlin/Groovy) from one native binary — no JVM, Node.js or Electron needed to run the generator. Use it interactively, from scripts, in a local web UI, or as a desktop app.

**Quick start:**

```bash
rustyard install ruspring        # install via Rustyard
ruspring                          # interactive TUI
ruspring new my-service -b maven -l java -j 21 -d web,data-jpa,postgresql
ruspring new my-api --offline -b gradle-kotlin -l kotlin -d web,security
ruspring web --port 8080          # embedded web UI
ruspring gui                      # native desktop GUI
```

Full installation and usage are documented below.

---

## Screenshots

### Embedded Web UI (`ruspring web`)
![ruspring Web UI](assets/screenshot-web.png)

### Interactive TUI (`ruspring` / `ruspring tui`)
![ruspring Interactive TUI](assets/screenshot-tui.svg)

---

## Features

- **4 Interfaces in 1 Binary**:
  - **CLI** — Scriptable, zero-prompt project generation with flags and live preview.
  - **Interactive TUI** — Full terminal UI (`ratatui`) with instant dependency search, live file preview, and keyboard shortcuts.
  - **Embedded Web UI** — Zero-dependency local web server (`start.spring.io`-style UI) with file explorer, ZIP download, and direct disk generation.
  - **Native Desktop GUI** — Lightweight GPU-accelerated native desktop window (`egui`/`eframe`) with Spring-themed dark UI.
- **Hybrid Generation Engine**:
  - **Online (`start.spring.io`)** — Connects directly to Spring Initializr API for the latest Spring Boot versions, wrappers, and 200+ dependencies.
  - **Offline (`<1ms`)** — Built-in Rust template engine generates Maven, Gradle Groovy, and Gradle Kotlin projects (Java, Kotlin, Groovy) in under 1 millisecond with zero network access.
  - **Hybrid (Default)** — Uses `start.spring.io` when online and seamlessly falls back to the offline engine if unreachable.
- **Instant Startup & Local Metadata Cache**:
  - Ships with a curated bundled dependency catalog for immediate zero-latency startup.
  - Run `ruspring sync` anytime to cache the latest live catalog from `start.spring.io` locally.
- **Ultra-Lightweight & Cross-Platform**:
  - Works on **Linux**, **macOS** (Apple Silicon & Intel), and **Windows**.
  - No JVM, Node.js, Electron, or OpenSSL required.

---

## Installation

### Via Rustyard

```bash
rustyard install ruspring
```

### Prebuilt Binaries

Download the latest archive for your platform from [GitHub Releases](https://github.com/mvonline/ruspring/releases) and verify with `SHA256SUMS.txt`.

### Build from Source

Requires Rust 1.85+:

```bash
git clone https://github.com/mvonline/ruspring.git
cd ruspring
cargo build --release
```

The optimized binary will be at `target/release/ruspring`.

#### Headless Build (CLI + TUI + Web UI only, without Desktop GUI)

```bash
cargo build --release --no-default-features --features tui,web
```

---

## Usage

### 1. Interactive TUI (Default)

Simply run `ruspring` (or `ruspring tui`):

```bash
ruspring
```

**Keyboard Shortcuts:**
| Key | Action |
|---|---|
| `Tab` / `Shift+Tab` | Switch between Form, Dependencies, and Search |
| `↑` / `↓` | Navigate fields or dependencies |
| `←` / `→` | Cycle options (Build tool, Language, Boot/Java version, Packaging, Mode) |
| `Space` / `Enter` | Toggle selected dependency |
| `/` | Jump to dependency search |
| `Ctrl+P` | Toggle live project file preview |
| `Ctrl+S` | Sync latest metadata from `start.spring.io` |
| `Ctrl+G` | Generate project to disk |
| `Esc` / `Ctrl+Q` | Quit |

---

### 2. CLI Mode

Generate a project in one command:

```bash
# Hybrid mode (uses start.spring.io, falls back to offline automatically)
ruspring new my-service -b maven -l java -j 21 -d web,data-jpa,postgresql,lombok

# Instant offline mode (<1ms, zero network)
ruspring new my-kotlin-api --offline -b gradle-kotlin -l kotlin --yaml -d web,security,actuator

# Force online mode via start.spring.io
ruspring new my-cloud-app --online -b gradle -l java -g io.acme -d web,cloud-gateway

# Preview generated file list without writing to disk
ruspring new my-service --preview
```

**CLI Flags for `ruspring new <ARTIFACT>`:**
| Flag | Description | Default |
|---|---|---|
| `-b, --build <TOOL>` | `maven`, `gradle` (Groovy), `gradle-kotlin` (`kts`) | `maven` |
| `-l, --lang <LANG>` | `java`, `kotlin`, `groovy` | `java` |
| `--boot <VERSION>` | Spring Boot version (e.g. `3.4.3`, `4.2.1`) | Latest cached/default |
| `-j, --java <VERSION>` | Java version (e.g. `21`, `17`, `25`) | Latest cached/default |
| `-g, --group <GROUP>` | Maven/Gradle Group ID | `com.example` |
| `-n, --name <NAME>` | Project display name | `<ARTIFACT>` |
| `--description <DESC>` | Project description | `Demo project for Spring Boot` |
| `--package <PKG>` | Root package name | `<group>.<artifact>` |
| `-p, --packaging <PKG>` | `jar` or `war` | `jar` |
| `-d, --deps <LIST>` | Comma-separated dependency IDs | *(none)* |
| `--yaml` | Generate `application.yml` instead of `.properties` (offline) | `false` |
| `-o, --output <DIR>` | Output parent directory | `.` |
| `--offline` | Force local offline template engine (`<1ms`) | `false` |
| `--online` | Force online generation via `start.spring.io` | `false` |
| `--preview` | Preview files without writing to disk | `false` |

**Search Dependencies & Sync Metadata:**

```bash
# Search available dependencies (matches id, name, group, description)
ruspring deps postgres
ruspring deps security

# Refresh local metadata cache from start.spring.io
ruspring sync
```

---

### 3. Embedded Web UI

Launch a local `start.spring.io`-style web interface embedded directly inside the binary:

```bash
ruspring web --port 8080
# Or without auto-opening the browser:
ruspring web --port 8080 --no-open
```

Supports live dependency filtering, interactive file explorer/preview, **Download ZIP**, and **Generate to Disk**.

---

### 4. Native Desktop GUI

Launch the lightweight native desktop application:

```bash
ruspring gui
```

---

## Architecture

- **`src/model.rs`** — Core domain models (`ProjectConfig`, `Metadata`, `BuildTool`, `Language`, `GenerationMode`)
- **`src/metadata.rs`** — Instant bundled catalog + local disk cache + live `start.spring.io` metadata fetcher
- **`src/initializr.rs`** — Lightweight `ureq` HTTP client (rustls) & ZIP extractor/builder
- **`src/generator.rs`** — Sub-millisecond offline template engine for Maven/Gradle & Java/Kotlin/Groovy
- **`src/cli.rs`** — `clap`-based CLI interface
- **`src/tui.rs`** — `ratatui` + `crossterm` interactive TUI
- **`src/web.rs` & `src/web_ui.html`** — Embedded `tiny_http` server + single-file SPA
- **`src/gui.rs`** — Native `eframe`/`egui` desktop UI

---

## License

This project is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for full details.

```text
MIT License — Copyright (c) 2026 ruspring contributors
Free to use, modify, distribute, and publish commercially or privately.
```
