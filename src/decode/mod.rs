pub mod system;
pub mod spl;
pub mod raydium;
pub mod jupiter;

use solana_transaction_status::EncodedConfirmedTransactionWithStatusMeta;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;

pub struct DecodedTx {
    pub wallets: Vec<Pubkey>,
    pub programs: Vec<String>,
}

pub async fn decode_transaction(sig: &str) -> anyhow::Result<DecodedTx> {
    let rpc = RpcClient::new("https://api.mainnet-beta.solana.com");
    let tx: EncodedConfirmedTransactionWithStatusMeta =
        rpc.get_transaction(sig, solana_transaction_status::UiTransactionEncoding::Json)?;

    let mut wallets = vec![];
    let mut programs = vec![];

    if let Some(msg) = tx.transaction.transaction.message() {
        for acc in msg.account_keys.iter() {
            wallets.push(*acc);
        }
        for ix in msg.instructions.iter() {
            programs.push(ix.program_id.to_string());
        }
    }

    Ok(DecodedTx { wallets, programs })
}
