use solana_sdk::{
    signature::{Keypair, Signer},
    pubkey::Pubkey,
};
use solana_client::rpc_client::RpcClient;
use std::error::Error;

const SOLANA_MAINNET_URL: &str = "https://api.mainnet-beta.solana.com";

fn main() -> Result<(), Box<dyn Error>> {
    println!("Starting DeFi-KRW Solana Wallet Demo...");

    let wallet = create_wallet();
    println!("---------------------------------------------------");
    println!("Generated New Wallet");
    println!("Public Key (Address): {}", wallet.pubkey());
    println!("---------------------------------------------------");
    println!("Secret Key: {:?}", wallet.to_bytes()); 
    println!("---------------------------------------------------");

    check_mainnet_connection(&wallet.pubkey())?;

    Ok(())
}

fn create_wallet() -> Keypair {
    Keypair::new()
}

fn check_mainnet_connection(pubkey: &Pubkey) -> Result<(), Box<dyn Error>> {
    println!("Connecting to Solana Mainnet Beta...");
    let client = RpcClient::new(SOLANA_MAINNET_URL);

    let version = client.get_version()?;
    println!("Connected! Node Version: {}", version.solana_core);

    let balance = client.get_balance(pubkey)?;
    let sol_balance = balance as f64 / 1_000_000_000.0;

    println!("Wallet Balance: {} SOL", sol_balance);
    println!("---------------------------------------------------");

    Ok(())
}
