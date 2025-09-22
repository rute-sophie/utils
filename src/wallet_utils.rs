
use bs58;
use solana_client::rpc_client::RpcClient;
use solana_program::system_instruction::transfer;
use solana_sdk::system_program;
use solana_sdk::{
    message::Message,
    pubkey::Pubkey,
    signature::{Keypair, Signer, read_keypair_file},
    transaction::Transaction,
};
use std::io::{self, BufRead};
use std::str::FromStr;

const RPC_URL: &str = "https://api.devnet.solana.com";

pub fn keygen() {
    let kp = Keypair::new();
    println!(
        "You've generated a new Solana wallet: {}",
        kp.pubkey().to_string()
    );
    println!("");
    println!("To save your wallet, copy and paste the following into a JSON file:");
    println!("{:?}", kp.to_bytes());
}

pub fn airdop(wallet: &Pubkey) {
    let client = RpcClient::new(RPC_URL);
    match client.request_airdrop(wallet, 2_000_000_000u64) {
        Ok(s) => {
            println!("Success! check out your TX here:");
            println!(
                "https://explorer.solana.com/tx/{}?cluster=devnet",
                s.to_string()
            );
        }
        Err(e) => println!("Oops,something went wrong: {}", e.to_string()),
    };
}
pub fn transfer_sol() {
    let keypair = read_keypair_file("temp-dev-wallet.json").expect("Couldn't find wallet file");
    let to_pubkey = Pubkey::from_str("Dgk7xS2rwTyPEEs9bR9fX2GEC21u31TrnBLEYFgFhKGe").unwrap();
    let rpc_client = RpcClient::new(RPC_URL);
    let recent_blockhash = rpc_client
        .get_latest_blockhash()
        .expect("Failed to get recent blockhash");

    let balance = rpc_client
        .get_balance(&keypair.pubkey())
        .expect("Failed to get balance");

    let message = Message::new_with_blockhash(
        &[transfer(&keypair.pubkey(), &to_pubkey, balance)],
        Some(&keypair.pubkey()),
        &recent_blockhash,
    );

    let fee = rpc_client
        .get_fee_for_message(&message)
        .expect("Failed to get fee calculator");

    let transaction = Transaction::new_signed_with_payer(
        &[transfer(&keypair.pubkey(), &to_pubkey, balance - fee)],
        Some(&keypair.pubkey()),
        &vec![&keypair],
        recent_blockhash,
    );

    let signature = rpc_client
        .send_and_confirm_transaction(&transaction)
        .expect("Failed to send transaction");
    println!(
        "Success! Check out your TX here: https://explorer.solana.com/tx/{}/?cluster=devnet",
        signature
    );
}

pub fn base58_to_wallet(wallet: &String) {
    println!("Your wallet file is:");
    let wallet = bs58::decode(wallet).into_vec().unwrap();
    println!("{:?}", wallet);
}

pub fn wallet_to_base58(wallet: &String) {
    let wallet = wallet
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|s| s.trim().parse::<u8>().unwrap())
        .collect::<Vec<u8>>();
    println!("Your private key is:");
    let base58 = bs58::encode(wallet).into_string();
    println!("{:?}", base58);
}
