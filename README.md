# VAJRA `v1.0`

### URL Encryption & Authentication System

VAJRA is a URL encryption and authentication system designed to transform ordinary URLs into long, irregular-looking strings.

Its primary objective is to conceal the original destination and ensure that only someone possessing the correct secret key can successfully authenticate and recover the encrypted URL.

VAJRA is not intended to make encrypted strings impossible to recognize as data. Instead, it aims to prevent the original destination from being exposed or the output from resembling an ordinary web address.

**Note:** If by any chance you are reading this before creating a github repo, then please make sure to create a repo of SHA-1 object format and then use this package (crate). There might be compatibility issue with the SHA-256 object format.

---

## Overview

VAJRA takes an ordinary URL, encrypts it using authenticated encryption, and converts the resulting binary data into a custom textual representation.

**Example input:**

```text
https://example.com/private/page
```

**Illustrative output:**

```text
VJ-7qK#9mTx@4Lp!2Nz$8Wc...
```

_The output above is illustrative and does not represent an actual generated token._

The original URL can only be recovered by providing the correct secret key and successfully passing cryptographic authentication.

## Architecture

VAJRA follows a structured encryption pipeline:

```text
        ORIGINAL URL
              |
              v
       KEY DERIVATION
              |
              v
        AES-256-GCM
          ENCRYPTION
              |
              v
   AUTHENTICATION TAG GENERATION
              |
              v
       BINARY ENCODING
              |
              v
       VAJRA FORMATTING
              |
              v
        VAJRA TOKEN
```

The process combines encryption, authentication, and custom formatting to produce the final token.

## Core Security Design

VAJRA 1.0 is designed around the following cryptographic components:

| Component          | Specification   |
| ------------------ | --------------- |
| Encryption         | AES-256-GCM     |
| Key Derivation     | Scrypt          |
| Salt               | 16 random bytes |
| Nonce              | 12 random bytes |
| Authentication Tag | 16 bytes        |
| Binary Encoding    | Base85          |
| Format Version     | VJ1             |

Every encryption operation generates a fresh random salt and nonce.

The authentication tag ensures that encrypted data cannot be modified without detection. Any incorrect key or modification to the authenticated ciphertext results in authentication failure.

## Token Structure

VAJRA 1.0 uses the following token structure:

```text
VJ1.<SALT>.<NONCE>.<CIPHERTEXT_AND_TAG>
```

**Components:**

- **VJ1:** Identifies the VAJRA format version.
- **SALT:** Random input used during secret key derivation.
- **NONCE:** Unique value used by the encryption algorithm.
- **CIPHERTEXT_AND_TAG:** Contains the encrypted URL and its authentication tag.

The token contains the information required for decryption, except for the secret password.

## Validation

VAJRA implements two validation stages.

**1. Structural Validation**

Checks whether a supplied token follows the expected VAJRA format, including its version identifier, component structure, and encoding.

**2. Cryptographic Validation**

Verifies whether the encrypted data can be successfully authenticated and decrypted using the supplied secret key.

**Expected outcomes:**

| Condition                      | Result  |
| ------------------------------ | ------- |
| Correct format + correct key   | VALID   |
| Correct format + incorrect key | INVALID |
| Random or malformed input      | INVALID |
| Modified ciphertext            | INVALID |
| Modified authentication tag    | INVALID |

A structurally correct token is not necessarily authentic. Only successful cryptographic authentication establishes its validity.

## Design Principles

VAJRA follows several fundamental security principles:

- Never store the secret password alongside encrypted tokens.
- Generate fresh cryptographically secure salts and nonces.
- Never reuse a nonce with the same AES-GCM key.
- Never consider the version prefix proof of authenticity.
- Never accept modified ciphertext or invalid authentication tags.
- Never expose secret keys through logs or error messages.
- Never automatically open decrypted URLs.
- Always display recovered URLs for user inspection.

## Future Direction

VAJRA is envisioned as more than a standalone encryption utility.

Potential future developments include:

- **VAJRA Desktop:** A dedicated interface for encryption, decryption, and validation.
- **VAJRA Clipboard:** Convenient copying of generated tokens.
- **VAJRA Batch:** Support for processing multiple URLs and tokens.
- **VAJRA Versioning:** Future token formats such as VJ2 with backward compatibility.
- **VAJRA Key Management:** Secure secret management, backup, and key rotation.

These features are part of the long-term vision and are not necessarily included in VAJRA 1.0.

## Important Notes

VAJRA encrypts URLs; it does not create clickable hyperlinks.

Generated tokens are plain-text representations of encrypted data. They must be decrypted using the correct secret key before the original URL can be accessed.

VAJRA is designed to conceal destinations and provide cryptographic authenticity. It does not guarantee anonymity, hide the existence of encrypted data, or protect URLs after they have been decrypted.

## VAJRA — Rust Usage Guide

VAJRA is a URL encryption and authentication library written in Rust.

It allows applications to encrypt URLs using a password and generate portable VAJRA tokens. These tokens can later be decrypted using the same password.

### 1. Installation

VAJRA can be included in another Rust project as a Cargo dependency.

#### Option A: Local dependency

If you have VAJRA cloned on your machine, add it to your project's `Cargo.toml`:

```toml
[dependencies]
vajra = { path = "../vajra" }
```

Replace `../vajra` with the actual path to your VAJRA project.

#### Option B: Git dependency

If VAJRA is hosted on GitHub, add:

```toml
[dependencies]
vajra = { git = "https://github.com/Oxideon/vajra" }
```

Replace the repository URL with the actual VAJRA repository.

_Note: A crates.io installation will become available once VAJRA is published._

### 2. Basic Usage

VAJRA currently exposes two primary functions:

- `encrypt_url()` — Encrypts a URL and generates a VAJRA token.
- `decrypt_url()` — Decrypts a VAJRA token and recovers the original URL.

Import them into your Rust application:

```rust
use vajra::{encrypt_url, decrypt_url};
```

### 3. Encrypting a URL

Use `encrypt_url()` to encrypt a URL with a password.

```rust
use vajra::encrypt_url;

fn main() {
    let url = "https://example.com/private";
    let password = "my-secret-password";

    let token = encrypt_url(url, password)
        .expect("URL encryption failed");

    println!("VAJRA Token: {}", token);
}
```

The function returns:

```rust
Result<String, VajraError>
```

A successful operation produces a token similar to:

```text
VJ1.<BASE64_ENCODED_PAYLOAD>
```

The actual token will be different every time, even when the same URL and password are used.

This is because VAJRA generates fresh random salt and nonce values for every encryption operation.

### 4. Decrypting a URL

Use `decrypt_url()` to recover the original URL.

```rust
use vajra::decrypt_url;

fn main() {
    let token = "VJ1.<BASE64_ENCODED_PAYLOAD>";
    let password = "my-secret-password";

    let url = decrypt_url(token, password)
        .expect("URL decryption failed");

    println!("Original URL: {}", url);
}
```

The function returns:

```rust
Result<String, VajraError>
```

The supplied password must be the same password used during encryption.

If the password is incorrect or the token has been modified, authentication fails.

### 5. Complete Encryption and Decryption Example

The following example demonstrates a complete encryption and decryption workflow.

```rust
use vajra::{encrypt_url, decrypt_url};

fn main() {
    let original_url = "https://example.com/private";
    let password = "my-secret-password";

    // Encrypt the URL.
    let token = match encrypt_url(original_url, password) {
        Ok(token) => token,
        Err(error) => {
            eprintln!("Encryption failed: {}", error);
            return;
        }
    };

    println!("Generated token: {}", token);

    // Decrypt the token.
    let decrypted_url = match decrypt_url(&token, password) {
        Ok(url) => url,
        Err(error) => {
            eprintln!("Decryption failed: {}", error);
            return;
        }
    };

    println!("Recovered URL: {}", decrypted_url);

    assert_eq!(original_url, decrypted_url);
}
```

### 6. Error Handling

VAJRA exposes a custom error type named `VajraError`.

Import it using:

```rust
use vajra::VajraError;
```

The current error variants are:

| Error                        | Description                                                                         |
| ---------------------------- | ----------------------------------------------------------------------------------- |
| `InvalidToken`               | The supplied token has an invalid structure.                                        |
| `UnsupportedVersion`         | The token uses an unsupported format version.                                       |
| `AuthenticationFailed`       | Authentication failed, possibly because of an incorrect password or modified token. |
| `InvalidUrl`                 | The supplied URL is invalid or unsupported.                                         |
| `EncodingError(String)`      | An encoding or decoding operation failed.                                           |
| `CryptographicError(String)` | A cryptographic operation failed.                                                   |

You can handle individual errors using pattern matching:

```rust
use vajra::{decrypt_url, VajraError};

fn main() {
    let token = "VJ1.<BASE64_ENCODED_PAYLOAD>";
    let password = "my-secret-password";

    match decrypt_url(token, password) {
        Ok(url) => {
            println!("Decrypted URL: {}", url);
        }

        Err(VajraError::AuthenticationFailed) => {
            println!("Incorrect password or authentication failure.");
        }

        Err(VajraError::InvalidToken) => {
            println!("The supplied token is invalid.");
        }

        Err(VajraError::UnsupportedVersion) => {
            println!("Unsupported VAJRA token version.");
        }

        Err(error) => {
            println!("An error occurred: {}", error);
        }
    }
}
```

### 7. URL Requirements

VAJRA currently accepts absolute URLs using:

- HTTP
- HTTPS

Examples:

```text
https://example.com
http://example.com
https://example.com/private/resource?id=123
https://subdomain.example.com/path
```

Unsupported examples:

```text
ftp://example.com
not-a-url
example.com
```

URL validation happens before encryption and after decryption.

### 8. Security Considerations

A few important things to understand when integrating VAJRA:

**Password management**

- Use strong, unpredictable passwords.
- Never hardcode production passwords in source code.
- Avoid logging passwords or other sensitive key material.
- Store passwords securely if your application needs to retain them.

**Token management**

- Treat generated tokens as sensitive data.
- Avoid exposing tokens in application logs or analytics.
- Anyone possessing the correct password and token can recover the original URL.

**Authentication**

VAJRA uses authenticated encryption with AES-256-GCM. Modifications to authenticated ciphertext or metadata are detected during decryption.

However, VAJRA does not provide user identity verification, authorization, or access control by itself.

### 9. Current API Reference

| Function                       | Description             | Return type                  |
| ------------------------------ | ----------------------- | ---------------------------- |
| `encrypt_url(url, password)`   | Encrypts a URL.         | `Result<String, VajraError>` |
| `decrypt_url(token, password)` | Decrypts a VAJRA token. | `Result<String, VajraError>` |

Both functions are currently synchronous.

---

**VAJRA**

A cross-platform URL encryption and authentication library written in Rust.

---

**VAJRA — Conceal the destination. Authenticate the data.**
