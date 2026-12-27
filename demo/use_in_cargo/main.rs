use std::error::Error;
use vajra::{decrypt_url, encrypt_url};

fn main() -> Result<(), Box<dyn Error>> {
    // The URL we want to protect.
    let original_url = "https://example.com/private/dashboard";

    // The password used for encryption and decryption.
    let password = "my-demo-password";

    println!("Original URL: {original_url}");

    // Encrypt the URL.
    let token = encrypt_url(original_url, password)?;

    println!("\nGenerated VAJRA token:");
    println!("{token}");

    // Decrypt the token.
    let decrypted_url = decrypt_url(&token, password)?;

    println!("\nDecrypted URL:");
    println!("{decrypted_url}");

    // Verify that the original URL was recovered.
    assert_eq!(original_url, decrypted_url);

    println!("\nVAJRA demonstration completed successfully!");

    Ok(())
}
