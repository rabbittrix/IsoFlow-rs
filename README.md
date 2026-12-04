# IsoFlow-rs

<div align="center">

![IsoFlow Logo](logo.svg)

**Privacy-first, high-performance ISO 20022 & MT/MX message validator for modern financial engineering.**

<p align="center">
  <a href="https://www.rust-lang.org/"><img src="docs/badges/rust.svg" alt="Rust 2021" height="20" /></a>
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="MIT/Apache-2.0" height="20" /></a>
  <a href="https://github.com/rabbittrix/IsoFlow-rs/actions"><img src="docs/badges/ci.svg" alt="CI passing" height="20" /></a>
</p>

[Documentation](https://rabbittrix.github.io/IsoFlow-rs/) • [Report Bug](https://github.com/rabbittrix/IsoFlow-rs/issues) • [Request Feature](https://github.com/rabbittrix/IsoFlow-rs/issues)

</div>

---

## 🎯 Overview

IsoFlow-rs is a **blazing-fast, 100% local** financial message validation tool built in Rust. It validates ISO 20022 XML messages and legacy SWIFT MT/MX formats without sending a single byte of data over the network.

**Why this matters for enterprises:**

- 🔒 **Privacy-First**: Zero network calls. Your sensitive financial data never leaves your infrastructure.
- ⚡ **Zero-Copy Performance**: Built with Rust's ownership model for maximum throughput and zero GC pauses.
- 🏗️ **Enterprise-Ready**: Clean architecture allows seamless integration into CI/CD pipelines, microservices, or desktop applications.
- 🆓 **Open Source**: MIT/Apache-2.0 licensed. Use it, extend it, contribute to it.

---

## 🏗️ Architecture

```mermaid
graph TB
    subgraph "IsoFlow-rs Workspace"
        A[isoflow-core<br/><i>Pure Rust Library</i>] --> B[isoflow-cli<br/><i>Command Line Interface</i>]
        A --> C[isoflow-ui<br/><i>Tauri Desktop App</i>]
    end

    subgraph "Enterprise Integration"
        D[CI/CD Pipeline] -->|Validates messages| A
        E[Microservices] -->|Imports library| A
        F[Developers] -->|Uses CLI| B
        G[Business Users] -->|Uses Desktop| C
    end

    style A fill:#3b82f6,stroke:#fff,stroke-width:3px,color:#fff
    style B fill:#10b981,stroke:#fff,stroke-width:2px,color:#fff
    style C fill:#8b5cf6,stroke:#fff,stroke-width:2px,color:#fff
```

**Workspace layout:**

| Crate | Role |
|-------|------|
| `isoflow-core` | Format detection, validation traits, typed errors—no UI or CLI dependencies |
| `isoflow-cli` | `isoflow validate <file>` with CI-friendly exit codes |
| `isoflow-ui` | Tauri v2 desktop stub for business and operations users |

**Typical CI flow:** pipeline artifact → `isoflow validate` → exit `0` (continue) or `1` (fail job).

---

## ✨ Features

- 🔐 **Privacy-First**: Zero network calls. All validation happens locally.
- ⚡ **Zero-Copy Parsing**: Reuses buffers for maximum performance.
- 🎨 **Beautiful CLI Output**: Color-coded success/error messages.
- 🏢 **Enterprise Architecture**: Clean separation between core, CLI, and UI.
- 🔧 **Extensible**: Easy to add new message formats and validation rules.
- 📦 **CI/CD Ready**: Returns proper exit codes for pipeline integration.

---

## 📦 Installation

### Prerequisites

- Rust toolchain installed via [rustup](https://rustup.rs/)

### Install CLI

```bash
cargo install --path isoflow-cli
```

### Build from Source

```bash
git clone https://github.com/rabbittrix/IsoFlow-rs.git
cd IsoFlow-rs
cargo build --release
```

---

## 🚀 Usage

### Validate a Financial Message

```bash
isoflow validate path/to/message.xml
```

Repository samples:

```bash
isoflow validate test_valid.xml
isoflow validate test_invalid.txt
isoflow validate examples/messages/pacs008-mx.xml
```

### Example Output (Success)

```text
✓ Validation Successful
  Format detected: Iso20022 { message_type: "ISO 20022" }
  File path: message.xml
  Status: Well-formed and structurally valid
```

### Example Output (Error)

```text
✗ Validation Failed
  Error details: Invalid SWIFT MT structure: missing mandatory blocks {1} or {4}
  File path: message.txt
```

### Show Help

```bash
isoflow --help
```

---

## 🔌 Library Integration

Use `isoflow-core` as a library in your Rust projects.

**Add to `Cargo.toml`:**

```toml
[dependencies]
isoflow-core = { path = "../isoflow-core" }
```

**Example Code:**

```rust
use isoflow_core::{BasicValidator, FinancialMessage, Validator};

fn main() {
    let xml_content = r#"<?xml version="1.0"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08">
    <FIToFICstmrCdtTrf>
        <GrpHdr><MsgId>MSG123</MsgId></GrpHdr>
    </FIToFICstmrCdtTrf>
</Document>"#;

    let message = FinancialMessage::detect_format(xml_content).unwrap();
    let validator = BasicValidator;

    match validator.validate(&message) {
        Ok(_) => println!("Valid!"),
        Err(e) => eprintln!("Invalid: {}", e),
    }
}
```

---

## 🦀 Why Rust?

- **Memory Safety Without GC**: No garbage collection pauses, predictable performance.
- **Zero-Cost Abstractions**: High-level ergonomics with low-level performance.
- **Fearless Concurrency**: Safe parallel processing for high-throughput validation.
- **Modern Tooling**: Cargo, clippy, rustfmt for professional development experience.

For financial systems where milliseconds matter and data privacy is non-negotiable, Rust is the ideal choice.

---

## 🗺️ Roadmap

- XSD schema validation for strict ISO 20022 compliance
- MT ↔ MX message conversion
- Batch processing for multiple files
- Complete Tauri desktop UI
- Integration with Kafka for streaming validation
- WebAssembly build for browser-based validation

---

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

For major changes, please open an issue first to discuss what you would like to change.

**Contact:** [rabbittrix@hotmail.com](mailto:rabbittrix@hotmail.com)

---

## 📄 License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

---

## 👨‍💻 Author

**Roberto de Souza**

- 📧 **Email:** [rabbittrix@hotmail.com](mailto:rabbittrix@hotmail.com)
- 🔗 **GitHub:** <https://github.com/rabbittrix>

<div align="center">

Built with ❤️ for the financial engineering community

*Privacy isn't optional—it's mandatory.*

</div>