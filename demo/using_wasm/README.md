# VAJRA — WebAssembly Integration

VAJRA is a Rust-based URL encryption and authentication library with WebAssembly support, enabling its cryptographic functionality to be used in JavaScript and TypeScript applications.

This guide explains how to integrate the precompiled VAJRA WebAssembly package into an existing frontend project.

The VAJRA repository includes a prebuilt `pkg/` directory containing the JavaScript bindings and WebAssembly binary. Developers can use these files directly without installing Rust or compiling the library themselves.

## Table of Contents

- [Requirements](#requirements)
- [Getting the VAJRA Package](#getting-the-vajra-package)
- [Frontend Integration](#frontend-integration)
- [Initializing WebAssembly](#initializing-webassembly)
- [Using VAJRA](#using-vajra)
- [Next.js Integration](#nextjs-integration)
- [Security Considerations](#security-considerations)
- [Troubleshooting](#troubleshooting)

---

## Requirements

VAJRA WebAssembly integration requires:

- An existing JavaScript or TypeScript project.
- A modern browser with WebAssembly support.
- A frontend build environment capable of handling WebAssembly assets.

No Rust toolchain, Cargo installation, or WebAssembly compilation tools are required for normal usage.

## Getting the VAJRA Package

Clone the official VAJRA repository:

```bash
git clone https://github.com/Oxideon/vajra.git
```

Alternatively, download the repository as a ZIP archive from GitHub.

The repository contains the precompiled WebAssembly package:

```text
vajra/
└── pkg/
    ├── vajra.js
    ├── vajra_bg.wasm
    ├── vajra.d.ts
    ├── vajra_bg.wasm.d.ts
    └── package.json
```

Actual generated filenames may vary between releases.

The `pkg/` directory contains everything required to use VAJRA from a compatible frontend application.

## Frontend Integration

Copy the entire `pkg/` directory into your frontend project.

For example, consider an existing frontend project:

```text
my-frontend/
├── app/
├── components/
├── public/
├── src/
├── package.json
└── tsconfig.json
```

Create a directory for VAJRA:

```bash
mkdir -p src/lib/vajra
```

Copy the generated package:

```bash
cp -R /path/to/vajra/pkg/. src/lib/vajra/
```

After integration, the project structure should look like:

```text
my-frontend/
├── app/
├── components/
├── public/
├── src/
│   └── lib/
│       └── vajra/
│           ├── vajra.js
│           ├── vajra_bg.wasm
│           ├── vajra.d.ts
│           ├── vajra_bg.wasm.d.ts
│           └── package.json
├── package.json
└── tsconfig.json
```

Keep all generated files together. The JavaScript bindings depend on the corresponding WebAssembly binary.

## Initializing WebAssembly

VAJRA must be initialized before its exported functions are called.

Import the initialization function from the generated JavaScript bindings:

```javascript
import init from "./lib/vajra/vajra.js";
```

Initialize the module:

```javascript
await init();
```

The initialization process loads the associated WebAssembly binary and prepares the exported Rust functions for JavaScript execution.

Initialization should be completed before performing any VAJRA cryptographic operations.

## Using VAJRA

Once initialized, the exported VAJRA functions can be imported and used directly.

### JavaScript Example

The following example illustrates the expected integration pattern:

```javascript
import init, { encrypt_url, decrypt_url } from "./lib/vajra/vajra.js";

async function main() {
    await init();

    const url = "https://example.com/private/resource";
    const secret = "your-secret-key";

    // Encrypt the URL
    const token = encrypt_url(url, secret);

    console.log("Encrypted token:", token);

    // Decrypt the token
    const originalUrl = decrypt_url(token, secret);

    console.log("Original URL:", originalUrl);
}

main().catch(console.error);
```

**Note:** The function names, argument order, and return types above are illustrative. Refer to the generated `vajra.d.ts` file included in the `pkg/` directory for the exact exported API of your VAJRA version.

### TypeScript Example

VAJRA also supports TypeScript projects through the generated declaration files.

```typescript
import init, { encrypt_url, decrypt_url } from "./lib/vajra/vajra.js";

async function main(): Promise<void> {
    await init();

    const url: string = "https://example.com/private/resource";
    const secret: string = "your-secret-key";

    const token = encrypt_url(url, secret);

    console.log("Encrypted token:", token);

    const originalUrl = decrypt_url(token, secret);

    console.log("Decrypted URL:", originalUrl);
}

main().catch(console.error);
```

The generated TypeScript declarations provide type information for the exported functions.

Always consult `vajra.d.ts` for the actual API signatures.

---

## Next.js Integration

VAJRA can be integrated into an existing Next.js application.

Because the provided WebAssembly package uses browser-compatible bindings, initialization should happen on the client side.

### 1. Create a VAJRA utility

Create the following file:

```text
src/lib/vajra.ts
```

Example implementation:

```typescript
"use client";

import init, * as vajra from "./vajra/vajra.js";

let initializationPromise: Promise<unknown> | null = null;

export async function initializeVajra(): Promise<void> {
    if (!initializationPromise) {
        initializationPromise = init();
    }

    try {
        await initializationPromise;
    } catch (error) {
        initializationPromise = null;
        throw error;
    }
}
```

This ensures that the WebAssembly module is initialized only once during normal application use.

### 2. Create application-level functions

Expose convenient wrappers for the VAJRA operations:

```typescript
export async function encryptUrl(url: string, secret: string) {
    await initializeVajra();

    return vajra.encrypt_url(url, secret);
}

export async function decryptUrl(token: string, secret: string) {
    await initializeVajra();

    return vajra.decrypt_url(token, secret);
}
```

Replace the illustrative function names with the actual exports provided by VAJRA.

### 3. Use VAJRA in a client component

```tsx
"use client";

import { useState } from "react";
import { encryptUrl, decryptUrl } from "@/lib/vajra";

export default function VajraExample() {
    const [url, setUrl] = useState("");
    const [token, setToken] = useState("");
    const [result, setResult] = useState("");

    async function handleEncryption() {
        try {
            const encrypted = await encryptUrl(url, "your-secret-key");

            setToken(encrypted);
        } catch (error) {
            console.error("Encryption failed:", error);
        }
    }

    async function handleDecryption() {
        try {
            const decrypted = await decryptUrl(token, "your-secret-key");

            setResult(decrypted);
        } catch (error) {
            console.error("Decryption failed:", error);
        }
    }

    return (
        <main>
            <h1>VAJRA WebAssembly Demo</h1>

            <input
                value={url}
                onChange={(event) => setUrl(event.target.value)}
                placeholder="Enter a URL"
            />

            <button onClick={handleEncryption}>Encrypt URL</button>

            <p>{token}</p>

            <button onClick={handleDecryption}>Decrypt Token</button>

            <p>{result}</p>
        </main>
    );
}
```

This example demonstrates the integration pattern. Adapt the API calls to the actual exported functions and return types.

### Next.js Deployment Notes

When deploying a Next.js application using VAJRA:

- Ensure the generated `.wasm` file is included in the build output.
- Ensure the browser can access the WebAssembly binary.
- Configure the hosting environment to serve `.wasm` files with the `application/wasm` MIME type.
- Avoid initializing browser-targeted WebAssembly during server-side rendering.
- Test the production build rather than relying exclusively on the development server.

---

## Security Considerations

VAJRA provides cryptographic operations, but its security also depends on how an application integrates and manages its secrets.

### Secret Management

Never hardcode a private application-wide secret into frontend JavaScript.

Browser-delivered JavaScript and its runtime data are accessible to users. Any shared secret embedded in a frontend application should be considered exposed.

For applications requiring a server-controlled secret, perform the relevant cryptographic operations on the backend.

Client-side integration is appropriate when the user supplies and controls their own secret.

### Token Validation

Do not assume that an encrypted-looking token is valid.

Always use VAJRA's authentication and decryption functionality to validate tokens. Incorrect secrets, malformed tokens, and modified ciphertext must be treated as failures.

### HTTPS

Use HTTPS when transmitting tokens or sensitive application data over a network.

### Error Handling

Handle encryption, authentication, and decryption failures explicitly.

Avoid exposing sensitive cryptographic implementation details or secret values in application logs.

---

## Troubleshooting

### WebAssembly initialization fails

Verify that:

- The generated `.wasm` file exists.
- The JavaScript bindings are present.
- The WASM binary is accessible to the browser.
- The frontend build system correctly handles WebAssembly assets.

### WebAssembly MIME type error

If the browser reports an error involving `WebAssembly.instantiateStreaming`, check that your server serves the binary with:

```text
application/wasm
```

### Unable to import VAJRA functions

Inspect the generated declaration file:

```bash
cat src/lib/vajra/vajra.d.ts
```

Ensure that the imported function names match the actual exports.

### Functions fail at runtime

Verify that:

- The WASM module was initialized successfully.
- The correct argument types are being passed.
- The frontend is using the matching JavaScript and WASM files.
- Errors returned by VAJRA are handled appropriately.

---

## Summary

Integrating VAJRA into a frontend application does not require compiling the Rust source code.

The official repository provides a precompiled WebAssembly package that can be copied directly into an existing JavaScript or TypeScript project.

The integration process is straightforward:

1. Obtain the VAJRA repository.
2. Copy the `pkg/` directory into the frontend project.
3. Import the generated JavaScript bindings.
4. Initialize the WebAssembly module.
5. Use the exported VAJRA functions.

This provides frontend developers with access to VAJRA's Rust implementation through WebAssembly without requiring a separate JavaScript implementation of its cryptographic functionality.

---

**VAJRA — URL Encryption & Authentication System**

Developed as part of Oxideon.

Repository: https://github.com/Oxideon/vajra
