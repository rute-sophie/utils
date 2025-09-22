use std::{path::PathBuf, process::exit, str::FromStr};

use clap::{Parser, Subcommand, command};
use solana_sdk::pubkey::Pubkey;

use crate::wallet_utils::{airdop, base58_to_wallet, keygen, wallet_to_base58};

mod wallet_utils;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Optional name to operate on
    //name: Option<String>,

    /// Sets a custom config file
    //#[arg(short, long, value_name = "FILE")]
    //config: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Creates a new keypair.
    Keygen,

    /// Airdrops SOL tokens to an address
    Airdrop {
        /// Receiving wallet
        #[arg(short, long)]
        wallet: String,
    },
    /// Convert base58 wallet to bytes
    Base58ToWallet {
        /// Wallet to be converted
        #[arg(short, long)]
        wallet: String,
    },
    /// Convert bytes wallet to base 58
    ByteToBase58 {
        /// Wallet to be converted
        #[arg(short, long)]
        wallet: String,
    },
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let cli = Cli::parse();

    // You can check the value provided by positional arguments, or option arguments
    //if let Some(name) = cli.name.as_deref() {
    //   println!("Value for name: {name}");
    //}
    /*
        if let Some(config_path) = cli.config.as_deref() {
            println!("Value for config: {}", config_path.display());
        }

        // You can see how many times a particular flag or argument occurred
        // Note, only flags can have multiple occurrences
        match cli.debug {
            0 => println!("Debug mode is off"),
            1 => println!("Debug mode is kind of on"),
            2 => println!("Debug mode is on"),
            _ => println!("Don't be crazy"),
        }
    */
    // You can check for the existence of subcommands, and if found use their
    // matches just as you would the top level cmd
    let res = match &cli.command {
        Some(Commands::Keygen) => {
            keygen();
            Ok(())
        }
        Some(Commands::Airdrop { wallet }) => {
            let wallet = Pubkey::from_str(wallet).unwrap_or_else(|_| {
                eprintln!("Invalid pubkey for 'wallet' = [{:}]", wallet);
                exit(1)
            });

            airdop(&wallet);

            //println!("Success airdropped to wallet - {:}", wallet.to_string());

            Ok(())
        }
        Some(Commands::Base58ToWallet { wallet }) => {
            base58_to_wallet(wallet);
            Ok(())
        }
        Some(Commands::ByteToBase58 { wallet }) => {
            wallet_to_base58(wallet);
            Ok(())
        }
        None => Err(" Invalid command"),
    };

    // match res {
    //     Err(msg) => println!("Error parsing command: {:}", msg),
    //    Ok(()) => {}
    //};

    Ok(())
}
