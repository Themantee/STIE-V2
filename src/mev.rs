use crate::decode::DecodedTx;

#[derive(Debug)]
pub enum MevLabel {
    Normal,
    SandwichVictim,
    SandwichAttacker,
}

pub fn analyze(tx: &DecodedTx) -> MevLabel {
    if tx.programs.iter().any(|p| p.contains("Raydium")) {
        MevLabel::SandwichVictim
    } else {
        MevLabel::Normal
    }
}
