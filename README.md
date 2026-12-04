![IsoFlow Logo](logo.svg)

# IsoFlow-rs

**Privacy-first, high-performance ISO 20022 & MT/MX message validator for modern financial engineering**

[![Rust 2021](https://img.shields.io/badge/Rust-2021-orange?logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![CI](https://github.com/rabbittrix/IsoFlow-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/rabbittrix/IsoFlow-rs/actions/workflows/ci.yml)

**Quick links:** [Documentation](https://rabbittrix.github.io/IsoFlow-rs/) · [Report a bug](https://github.com/rabbittrix/IsoFlow-rs/issues/new?labels=bug&template=bug_report.md) · [Request a feature](https://github.com/rabbittrix/IsoFlow-rs/issues/new?labels=enhancement&template=feature_request.md)

---

## Overview

**IsoFlow-rs** is an open-source toolkit for **validating and classifying financial messages**—with a focus on **ISO 20022 XML**, **SWIFT MX**, and **SWIFT MT**—entirely **on your infrastructure**.

| Principle | What it means for you |
|-----------|------------------------|
| **100% local** | No outbound network calls during validation. Message content never leaves your machine or CI runner. |
| **Blazing fast** | Rust + streaming XML parsing with buffer reuse; designed for high-throughput pipelines. |
| **Privacy-first** | Ideal for regulated environments (PSD2, DORA, internal data-residency policies). |
| **Enterprise-ready** | Clean workspace separation: core library, CLI, and optional desktop UI stub. |
| **Open source** | Free to use under **MIT OR Apache-2.0**. Fork, embed, and ship in production. |

IsoFlow-rs helps engineering teams catch malformed payloads **before** they hit payment rails, reconciliation jobs, or message transformation layers—without bolting on another SaaS validator that exfiltrates message metadata.

---

## Architecture

IsoFlow-rs is a Cargo workspace. **`isoflow-core`** holds all business logic; **`isoflow-cli`** and **`isoflow-ui`** are thin adapters. That boundary keeps the core embeddable in microservices, batch workers, and CI gates.

```mermaid
flowchart TB
    subgraph Enterprise["Enterprise integration"]
        CICD["CI/CD pipeline<br/>(GitHub Actions, GitLab, Azure DevOps)"]
        MS["Microservices &<br/>payment adapters"]
        DEV["Developers &<br/>SRE"]
        BIZ["Business users<br/>(via desktop UI)"]
    end

    subgraph Workspace["IsoFlow-rs workspace"]
        CLI["isoflow-cli<br/>Terminal validator"]
        UI["isoflow-ui<br/>Tauri desktop (stub)"]
        CORE["isoflow-core<br/>Parse · detect · validate"]
    end

    FILES[("Message files<br/>XML · MX · MT")]

    DEV -->|"cargo install / CLI"| CLI
    CICD -->|"isoflow validate · exit code 1 on failure"| CLI
    MS -->|"Rust dependency"| CORE
    BIZ --> UI
    CLI --> CORE
    UI --> CORE
    FILES --> CLI
    FILES --> UI
    FILES --> MS

    classDef coreStyle fill:#2563eb,stroke:#1d4ed8,color:#ffffff
    classDef cliStyle fill:#16a34a,stroke:#15803d,color:#ffffff
    classDef uiStyle fill:#9333ea,stroke:#7e22ce,color:#ffffff
    classDef entStyle fill:#0f172a,stroke:#334155,color:#e2e8f0

    class CORE coreStyle
    class CLI cliStyle
    class UI uiStyle
    class CICD,MS,DEV,BIZ entStyle
```

**Data flow (typical CI gate):**

1. A build job produces or downloads a message fixture (pacs.008, pain.001, MT940, etc.).
2. `isoflow validate ./message.xml` runs locally on the runner.
3. Exit code **0** → pipeline continues; **1** → fail fast with a clear, color-coded reason.

No schema catalog phone-home. No cloud API keys. No surprises in a security review.

---

## Features

- 🔒 **Privacy-first** — Validation runs offline; no telemetry or external XSD fetch in the current release (XSD plug-in planned on the roadmap).
- ⚡ **Zero-copy-minded performance** — Streaming XML checks reuse internal buffers; Rust ownership model avoids GC stalls.
- 🏗️ **Enterprise-ready architecture** — `Validator` trait, typed errors (`IsoFlowError`), and format detection (`FinancialMessage`) for extension in your domain layer.
- 🌍 **Open source** — Dual-licensed **MIT OR Apache-2.0**; suitable for commercial products and internal platforms.
- 🧪 **CI-friendly CLI** — Non-zero exit codes on failure; readable **PASS** / **FAIL** output for logs and dashboards.
- 📦 **Embeddable core** — Use the same validation rules in services, workers, and CLIs from one crate.

---

## Installation

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (1.75+ recommended; edition **2021**)
- A terminal (Linux, macOS, or Windows)

### Install the CLI

From a clone of this repository:

```bash
cargo install --path isoflow-cli
```

The binary name is **`isoflow`**.

### Build from source

```bash
git clone https://github.com/rabbittrix/IsoFlow-rs.git
cd IsoFlow-rs
cargo build --release
```

Binary path:

```text
target/release/isoflow.exe   # Windows
target/release/isoflow       # Linux / macOS
```

---

## Usage

### Help

```bash
isoflow --help
isoflow validate --help
```

### Validate a message file

```bash
isoflow validate test_valid.xml
isoflow validate examples/messages/pacs008-mx.xml
isoflow validate examples/messages/sample-mt.txt
```

### Example: success (stdout, green)

When validation succeeds, the CLI prints a bold green **PASS**, the detected format, and a reminder that validation was local:

```text
PASS test_valid.xml is valid.
Format ISO 20022 MX
Privacy validated locally (no network calls)
```

Exit code: **0**

### Example: failure (stderr, red)

When validation fails, the CLI prints a bold red **FAIL** and a detailed reason—ideal for CI logs:

```text
FAIL validation failed for test_invalid.txt
Reason Validation failed: SWIFT MT message is missing text block `{4:`
```

Exit code: **1**

Missing files are reported separately (also exit code **1**), with a hint toward bundled examples when the path does not exist.

### Sample files in this repository

| File | Purpose |
|------|---------|
| `test_valid.xml` | Valid ISO 20022 MX-style sample |
| `test_invalid.txt` | SWIFT MT missing `{4:` block (intentional failure) |
| `examples/messages/*` | Additional XML and MT fixtures |

---

## Integration (Rust library)

Add **`isoflow-core`** to your `Cargo.toml`:

```toml
[dependencies]
isoflow-core = { path = "../isoflow-core" }
# When published to crates.io:
# isoflow-core = "0.1"
```

### Example

```rust
use isoflow_core::{BasicValidator, FinancialMessage, Validator};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let payload = std::fs::read_to_string("test_valid.xml")?;

    let message = FinancialMessage::detect_format(&payload)?;
    BasicValidator.validate(&message)?;

    println!("Validated {:?} successfully", format_family(&message));
    Ok(())
}

fn format_family(message: &FinancialMessage) -> &'static str {
    match message {
        FinancialMessage::Iso20022(_) => "ISO 20022 XML",
        FinancialMessage::MxMessage(_) => "ISO 20022 MX",
        FinancialMessage::MtMessage(_) => "SWIFT MT",
    }
}
```

Or use the one-shot helper:

```rust
use isoflow_core::BasicValidator;

let message = BasicValidator.validate_payload(&payload)?;
```

---

## Why Rust?

Financial messaging infrastructure rewards **predictable latency** and **strong correctness guarantees**. Rust is a strong fit because:

| Benefit | Impact on message validation |
|---------|-------------------------------|
| **Memory safety without GC** | No stop-the-world pauses while parsing large MX files in hot paths. |
| **Zero-cost abstractions** | Domain modeling (`FinancialMessage`, `IsoFlowError`) without runtime overhead. |
| **Fearless concurrency** | Future batch validation can parallelize across files without data races. |
| **Single static binary** | Drop `isoflow` into CI runners or air-gapped environments—no JVM or interpreter. |

**Compared with common alternatives:**

- **Java** — Mature XML ecosystem, but GC jitter and heavier runtime footprint in CI and sidecars.
- **Python** — Fast to prototype, but slower on large payloads and harder to bound memory in untrusted file scenarios.

Rust lets IsoFlow-rs behave like **infrastructure**, not a script: clippy-clean, typed errors, and a small core crate you can audit.

---

## Roadmap

| Phase | Capability |
|-------|----------------|
| **Now** | Format detection (ISO 20022 XML, MX heuristics, SWIFT MT), well-formed XML checks, MT `{1:` / `{4:` structure |
| **Next** | **XSD schema validation** with local schema cache (no network) |
| **Planned** | **MT ↔ MX** conversion helpers |
| **Planned** | **Batch validation** (`isoflow validate ./inbox/`) |
| **Planned** | **Tauri UI** completion for analysts and operations teams |

Contributions and design feedback are welcome—especially from teams operating SEPA, SWIFT, and ISO 20022 migrations.

---

## Contributing

We welcome issues, documentation improvements, and pull requests.

1. Fork the repository and create a feature branch.
2. Run `cargo test --workspace` and `cargo clippy --workspace -- -D warnings`.
3. Open a PR with a clear description and test coverage where applicable.

Please be respectful and constructive ([Contributor Covenant](https://www.contributor-covenant.org/) principles apply).

**Contact:** [rabbittrix@hotmail.com](mailto:rabbittrix@hotmail.com)

---

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

---

## Author

**Roberto de Souza**

- Email: [rabbittrix@hotmail.com](mailto:rabbittrix@hotmail.com)
- GitHub: [@rabbittrix](https://github.com/rabbittrix)
- Repository: [github.com/rabbittrix/IsoFlow-rs](https://github.com/rabbittrix/IsoFlow-rs)