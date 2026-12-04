//! Validation trait and default structural validators.

use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::error::IsoFlowError;
use crate::message::FinancialMessage;

/// Validates a [`FinancialMessage`] according to implementation-specific rules.
pub trait Validator {
    /// Runs validation for the given message.
    fn validate(&self, message: &FinancialMessage) -> Result<(), IsoFlowError>;
}

/// Default validator: well-formed XML and basic SWIFT MT block checks.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BasicValidator;

impl Validator for BasicValidator {
    fn validate(&self, message: &FinancialMessage) -> Result<(), IsoFlowError> {
        match message {
            FinancialMessage::Iso20022(_) | FinancialMessage::MxMessage(_) => {
                validate_xml_well_formed(message.payload())?;
            }
            FinancialMessage::MtMessage(_) => {
                validate_mt_blocks(message.payload())?;
            }
        }

        // TODO: Plug ISO 20022 XSD validation here (local schema cache, per-message definition).
        Ok(())
    }
}

impl BasicValidator {
    /// Detects the message format and validates it in one step.
    pub fn validate_payload(&self, input: &str) -> Result<FinancialMessage, IsoFlowError> {
        let message = FinancialMessage::detect_format(input)?;
        self.validate(&message)?;
        Ok(message)
    }
}

/// Confirms XML is well-formed by streaming events with a reused read buffer.
fn validate_xml_well_formed(xml: &str) -> Result<(), IsoFlowError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut buffer = Vec::new();
    let mut element_depth = 0u32;

    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Eof) => break,
            Ok(Event::Start(_)) => {
                element_depth = element_depth.saturating_add(1);
                buffer.clear();
            }
            Ok(Event::End(_)) => {
                if element_depth == 0 {
                    buffer.clear();
                    return Err(IsoFlowError::XmlParsing(
                        "unexpected closing element in XML document".to_owned(),
                    ));
                }
                element_depth -= 1;
                buffer.clear();
            }
            Ok(Event::Empty(_) | Event::Text(_) | Event::CData(_)) => {
                buffer.clear();
            }
            Ok(_) => {
                buffer.clear();
            }
            Err(error) => {
                buffer.clear();
                return Err(IsoFlowError::XmlParsing(error.to_string()));
            }
        }
    }

    if element_depth != 0 {
        return Err(IsoFlowError::XmlParsing(
            "unclosed XML element(s) at end of document".to_owned(),
        ));
    }

    Ok(())
}

/// Checks presence and ordering of SWIFT MT basic header block `{1:` and text block `{4:`.
fn validate_mt_blocks(mt: &str) -> Result<(), IsoFlowError> {
    let block_1 = mt.find("{1:");
    let block_4 = mt.find("{4:");

    match (block_1, block_4) {
        (Some(start_1), Some(start_4)) if start_1 < start_4 => Ok(()),
        (Some(_), Some(_)) => Err(IsoFlowError::ValidationFailed(
            "SWIFT MT block `{4:` must appear after block `{1:`".to_owned(),
        )),
        (None, _) => Err(IsoFlowError::ValidationFailed(
            "SWIFT MT message is missing basic header block `{1:`".to_owned(),
        )),
        (_, None) => Err(IsoFlowError::ValidationFailed(
            "SWIFT MT message is missing text block `{4:`".to_owned(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::{Iso20022Message, MtMessage};

    #[test]
    fn rejects_malformed_xml() {
        let message = FinancialMessage::Iso20022(Iso20022Message {
            payload: "<root><unclosed>".to_owned(),
        });
        let error = BasicValidator
            .validate(&message)
            .expect_err("malformed XML should fail");
        assert!(matches!(error, IsoFlowError::XmlParsing(_)));
    }

    #[test]
    fn rejects_mt_missing_block_four() {
        let message = FinancialMessage::MtMessage(MtMessage {
            payload: "{1:F01BANKAAAAXXXX0000000000}".to_owned(),
        });
        let error = BasicValidator
            .validate(&message)
            .expect_err("MT without block 4 should fail");
        assert!(matches!(error, IsoFlowError::ValidationFailed(_)));
    }

    #[test]
    fn accepts_minimal_mt_blocks() {
        let message = FinancialMessage::MtMessage(MtMessage {
            payload: "{1:F01BANKAAAAXXXX0000000000}{4:\n:20:REF\n-}".to_owned(),
        });
        BasicValidator.validate(&message).expect("valid MT blocks");
    }
}