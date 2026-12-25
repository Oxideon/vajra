# VAJRA

### URL Encryption & Authentication System

VAJRA is a URL encryption and authentication system designed to transform ordinary URLs into long, irregular-looking strings.

Its primary objective is to conceal the original destination and ensure that only someone possessing the correct secret key can successfully authenticate and recover the encrypted URL.

VAJRA is not intended to make encrypted strings impossible to recognize as data. Instead, it aims to prevent the original destination from being exposed or the output from resembling an ordinary web address.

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

---

**VAJRA — Conceal the destination. Authenticate the data.**
