use bip39::Mnemonic;
use std::io::{self, Write};
use sha2::{Sha256, Digest};
use rand::RngCore;

fn main() {
    println!("BIP39 24-Word Mnemonic Generator");
    println!("=================================");
    println!("Combines your input with CPU entropy\n");
    
    print!("Enter your entropy (any text or data): ");
    io::stdout().flush().unwrap();
    
    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input).unwrap();
    
    // Generate 32 bytes of random entropy from CPU
    let mut cpu_entropy = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut cpu_entropy);
    
    // Combine user input with CPU entropy using SHA-256
    let mut hasher = Sha256::new();
    hasher.update(user_input.as_bytes());
    hasher.update(&cpu_entropy);
    let combined_entropy = hasher.finalize();
    
    // Create mnemonic from combined entropy
    match Mnemonic::from_entropy(&combined_entropy) {
        Ok(mnemonic) => {
            println!("\n24-Word Mnemonic:");
            println!("{}\n", mnemonic);
            println!("Combined Entropy (hex): {}\n", hex::encode(&combined_entropy));
        }
        Err(e) => println!("Error creating mnemonic: {}\n", e),
    }
}
