# FileFusion — Security Malformed Fixture Corpus

**Requirement ID:** `NFR-SEC-001`, `FR-SEC-001`, `FR-SEC-002`  
**Test Suite:** `tests/security/malformed_corpus_tests.rs` (`cargo test --test security`)

---

## Corpus Categories

1. **Path Traversal & Zip-Slip Corpus:**
   - Relative parent traversals (`../../evil.txt`, `..\..\evil.txt`)
   - Root-anchored paths (`/evil.txt`, `\evil.txt`, UNC `//server/share`)
   - Drive letter prefixes (`C:\Windows\evil.dll`)
   - NTFS Alternate Data Streams (`file.txt:stream`)
   - Windows reserved DOS device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`)
   - Win32 trailing space/dot truncation exploits (`evil.exe `, `secret.txt.`)
   - Null-byte path injection (`safe.txt\0evil.txt`)
   - Forbidden symlinks and hardlinks escaping archive extraction root

2. **Decompression Bomb & Resource Ceiling Corpus:**
   - High-ratio deflate bombs exceeding `100:1` expansion ceiling
   - Deeply nested archives exceeding `max_archive_depth` limit (default: 3)
   - Exorbitant uncompressed size headers exceeding `max_uncompressed_bytes`

3. **XML / SVG Billion Laughs & XXE Corpus:**
   - Recursive DTD entity expansion bombs (`<!ENTITY lol "lol"><!ENTITY lol2 "&lol;&lol;">...`)
   - External Entity references (`SYSTEM`, `PUBLIC`) targeting local files or SSRF
   - Element nesting depth bombs exceeding safety ceiling

4. **Spoofing, Corruption & Cryptographic Tamper Corpus:**
   - Extension spoofing (PE/ELF executables masquerading as PNG or PDF)
   - Truncated headers and 0-byte corrupt files
   - Authenticated `.ffenc` containers with flipped ciphertext bits, corrupted salt, or modified auth tags
