# RHKV v1

One local file contains two wrapped copies of a random 256-bit data key and an authenticated encrypted stream. This application-specific framing uses RustCrypto primitives and the library's STREAM construction. It has not had independent review. Integer fields outside STREAM are unsigned little-endian. Offsets below are decimal.

| Offset | Bytes | Content |
|---|---|---|
| 0 | 8 | ASCII RHKV, version byte 1, three zero bytes |
| 8 | 16 | Random vault ID |
| 24 | 4 | Argon2id memory in KiB, exactly 65536 |
| 28 | 4 | Iterations, 3 through 6 |
| 32 | 16 | Random password salt |
| 48 | 24 + 48 | Password wrap nonce and authenticated ciphertext |
| 120 | 24 + 48 | Recovery wrap nonce and authenticated ciphertext |
| 192 | 4 | Entry count, maximum 4096 |
| 196 | 19 | Random STREAM prefix |
| 215 | variable | Encrypted metadata, encrypted contents and final tag |

The operating system supplies randomness through getrandom. Passphrases are exact UTF-8, 12–1024 bytes, no normalization. Argon2id v19 uses one lane and 32 output bytes. Creation times a three-pass synthetic derivation and scales toward 350 ms, bounded to 3–6 passes. Memory stays fixed for mobile compatibility. Expensive passwords still matter. A random 32-byte recovery key renders as 64 hex characters. Decoding trims surrounding whitespace.

Each slot uses XChaCha20-Poly1305, an independent wrapping key and a fresh random 24-byte nonce. Slot ciphertext is the encrypted data key plus a 16-byte tag. Password AAD is header bytes [0,48) followed by ASCII password. Recovery AAD is bytes [0,24) followed by ASCII recovery. The latter uses the decoded high-entropy recovery key directly. Neither slot depends on a mutable count. Every stream frame authenticates **all 215 header bytes**, including both slots, as AAD. Even a damaged unused slot invalidates the stream.

Use aead 0.5.2 EncryptorBE32 and DecryptorBE32 with XChaCha20Poly1305. The library appends a four-byte big-endian position and a one-byte final flag to the prefix. Every rewrite generates a new prefix. For each entry, encrypt a 264-byte metadata frame with encrypt_next. Its plaintext consists of an eight-byte length bounded by 1 TiB, a one-byte name length, 1–255 UTF-8 name bytes and zero padding. Reject control characters, path separators, reserved names, invalid padding and exact duplicates. Follow with as many 65536-byte chunks as needed, shortening the last chunk to the exact remainder. No chunks for empty files. Each frame adds 16 bytes. Finish even an empty vault with encrypt_last on empty plaintext. Require decrypt_last and EOF. Reject exhausted counters. The encrypted metadata frames constitute the index. No index file or sidecar keys exist.

The header, count, total length, filesystem metadata, vault location and update times remain observable. The format does not resist wholesale rollback, destruction or replay of a previous valid copy. Rewrapping keeps the data key. An old key slot plus its old credential can still expose that key, including for later data. For suspected compromise start a **new vault** and migrate files on a trusted system.

## Storage behavior

Reading validates the header before invoking Argon2. Memory is bounded by the KDF, two chunk buffers, the bounded index and library overhead. Opening reads all frames. Export verifies the current stream first, authenticates it again while writing private staging and publishes without clobbering only after the final tag. Import and rotation acquire a nonblocking file lock, compare the generation, re-encrypt into a sibling temporary file, sync and replace. On Unix the parent is synced too. Failure after a rename can mean the new file is already visible. Reopen before retrying. Backup copies ciphertext and verifies the staged copy. Restore uses the same operation in the other direction.

Use a private local directory under sole control. Paths are checked component by component for links and parent traversal. This is not a race-proof sandbox against concurrent malicious renames, bind mounts or compromised storage providers. Do not use shared writable trees. Filesystems may lack locking, durable rename or directory sync. Hard termination may leave temporary files, including plaintext during export. Do not assume secure erasure. Full scans and full rewrites are O(vault size). The desktop runs vault operations in one background job with cancellation checkpoints. Large operations can still exceed the selected deadline. Explicit migration uses the same v1 layout, fresh keys and a full authenticated readback. See [recovery](RECOVERY.md).
