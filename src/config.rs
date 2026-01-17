use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

pub struct Config {
    pub rpc_ws: String,
    pub target_wallets: Vec<Pubkey>,
}

impl Config {
    pub fn load() -> Self {
        Self {
            rpc_ws: "wss://api.mainnet-beta.solana.com/".into(),
            target_wallets: vec![
                Pubkey::from_str("TARGET_WALLET_HERE").unwrap()
            ],
        }
    }
}
