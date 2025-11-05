// Script class definitions for P2P protocol
// Placeholder for script classification

#[derive(Debug, Clone, PartialEq)]
pub enum ScriptClass {
    PubKey,
    PubKeyHash,
    ScriptHash,
    MultiSig,
    NullData,
    NonStandard,
}

impl ScriptClass {
    pub fn from_script(script: &[u8]) -> Self {
        // Basic script classification logic
        // In real implementation, parse the script and classify
        if script.is_empty() {
            ScriptClass::NullData
        } else {
            ScriptClass::NonStandard
        }
    }

    pub fn is_standard(&self) -> bool {
        !matches!(self, ScriptClass::NonStandard)
    }
}
