export type ArchiveContainerFormat = 'zip' | 'tar' | 'zstd' | 'brotli' | '7z' | 'ffenc';

export interface ArchiveFormatMeta {
  id: ArchiveContainerFormat;
  label: string;
  ext: string;
  support: 'wasm' | 'webcrypto' | 'offload';
  badge: string;
  description: string;
  cliHint: string;
}

export const ARCHIVE_FORMAT_META: ArchiveFormatMeta[] = [
  {
    id: 'zip',
    label: 'ZIP (Stored)',
    ext: '.zip',
    support: 'wasm',
    badge: 'Local WASM',
    description: 'Standards-compliant ZIP archive with IEEE CRC-32 and path-traversal protection.',
    cliHint: 'filefusion archive pack --format zip'
  },
  {
    id: 'tar',
    label: 'POSIX TAR',
    ext: '.tar',
    support: 'wasm',
    badge: 'Local WASM',
    description: 'Uncompressed POSIX ustar tape archive ideal for bundling and downstream streaming.',
    cliHint: 'filefusion archive pack --format tar'
  },
  {
    id: 'ffenc',
    label: 'Vault (.ffenc)',
    ext: '.ffenc',
    support: 'webcrypto',
    badge: 'WebCrypto AES-256-GCM',
    description: 'Client-side authenticated encryption (PBKDF2-SHA256 100k + random IV + AES-256-GCM). Zero uploads.',
    cliHint: 'filefusion vault encrypt --kdf argon2id'
  },
  {
    id: 'zstd',
    label: 'Zstandard (.zst)',
    ext: '.tar.zst',
    support: 'offload',
    badge: 'CLI / Offload',
    description: 'High-ratio dictionary-ready Zstd compression via native Rust CLI or configured REST API.',
    cliHint: 'filefusion archive pack --format zstd'
  },
  {
    id: 'brotli',
    label: 'Brotli (.br)',
    ext: '.br',
    support: 'offload',
    badge: 'CLI / Offload',
    description: 'Maximum-density Brotli stream compression for text/web bundles via native CLI or API offload.',
    cliHint: 'filefusion archive pack --format brotli'
  },
  {
    id: '7z',
    label: '7-Zip (.7z)',
    ext: '.7z',
    support: 'offload',
    badge: 'CLI / Offload',
    description: 'LZMA2 solid archive packing with optional header encryption via native CLI or API offload.',
    cliHint: 'filefusion archive pack --format 7z'
  }
];

export type RecoverabilityGrade = 'A' | 'B' | 'C' | 'D' | 'F';

export interface HeaderCheckItem {
  label: string;
  status: 'pass' | 'warn' | 'fail';
  detail: string;
}

export interface HeaderDiagnosisReport {
  fileName: string;
  format: string;
  sizeBytes: number;
  magicHex: string;
  recoverabilityGrade: RecoverabilityGrade;
  summary: string;
  checks: HeaderCheckItem[];
  brokenOffsets: string[];
  recommendedAction: string;
}

const FFW1_MAGIC = new Uint8Array([0x46, 0x46, 0x57, 0x31]); // "FFW1"
const FFW1_SALT_LEN = 16;
const FFW1_IV_LEN = 12;
const FFW1_ITERATIONS = 100_000;

function toHex(bytes: Uint8Array, limit = 16): string {
  return Array.from(bytes.subarray(0, Math.min(bytes.length, limit)))
    .map((b) => b.toString(16).padStart(2, '0').toUpperCase())
    .join(' ');
}

function indexOfSequence(haystack: Uint8Array, needle: Uint8Array, fromEnd = false): number {
  if (needle.length === 0 || haystack.length < needle.length) return -1;
  if (fromEnd) {
    for (let i = haystack.length - needle.length; i >= 0; i--) {
      let match = true;
      for (let j = 0; j < needle.length; j++) {
        if (haystack[i + j] !== needle[j]) {
          match = false;
          break;
        }
      }
      if (match) return i;
    }
    return -1;
  }
  for (let i = 0; i <= haystack.length - needle.length; i++) {
    let match = true;
    for (let j = 0; j < needle.length; j++) {
      if (haystack[i + j] !== needle[j]) {
        match = false;
        break;
      }
    }
    if (match) return i;
  }
  return -1;
}

function containsAscii(bytes: Uint8Array, token: string): boolean {
  const needle = new TextEncoder().encode(token);
  return indexOfSequence(bytes, needle) !== -1;
}

/**
 * Diagnoses container header and trailer integrity in-memory with zero external calls.
 */
export function diagnoseFileHeader(fileName: string, bytes: Uint8Array): HeaderDiagnosisReport {
  const checks: HeaderCheckItem[] = [];
  const brokenOffsets: string[] = [];
  const magicHex = toHex(bytes, 16);

  if (bytes.length === 0) {
    return {
      fileName,
      format: 'EMPTY',
      sizeBytes: 0,
      magicHex: '',
      recoverabilityGrade: 'F',
      summary: 'File contains zero bytes; no header or payload is recoverable.',
      checks: [{ label: 'Non-empty payload', status: 'fail', detail: 'File size is 0 bytes.' }],
      brokenOffsets: ['0x00000000'],
      recommendedAction: 'Restore from original source or backup copy.'
    };
  }

  // FFW1 / FFENC encrypted container
  if (
    bytes.length >= 4 &&
    bytes[0] === 0x46 &&
    bytes[1] === 0x46 &&
    bytes[2] === 0x57 &&
    bytes[3] === 0x31
  ) {
    const minLen = FFW1_MAGIC.length + FFW1_SALT_LEN + FFW1_IV_LEN + 16;
    const validLen = bytes.length >= minLen;
    checks.push({
      label: 'FFW1 Vault Magic',
      status: 'pass',
      detail: 'Authenticated WebCrypto AES-256-GCM header detected.'
    });
    checks.push({
      label: 'Minimum Envelope Size',
      status: validLen ? 'pass' : 'fail',
      detail: validLen
        ? `Envelope holds salt (16B), IV (12B), ciphertext, and GCM tag (${bytes.length}B total).`
        : `Truncated vault envelope (${bytes.length}B < ${minLen}B minimum).`
    });
    if (!validLen) brokenOffsets.push(`0x${bytes.length.toString(16).toUpperCase().padStart(8, '0')}`);
    return {
      fileName,
      format: 'FFENC',
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: validLen ? 'A' : 'D',
      summary: validLen
        ? 'Encrypted vault envelope is structurally intact.'
        : 'Encrypted vault appears truncated before authentication tag.',
      checks,
      brokenOffsets,
      recommendedAction: validLen
        ? 'Switch to Pack & Encrypt tab to decrypt with your passphrase.'
        : 'Obtain the complete encrypted file; partial GCM streams cannot be decrypted.'
    };
  }

  // ZIP container
  if (bytes.length >= 4 && bytes[0] === 0x50 && bytes[1] === 0x4b && bytes[2] === 0x03 && bytes[3] === 0x04) {
    const eocdOffset = indexOfSequence(bytes, new Uint8Array([0x50, 0x4b, 0x05, 0x06]), true);
    checks.push({ label: 'ZIP Local Header (PK\\x03\\x04)', status: 'pass', detail: 'Valid local file header at 0x00000000.' });
    if (eocdOffset >= 0) {
      checks.push({
        label: 'Central Directory EOCD (PK\\x05\\x06)',
        status: 'pass',
        detail: `End-of-Central-Directory record located at 0x${eocdOffset.toString(16).toUpperCase()}.`
      });
      return {
        fileName,
        format: 'ZIP',
        sizeBytes: bytes.length,
        magicHex,
        recoverabilityGrade: 'A',
        summary: 'ZIP container header and central directory trailer are intact.',
        checks,
        brokenOffsets,
        recommendedAction: 'Archive is healthy. Inspect entries below or re-pack cleanly.'
      };
    }
    brokenOffsets.push(`0x${bytes.length.toString(16).toUpperCase().padStart(8, '0')}`);
    checks.push({
      label: 'Central Directory EOCD (PK\\x05\\x06)',
      status: 'fail',
      detail: 'Missing trailing EOCD record; archive may be truncated or incomplete download.'
    });
    return {
      fileName,
      format: 'ZIP',
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: 'C',
      summary: 'ZIP local header is intact, but Central Directory trailer is missing.',
      checks,
      brokenOffsets,
      recommendedAction: 'Run `filefusion repair` on desktop CLI to salvage intact local member entries.'
    };
  }

  // PDF document
  if (bytes.length >= 4 && bytes[0] === 0x25 && bytes[1] === 0x50 && bytes[2] === 0x44 && bytes[3] === 0x46) {
    const tail = bytes.subarray(Math.max(0, bytes.length - 1024));
    const hasEof = containsAscii(tail, '%%EOF');
    const isEncrypted = containsAscii(bytes.subarray(0, Math.min(bytes.length, 65536)), '/Encrypt');
    checks.push({ label: 'PDF Header (%PDF-)', status: 'pass', detail: 'Valid PDF header magic at 0x00000000.' });
    checks.push({
      label: 'Trailing %%EOF Marker',
      status: hasEof ? 'pass' : 'fail',
      detail: hasEof ? 'EOF trailer located within final 1 KB.' : 'Missing %%EOF marker; PDF stream may be truncated.'
    });
    if (!hasEof) brokenOffsets.push(`0x${bytes.length.toString(16).toUpperCase().padStart(8, '0')}`);
    if (isEncrypted) {
      checks.push({ label: 'Security Dictionary', status: 'warn', detail: '/Encrypt dictionary present; password may be required.' });
    }
    return {
      fileName,
      format: 'PDF',
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: hasEof ? 'A' : 'C',
      summary: hasEof
        ? 'PDF header and EOF trailer are structurally valid.'
        : 'PDF header is valid, but trailing %%EOF marker is missing.',
      checks,
      brokenOffsets,
      recommendedAction: hasEof
        ? 'Document structure is intact. Open in PDF Studio to optimize or inspect.'
        : 'Use `qpdf --check` / `filefusion repair` to rebuild cross-reference tables.'
    };
  }

  // PNG image
  if (bytes.length >= 8 && bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47) {
    const iend = indexOfSequence(bytes, new Uint8Array([0x49, 0x45, 0x4e, 0x44]), true);
    checks.push({ label: 'PNG Signature', status: 'pass', detail: '8-byte PNG header intact.' });
    checks.push({
      label: 'IEND Chunk Trailer',
      status: iend >= 0 ? 'pass' : 'fail',
      detail: iend >= 0 ? `IEND chunk found at 0x${iend.toString(16).toUpperCase()}.` : 'Missing IEND chunk; image may be truncated.'
    });
    if (iend < 0) brokenOffsets.push(`0x${bytes.length.toString(16).toUpperCase().padStart(8, '0')}`);
    return {
      fileName,
      format: 'PNG',
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: iend >= 0 ? 'A' : 'C',
      summary: iend >= 0 ? 'PNG header and IEND trailer are intact.' : 'PNG stream is missing trailing IEND chunk.',
      checks,
      brokenOffsets,
      recommendedAction: iend >= 0 ? 'PNG is healthy.' : 'Re-encode via Image Studio to regenerate valid chunks.'
    };
  }

  // JPEG image
  if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
    const hasEoi = bytes.length >= 4 && bytes[bytes.length - 2] === 0xff && bytes[bytes.length - 1] === 0xd9;
    checks.push({ label: 'JPEG SOI Marker (FF D8 FF)', status: 'pass', detail: 'Start-of-Image marker present.' });
    checks.push({
      label: 'JPEG EOI Marker (FF D9)',
      status: hasEoi ? 'pass' : 'warn',
      detail: hasEoi ? 'End-of-Image marker verified at EOF.' : 'Missing trailing FF D9 marker (trailing padding or truncated scan).'
    });
    if (!hasEoi) brokenOffsets.push(`0x${Math.max(0, bytes.length - 2).toString(16).toUpperCase().padStart(8, '0')}`);
    return {
      fileName,
      format: 'JPEG',
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: hasEoi ? 'A' : 'B',
      summary: hasEoi ? 'JPEG markers are intact.' : 'JPEG is missing trailing EOI marker; partial display is typically recoverable.',
      checks,
      brokenOffsets,
      recommendedAction: hasEoi ? 'JPEG is healthy.' : 'Open in Image Studio and re-export to restore clean EOI framing.'
    };
  }

  // POSIX TAR ustar
  if (
    bytes.length >= 262 &&
    bytes[257] === 0x75 &&
    bytes[258] === 0x73 &&
    bytes[259] === 0x74 &&
    bytes[260] === 0x61 &&
    bytes[261] === 0x72
  ) {
    const aligned = bytes.length % 512 === 0;
    checks.push({ label: 'POSIX TAR ustar Magic', status: 'pass', detail: 'ustar signature verified at offset 0x00000101.' });
    checks.push({
      label: '512-Byte Block Alignment',
      status: aligned ? 'pass' : 'warn',
      detail: aligned ? 'Stream size is a multiple of 512 bytes.' : `Remainder of ${bytes.length % 512} bytes detected.`
    });
    if (!aligned) brokenOffsets.push(`0x${(bytes.length - (bytes.length % 512)).toString(16).toUpperCase().padStart(8, '0')}`);
    return {
      fileName,
      format: 'TAR',
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: aligned ? 'A' : 'B',
      summary: aligned ? 'POSIX TAR container is properly block-aligned.' : 'TAR stream has non-512-aligned trailing bytes.',
      checks,
      brokenOffsets,
      recommendedAction: 'Inspect TAR entries below to confirm member integrity.'
    };
  }

  // Zstd / 7z / ISO BMFF known signatures
  if (bytes.length >= 4 && bytes[0] === 0x28 && bytes[1] === 0xb5 && bytes[2] === 0x2f && bytes[3] === 0xfd) {
    return {
      fileName,
      format: 'ZSTD',
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: 'B',
      summary: 'Valid Zstandard frame magic detected (checksum verification requires native CLI).',
      checks: [{ label: 'Zstd Frame Magic', status: 'pass', detail: '28 B5 2F FD header confirmed.' }],
      brokenOffsets,
      recommendedAction: 'Use `filefusion repair` or `zstd -t` locally to verify full frame checksum.'
    };
  }

  if (
    bytes.length >= 6 &&
    bytes[0] === 0x37 &&
    bytes[1] === 0x7a &&
    bytes[2] === 0xbc &&
    bytes[3] === 0xaf &&
    bytes[4] === 0x27 &&
    bytes[5] === 0x1c
  ) {
    return {
      fileName,
      format: '7Z',
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: 'B',
      summary: 'Valid 7-Zip start header signature detected.',
      checks: [{ label: '7z Signature', status: 'pass', detail: '37 7A BC AF 27 1C magic confirmed.' }],
      brokenOffsets,
      recommendedAction: 'Verify full solid-block CRC using desktop CLI (`7z t` / `filefusion archive inspect`).'
    };
  }

  if (bytes.length >= 12 && bytes[4] === 0x66 && bytes[5] === 0x74 && bytes[6] === 0x79 && bytes[7] === 0x70) {
    const brand = String.fromCharCode(bytes[8], bytes[9], bytes[10], bytes[11]);
    return {
      fileName,
      format: `ISOBMFF (${brand.trim()})`,
      sizeBytes: bytes.length,
      magicHex,
      recoverabilityGrade: 'B',
      summary: `ISO Base Media container header detected (major brand '${brand.trim()}').`,
      checks: [{ label: 'ftyp Box Signature', status: 'pass', detail: `Major brand '${brand.trim()}' at offset 0x08.` }],
      brokenOffsets,
      recommendedAction: 'Use Video/Audio Studio or desktop CLI to validate moov atom completeness.'
    };
  }

  checks.push({
    label: 'Known Binary Magic Signature',
    status: 'warn',
    detail: 'File header does not match standard ZIP/TAR/PDF/PNG/JPEG/Zstd/7z/FFW1 signatures.'
  });
  return {
    fileName,
    format: 'UNKNOWN',
    sizeBytes: bytes.length,
    magicHex,
    recoverabilityGrade: 'D',
    summary: 'Unrecognized container header. May be plain text, proprietary format, or corrupted prefix.',
    checks,
    brokenOffsets: ['0x00000000'],
    recommendedAction: 'Verify original file extension or inspect raw bytes in desktop `filefusion inspect`.'
  };
}

/**
 * Checks if buffer starts with the WebCrypto FFW1 vault envelope signature.
 */
export function isFfencWebContainer(bytes: Uint8Array): boolean {
  return (
    bytes.length >= 4 &&
    bytes[0] === FFW1_MAGIC[0] &&
    bytes[1] === FFW1_MAGIC[1] &&
    bytes[2] === FFW1_MAGIC[2] &&
    bytes[3] === FFW1_MAGIC[3]
  );
}

async function deriveVaultKey(passphrase: string, salt: Uint8Array): Promise<CryptoKey> {
  const keyMaterial = await globalThis.crypto.subtle.importKey(
    'raw',
    new TextEncoder().encode(passphrase),
    'PBKDF2',
    false,
    ['deriveKey']
  );
  return globalThis.crypto.subtle.deriveKey(
    {
      name: 'PBKDF2',
      salt: salt as BufferSource,
      iterations: FFW1_ITERATIONS,
      hash: 'SHA-256'
    },
    keyMaterial,
    { name: 'AES-GCM', length: 256 },
    false,
    ['encrypt', 'decrypt']
  );
}

/**
 * Encrypts bytes into a real authenticated FFW1 container using WebCrypto PBKDF2-SHA256 + AES-256-GCM.
 * Envelope layout: [4B "FFW1"][16B salt][12B IV][ciphertext + 16B GCM tag].
 */
export async function encryptAesGcmContainer(plainBytes: Uint8Array, passphrase: string): Promise<Uint8Array> {
  if (!passphrase || passphrase.length < 4) {
    throw new Error('Passphrase must be at least 4 characters long.');
  }
  const salt = globalThis.crypto.getRandomValues(new Uint8Array(FFW1_SALT_LEN));
  const iv = globalThis.crypto.getRandomValues(new Uint8Array(FFW1_IV_LEN));
  const key = await deriveVaultKey(passphrase, salt);
  const cipherBuffer = await globalThis.crypto.subtle.encrypt(
    { name: 'AES-GCM', iv: iv as BufferSource },
    key,
    plainBytes as BufferSource
  );
  const cipherBytes = new Uint8Array(cipherBuffer);
  const out = new Uint8Array(FFW1_MAGIC.length + salt.length + iv.length + cipherBytes.length);
  out.set(FFW1_MAGIC, 0);
  out.set(salt, FFW1_MAGIC.length);
  out.set(iv, FFW1_MAGIC.length + salt.length);
  out.set(cipherBytes, FFW1_MAGIC.length + salt.length + iv.length);
  return out;
}

/**
 * Decrypts and authenticates an FFW1 container using WebCrypto PBKDF2-SHA256 + AES-256-GCM.
 */
export async function decryptAesGcmContainer(blobBytes: Uint8Array, passphrase: string): Promise<Uint8Array> {
  if (!isFfencWebContainer(blobBytes)) {
    throw new Error('Not a valid FFW1 encrypted vault container.');
  }
  const headerLen = FFW1_MAGIC.length + FFW1_SALT_LEN + FFW1_IV_LEN;
  if (blobBytes.length < headerLen + 16) {
    throw new Error('Vault container is truncated or corrupted.');
  }
  const salt = blobBytes.subarray(FFW1_MAGIC.length, FFW1_MAGIC.length + FFW1_SALT_LEN);
  const iv = blobBytes.subarray(FFW1_MAGIC.length + FFW1_SALT_LEN, headerLen);
  const ciphertext = blobBytes.subarray(headerLen);
  const key = await deriveVaultKey(passphrase, salt);
  try {
    const plainBuffer = await globalThis.crypto.subtle.decrypt(
      { name: 'AES-GCM', iv: iv as BufferSource },
      key,
      ciphertext as BufferSource
    );
    return new Uint8Array(plainBuffer);
  } catch {
    throw new Error('Decryption failed: incorrect passphrase or tampered vault ciphertext.');
  }
}
