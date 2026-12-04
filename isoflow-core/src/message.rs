//! Financial message domain model and lightweight format detection.

use serde::{Deserialize, Serialize};

use crate::error::IsoFlowError;

/// ISO 20022 XML payload (generic XML financial message, not classified as MX).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Iso20022Message {
    /// Raw message text as received.
    pub payload: String,
}

/// SWIFT MT (traditional FIN) message with block structure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MtMessage {
    /// Raw message text as received.
    pub payload: String,
}

/// ISO 20022 MX (XML) message, typically SWIFT MX with ISO 20022 namespace markers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MxMessage {
    /// Raw message text as received.
    pub payload: String,
}

/// Supported financial message formats handled by IsoFlow-rs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FinancialMessage {
    /// Generic ISO 20022 XML (heuristic classification).
    Iso20022(Iso20022Message),
    /// SWIFT MT (blocks `{1:` … `{4:` …).
    MtMessage(MtMessage),
    /// ISO 20022 MX XML (namespace / envelope heuristics).
    MxMessage(MxMessage),
}

impl FinancialMessage {
    /// Classifies raw message text using conservative, local heuristics only.
    ///
    /// No network access or external schema catalogs are used.
    pub fn detect_format(input: &str) -> Result<Self, IsoFlowError> {
        let payload = input.trim();
        if payload.is_empty() {
            return Err(IsoFlowError::UnsupportedFormat(
                "message payload is empty".to_owned(),
            ));
        }

        if looks_like_mt(payload) {
            return Ok(Self::MtMessage(MtMessage {
                payload: payload.to_owned(),
            }));
        }

        if looks_like_xml(payload) {
            if looks_like_mx(payload) {
                return Ok(Self::MxMessage(MxMessage {
                    payload: payload.to_owned(),
                }));
            }
            return Ok(Self::Iso20022(Iso20022Message {
                payload: payload.to_owned(),
            }));
        }

        Err(IsoFlowError::UnsupportedFormat(
            "unable to classify payload as MT, MX, or ISO 20022 XML".to_owned(),
        ))
    }

    /// Returns the underlying payload regardless of variant.
    #[must_use]
    pub fn payload(&self) -> &str {
        match self {
            Self::Iso20022(message) => &message.payload,
            Self::MtMessage(message) => &message.payload,
            Self::MxMessage(message) => &message.payload,
        }
    }
}

fn looks_like_xml(payload: &str) -> bool {
    payload.starts_with('<') || payload.starts_with("<?xml")
}

fn looks_like_mt(payload: &str) -> bool {
    payload.starts_with('{') || payload.contains("{1:")
}

fn looks_like_mx(payload: &str) -> bool {
    const MX_MARKERS: &[&str] = &[
        "urn:iso:std:iso:20022",
        ":Document>",
        "<AppHdr",
        "<Document",
        "BizMsgEnvlp",
    ];

    MX_MARKERS.iter().any(|marker| payload.contains(marker))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mt_by_block_one() {
        let raw = "{1:F01BANKAAAAXXXX0000000000}{4:\n:20:REF\n-}";
        let message = FinancialMessage::detect_format(raw).expect("MT should be detected");
        assert!(matches!(message, FinancialMessage::MtMessage(_)));
    }

    #[test]
    fn detects_mx_by_namespace() {
        let raw = r#"<?xml version="1.0"?><Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08"></Document>"#;
        let message = FinancialMessage::detect_format(raw).expect("MX should be detected");
        assert!(matches!(message, FinancialMessage::MxMessage(_)));
    }

    #[test]
    fn detects_generic_iso20022_xml() {
        let raw = r#"<FinancialMessage><Id>1</Id></FinancialMessage>"#;
        let message = FinancialMessage::detect_format(raw).expect("XML should be detected");
        assert!(matches!(message, FinancialMessage::Iso20022(_)));
    }
}